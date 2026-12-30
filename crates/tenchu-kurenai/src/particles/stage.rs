//! Stage effects are a separate priority 15011 list. Their task slot
//! selects an entry in an SSP group or the current light candidates.
mod game_over;
mod layers;
use super::{Particle, Recipe, Step, Vec3, render};
use crate::{
    coop::Partner,
    random::Random,
    world::{Display, World},
};
use tenchu_assets::kurenai::scenery::{Environment, Light};

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct StageEffects {
    game_over: game_over::GameOver,
    pub(super) weather: super::weather::Weather,
    emitters: Vec<Emitter>,
    initialized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Source {
    Group(u8),
    Torch,
    Candle,
    Andon,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Emitter {
    source: Source,
    slot: u8,
    visible: bool,
    cycle: Cycle,
    light: Option<Vec3>,
    kind: u16,
    particles: Vec<Particle>,
    samples: Vec<Particle>,
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
struct Cycle {
    on: bool,
    timer: i32,
}

impl render::Room {
    fn split_areas(self, world: &World) -> Option<(u32, &Partner)> {
        let partner = world
            .partner
            .as_deref()
            .filter(|p| !self.preview && p.separate_view(&world.mission))?;
        Some((world.objects.areas[self.camera], partner))
    }

    /// MapManDispTask samples the area before movement. The shared
    /// camera and the full stage preview keep every active group.
    pub fn stage_areas(self, world: &World) -> u32 {
        self.split_areas(world).map_or(u32::MAX, |(areas, _)| areas)
    }

    /// Keep each split-screen camera's SSP groups while both sets of
    /// active emitters advance together. The stage task samples these
    /// masks before subsequent movement and the paused lamp list holds.
    pub fn stage_frames(self, world: &World) -> impl Iterator<Item = (u16, Vec3, &[Particle])> {
        let env = &world.display.environment;
        let mut areas = u32::MAX;
        let mut lamps = [u64::MAX; 3];
        if let Some((mask, p)) = self.split_areas(world) {
            areas = mask;
            if let Some(second) = p.room_lights() {
                lamps = lamp_slots(&world.display.lights, second, self.camera);
            }
        }
        world
            .mission
            .particles
            .stage
            .draw_frames(env, world.mission.game.paused, move |task| {
                match task.source {
                    Source::Group(i) => areas & (1 << env.effects[usize::from(i)].block) != 0,
                    source => lamps[source.bank()] & (1 << task.slot) != 0,
                }
            })
    }
}

// The lead search supplies the first slots in each bank. Partner-only
// groups fill the remaining slots. Shared sources need the first slot
// in both views. Reuse selection order because the Andon ID array can
// overwrite the original coordinates in the second half of the bank.
fn lamp_slots(lead: &[Light], partner: &[Light], camera: usize) -> [u64; 3] {
    let mut mask = if camera == 0 { [0; 3] } else { [u64::MAX; 3] };
    let mut counts = [0; 3];
    for light in lead {
        if let Some((bank, slot)) = next_lamp(&mut counts, light) {
            if camera == 0 {
                mask[bank] |= 1 << slot;
            } else if !partner.iter().any(|l| l.same_source(light)) {
                mask[bank] &= !(1 << slot);
            }
        }
    }
    mask
}

impl Source {
    fn bank(self) -> usize {
        match self {
            Self::Candle => 0,
            Self::Torch => 1,
            Self::Andon => 2,
            Self::Group(_) => unreachable!(),
        }
    }
}

fn next_lamp(counts: &mut [usize; 3], light: &Light) -> Option<(usize, usize)> {
    let bank = if light.flags & 0x6000 != 0 {
        Source::Candle
    } else if light.flags & 0x8400 != 0 {
        Source::Torch
    } else if light.flags & 0x200 != 0 {
        Source::Andon
    } else {
        return None;
    }
    .bank();
    let slot = counts[bank];
    if slot == 64 {
        return None;
    }
    counts[bank] += 1;
    Some((bank, slot))
}

impl StageEffects {
    pub(crate) fn compatible(&self, live: &Self, recipes: &[Recipe]) -> bool {
        self.game_over.compatible()
            && self.weather.compatible(&live.weather, recipes)
            && self.emitters.len() == live.emitters.len()
            && self
                .emitters
                .iter()
                .zip(&live.emitters)
                .all(|(task, current)| {
                    let slots = if self.initialized {
                        recipes[usize::from(current.kind)].count.min(16)
                    } else {
                        0
                    };
                    task.source == current.source
                        && task.slot == current.slot
                        && task.kind == current.kind
                        && task.particles.len() == slots
                        && (task.samples.is_empty() || task.samples.len() == slots)
                })
    }

    pub(crate) fn new(episode: u8, environment: &Environment, preview: bool) -> Self {
        let mut pool = Self {
            weather: super::weather::Weather::new(episode),
            ..Self::default()
        };
        for (group, record) in environment.effects.iter().enumerate() {
            for index in 0..record.positions.len() {
                pool.add(
                    Source::Group(group as u8),
                    index as u8,
                    record.kind,
                    record.flags,
                );
            }
        }
        if preview {
            return pool;
        }
        for &(source, count, kind, flags) in layers::light_banks(episode) {
            for index in 0..count {
                pool.add(source, index, kind, flags);
            }
        }
        pool
    }

    fn add(&mut self, source: Source, slot: u8, bundle: u16, flags: u8) {
        for kind in layers::layers(bundle, flags) {
            self.emitters.push(Emitter {
                source,
                slot,
                visible: false,
                light: None,
                kind,
                cycle: Cycle::default(),
                particles: Vec::new(),
                samples: Vec::new(),
            });
        }
    }

    // MapManTask step 5 precedes MapManStageInitialize. Both batches
    // receive tnTaskEffectSet before play, including all hidden groups.
    pub(crate) fn initialize(
        &mut self,
        environment: &Environment,
        recipes: &[Recipe],
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        if self.initialized {
            return;
        }
        let boundary = self
            .emitters
            .partition_point(|task| matches!(task.source, Source::Group(_)));
        let (ssp, lights) = self.emitters.split_at_mut(boundary);
        for task in ssp.iter_mut().rev().chain(lights.iter_mut().rev()) {
            let r = &recipes[usize::from(task.kind)];
            let anchor = task.anchor(environment);
            task.particles
                .resize_with(r.count.min(16), Particle::default);
            for index in 0..task.particles.len() {
                task.setup(index, r, anchor, random, timer);
            }
        }
        self.initialized = true;
    }

    pub(crate) fn select_groups(&mut self, environment: &Environment, areas: u32) {
        for task in &mut self.emitters {
            if let Source::Group(i) = task.source {
                task.visible = areas & (1 << environment.effects[usize::from(i)].block) != 0;
            }
        }
    }

    pub(crate) fn select_stage_lights(&mut self, lights: &[Light]) {
        self.select_lights(lights.iter().enumerate().map(|(i, &l)| (8 + i as u16, l)));
    }

    pub(crate) fn select_lights(&mut self, lights: impl Iterator<Item = (u16, Light)>) {
        let mut banks = [[Vec3::ZERO; 64]; 3];
        let mut counts = [0; 3];
        for (index, light) in lights {
            if let Some((bank, slot)) = next_lamp(&mut counts, &light) {
                banks[bank][slot] = light.position.into();
                // Stage 01 allocates 64 Andon tasks over a 32-vector bank.
                // __SetLhtTorchData stores the candidate index immediately
                // after its vector. The light ID array starts at vector 32
                // and overwrites part of the later active vectors.
                if bank == 2 && slot % 4 != 3 {
                    banks[bank][32 + slot / 4][slot % 4] = f32::from_bits(u32::from(index));
                }
            }
        }
        for task in &mut self.emitters {
            if matches!(task.source, Source::Group(_)) {
                continue;
            }
            let bank = task.source.bank();
            let slot = usize::from(task.slot);
            task.visible = slot < counts[bank];
            task.light = task.visible.then(|| banks[bank][slot]);
        }
    }

    pub(crate) fn clear_lights(&mut self) {
        for task in &mut self.emitters {
            if !matches!(task.source, Source::Group(_)) {
                task.visible = false;
            }
        }
    }

    pub fn frames<'a>(
        &'a self,
        environment: &'a Environment,
        paused: bool,
    ) -> impl Iterator<Item = (u16, Vec3, &'a [Particle])> {
        self.draw_frames(environment, paused, |_| true)
    }

    fn draw_frames<'a>(
        &'a self,
        environment: &'a Environment,
        paused: bool,
        visible: impl Fn(&Emitter) -> bool + 'a,
    ) -> impl Iterator<Item = (u16, Vec3, &'a [Particle])> {
        self.emitters.iter().rev().filter_map(move |task| {
            let samples = task.samples(paused);
            (!samples.is_empty() && visible(task))
                .then(|| (task.kind, task.anchor(environment), samples))
        })
    }

    pub fn game_over(&self) -> &[tenchu_assets::kurenai::ui::Quad] {
        &self.game_over.quads
    }

    pub(super) fn pause_sprites(
        &mut self,
        projection: super::Projection,
        other: Option<super::Projection>,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        for task in self
            .emitters
            .iter_mut()
            .rev()
            .filter(|task| task.visible && task.kind == 317)
        {
            task.samples.clone_from(&task.particles);
            render::warp(&mut task.samples, projection, other, random, timer);
        }
    }

    /// Advances once at priority 23000 for both cameras. The mission timer
    /// can stop during cuts while these emitters continue to move.
    pub fn weather_fields(&self) -> u32 {
        self.weather.fields
    }

    pub fn weather_frames(&self, paused: bool) -> impl Iterator<Item = (u16, Vec3, &[Particle])> {
        self.weather.frames(paused, false)
    }

    pub fn partner_weather_frames(
        &self,
        paused: bool,
    ) -> impl Iterator<Item = (u16, Vec3, &[Particle])> {
        self.weather.frames(paused, true)
    }

    pub(super) fn tick(
        &mut self,
        requests: &[crate::game::Request],
        ctx: &mut Step,
        display: Option<&Display>,
    ) {
        self.game_over.tick(requests, ctx, display);
        let Some(display) = display else {
            return;
        };
        for task in self.emitters.iter_mut().rev().filter(|task| task.visible) {
            task.tick(ctx, display);
        }
    }
}

impl Emitter {
    fn anchor(&self, environment: &Environment) -> Vec3 {
        if let Source::Group(i) = self.source {
            environment.effects[usize::from(i)].positions[usize::from(self.slot)].into()
        } else {
            self.light.unwrap_or(Vec3::ZERO)
        }
    }

    fn samples(&self, paused: bool) -> &[Particle] {
        if !self.visible {
            &[]
        } else if paused && self.kind != 317 {
            &self.particles
        } else {
            &self.samples
        }
    }

    fn setup(
        &mut self,
        index: usize,
        r: &Recipe,
        anchor: Vec3,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        let kind = self.kind;
        let center = self.particles[0].position;
        let p = &mut self.particles[index];
        p.sample(kind, r, false, random, timer);
        p.position += anchor;
        if r.primitive == 7 && index != 0 {
            p.position = center;
        }
        if kind == 320 {
            p.position.y = -1400. + r.position.minimum[1];
        }
        if matches!(kind, 139..=142) {
            p.color[3] = 0;
        }
        if matches!(kind, 141 | 142) {
            p.velocity += match self.slot {
                1..=4 => Vec3::X * 2.,
                5..=9 => Vec3::Z * 2.,
                _ => Vec3::new(2., 1., 0.),
            };
        }
        if matches!(kind, 27..=30 | 44 | 120 | 191) {
            p.color[3] = random.integer(i32::from(p.color[3]), timer()) as u8;
        }
        p.previous = p.position;
    }

    fn tick(&mut self, ctx: &mut Step, display: &Display) {
        self.samples.clone_from(&self.particles);
        let anchor = self.anchor(&display.environment);
        let kind = self.kind;
        let r = &ctx.recipes[usize::from(kind)];
        if r.primitive == 3 {
            render::warp(
                &mut self.samples,
                ctx.projection,
                ctx.scene.and_then(|s| s.partner_view),
                ctx.random,
                ctx.timer,
            );
        }
        for index in 0..self.particles.len() {
            let p = &mut self.particles[index];
            let active = if r.primitive == 3 {
                self.samples[index].warp_divisor != 0
            } else {
                matches!(kind, 31 | 42 | 119 | 192)
                    || ctx.in_view(|view| {
                        view.particle_range(p.position)
                            && (!matches!(r.primitive, 2 | 5 | 6)
                                || render::attached_visible(view, p, Vec3::ZERO, r))
                    })
            };
            if !active && matches!(kind, 316 | 318 | 354) {
                continue;
            }
            if active {
                p.play(kind, r, Vec3::ZERO);
                let wind = match kind {
                    31 | 36 | 37 | 42 | 53 | 108 | 109 | 117..=119 | 192 | 214 | 320 => 0.,
                    1 => 0.2,
                    _ => 0.04,
                };
                if wind != 0. {
                    p.position += display.wind.at(p.position) * wind;
                }
                match kind {
                    53 => p.firefly(anchor, ctx),
                    108 => {
                        // The source uses particle index here, not the task's location slot.
                        if let Source::Group(group) = self.source {
                            let floor = display.environment.effects[usize::from(group)]
                                .positions
                                .get(index);
                            if let Some(pt) = floor
                                && p.position.y >= pt[1]
                            {
                                p.position.y = pt[1];
                                self.setup(index, r, anchor, ctx.random, ctx.timer);
                            }
                        }
                    }
                    139..=142 => self.cycle.play(kind, index, p, ctx),
                    199 | 315..=319 | 354 => p.velocity *= 0.98,
                    _ => (),
                }
            }
            let p = &mut self.particles[index];
            p.life -= 1;
            if p.life <= 0 {
                self.setup(index, r, anchor, ctx.random, ctx.timer);
            }
        }
    }
}

impl Cycle {
    fn play(&mut self, kind: u16, index: usize, p: &mut Particle, ctx: &mut Step) {
        if index == 0 {
            self.timer -= 1;
            if self.timer < 0 {
                self.on = !self.on;
                let (lo, hi) = match (kind, self.on) {
                    (141, true) => (90, 180),
                    (141, false) => (30, 500),
                    (142, true) => (60, 90),
                    (142, false) => (30, 300),
                    (_, true) => (60, 90),
                    (_, false) => (120, 500),
                };
                self.timer = lo + ctx.integer(hi - lo);
            }
        }
        if kind >= 141 {
            let a = if self.on {
                if self.timer >= 30 {
                    return;
                }
                self.timer as f32 / 30.
            } else if self.timer < 30 {
                1. - self.timer as f32 / 30.
            } else {
                0.
            };
            p.color[3] = (f32::from(p.color[3]) * a) as u8;
        } else if !self.on && self.timer < 60 {
            p.color[3] = (f32::from(p.color[3]) * (self.timer as f32 / 60.)) as u8;
        } else if self.on && p.velocity.z > -4. {
            p.velocity.x += ctx.fraction() * 0.2 - 0.1;
            p.velocity.y += ctx.fraction() * 0.2 - 0.1;
            p.velocity.z += -4.;
            p.enlarge();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{player::View, projection::Projection};

    #[test]
    fn visible_framebuffer_takes_new_rolls_during_pause_without_motion() {
        let view = Projection::player(
            View {
                eye: Vec3::ZERO,
                target: Vec3::Z,
                ..Default::default()
            },
            450.,
        );
        let mut stage = StageEffects::default();
        stage.add(Source::Group(0), 0, 12, 4);
        let mut p = Particle::default();
        p.position = Vec3::Z * 450.;
        p.size = Vec3::new(36., 64., 1.);
        p.velocity = Vec3::Y;
        p.life = 40;
        stage.emitters[0].particles.push(p);
        let mut random = Random::default();
        stage.pause_sprites(view, None, &mut random, &mut || panic!("hidden emitter"));
        stage.emitters[0].visible = true;
        let away = Projection::player(
            View {
                eye: Vec3::ZERO,
                target: Vec3::NEG_Z,
                ..Default::default()
            },
            450.,
        );
        stage.pause_sprites(away, None, &mut random, &mut || panic!("behind the camera"));
        for (first, divisor) in [(away, 3), (view, 2)] {
            stage.pause_sprites(first, Some(view), &mut random, &mut || 32768);
            let task = &stage.emitters[0];
            let frozen = &task.samples(true)[0];
            assert_eq!(frozen.warp_divisor, divisor);
            assert_eq!(frozen.position, Vec3::Z * 450.);
            assert_eq!(frozen.life, 40);
            assert_eq!(task.particles[0].warp_divisor, 0);
        }
        assert_eq!(random.draw(0), 0x746b_0000);
    }
}
