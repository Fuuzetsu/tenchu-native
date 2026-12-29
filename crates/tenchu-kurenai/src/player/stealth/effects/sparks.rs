//! The priority 15011 technique indicator shares its update with the
//! bonus timer. Ranbu particles bracket the 23002 portrait draw instead.
use super::{Stealth, layer::fixed};
use crate::{
    Stage,
    math::sin_cos,
    mission::{HitEvent, Mission},
    particles::{Particle, screen},
    player::{Player, Resources},
    random::Random,
};
use tenchu_assets::kurenai::{
    effects::Recipe,
    ui::{Blend, Quad, RANBU},
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Sparks {
    indicator: Option<Task>,
    hud: Batch,
    behind: Batch,
    front: Batch,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Batch {
    tasks: Vec<Task>,
    quads: Vec<Quad>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Task {
    kind: u16,
    stage: u8,
    parts: Vec<Part>,
    size_z: f32,
    radius: f32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Part {
    p: Particle,
    delay: u8,
}

impl Mission {
    pub(crate) fn stealth_spark(&mut self, kind: u16) {
        self.hit_events.push(HitEvent::SimpleEffect(kind));
        self.stealth
            .presentation
            .sparks
            .hud
            .add(if kind == 51 { &[63, 265] } else { &[197, 301] });
    }

    pub(crate) fn tick_stealth_hud(
        &mut self,
        player: &Player,
        data: &Resources,
        stage: &Stage,
        show: bool,
        timer: &mut impl FnMut() -> u16,
    ) {
        let active = self
            .stealth
            .presentation
            .sparks
            .indicator
            .as_ref()
            .is_some_and(|t| t.stage == 2);
        let visible = show && self.game.cutscene_status & 1 == 0 && !self.stealth.hide_hud();
        if active {
            self.tick_stealth_indicator(player, data, stage, visible);
        }
        let p = &mut self.stealth.presentation.sparks;
        let mut ctx = Tick {
            recipes: &data.effects,
            random: &mut self.random,
            timer,
            opacity: self.stealth.opacity,
        };
        p.hud.tick(&mut ctx);
        p.indicator
            .get_or_insert_with(|| Task::new(267))
            .tick(&mut ctx, &mut p.hud.quads);
        // An equal-priority task created inside 267 first executes next tick.
        if active && self.stealth.timer == 1 {
            p.hud.add(&[63, 265]);
        }
    }
}

impl Stealth {
    pub(crate) fn tick_behind(
        &mut self,
        data: &Resources,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        self.presentation.sparks.behind.tick(&mut Tick {
            recipes: &data.effects,
            random,
            timer,
            opacity: 1.,
        });
    }

    pub(crate) fn tick_front(
        &mut self,
        data: &Resources,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        let p = &mut self.presentation;
        for effect in p.effects.drain(..) {
            match effect {
                211 => p.sparks.behind.add(&[67, 66]),
                212 => p.sparks.behind.add(&[69, 68]),
                213 => p.sparks.front.add(&[71, 70]),
                214 => p.sparks.front.add(&[304, 303]),
                215 => p.sparks.front.add(&[73, 72]),
                216 => p.sparks.front.add(&[75, 74]),
                217 => p.sparks.front.add(&[77, 76]),
                218 => p.sparks.front.add(&[79, 78]),
                219 => p.sparks.front.add(&[81, 80]),
                220 => p.sparks.front.add(&[305, 306, 307, 308]),
                221 => p.sparks.front.add(&[309, 310, 311, 312]),
                222 => p.sparks.front.add(&[313, 314]),
                _ => (),
            }
        }
        p.sparks.front.tick(&mut Tick {
            recipes: &data.effects,
            random,
            timer,
            opacity: 1.,
        });
    }
}

impl Sparks {
    pub(super) fn before(&self, index: usize, visible: bool, out: &mut Vec<Quad>) {
        if visible {
            out.extend_from_slice(&self.hud.quads);
        }
        self.behind.draw(index, out);
    }

    pub(super) fn after(&self, index: usize, out: &mut Vec<Quad>) {
        self.front.draw(index, out);
    }
}

struct Tick<'a> {
    recipes: &'a [Recipe],
    random: &'a mut Random,
    timer: &'a mut dyn FnMut() -> u16,
    opacity: f32,
}

impl Batch {
    fn add(&mut self, kinds: &[u16]) {
        self.tasks.extend(kinds.iter().copied().map(Task::new));
    }

    fn tick(&mut self, ctx: &mut Tick) {
        self.quads.clear();
        for task in self.tasks.iter_mut().rev() {
            task.tick(ctx, &mut self.quads);
        }
        self.tasks
            .retain(|t| t.stage != 2 || t.parts.iter().any(|p| p.p.life > 0));
    }

    fn draw(&self, index: usize, out: &mut Vec<Quad>) {
        out.extend(self.quads.iter().copied().map(|mut q| {
            if q.page == 7 {
                q.page = RANBU[index];
            }
            q
        }));
    }
}

impl Task {
    fn new(kind: u16) -> Self {
        Self {
            kind,
            ..Default::default()
        }
    }

    fn tick(&mut self, ctx: &mut Tick, out: &mut Vec<Quad>) {
        let k = self.kind;
        let r = &ctx.recipes[k as usize];
        let sample = |p: &mut Particle, ctx: &mut Tick| {
            p.sample(k, r, false, ctx.random, ctx.timer);
            if k == 267 {
                p.color[3] = 0;
            }
        };
        match self.stage {
            0 => {
                self.stage = 1;
                return;
            }
            1 => {
                for i in 0..r.count {
                    let mut part = Part::default();
                    if k == 265 {
                        part.delay = i as u8;
                    }
                    sample(&mut part.p, ctx);
                    if matches!(k, 197 | 301) {
                        self.size_z = part.p.size.z;
                    }
                    self.parts.push(part);
                }
                self.stage = 2;
                return;
            }
            _ => (),
        }
        let page = usize::from(r.environment);
        for (i, part) in self.parts.iter_mut().enumerate() {
            let p = &mut part.p;
            if part.delay > 0 {
                part.delay -= 1;
                if part.delay == 0 {
                    sample(p, ctx);
                }
            }
            if p.life <= 0 {
                continue;
            }
            if part.delay == 0 {
                let blend = if r.blend == 2 || (r.blend == 0 && i >= r.count / 2) {
                    Blend::Add
                } else {
                    Blend::Alpha
                };
                let sprite = if r.primitive == 24 {
                    screen::velocity(p, r, page, blend)
                } else if r.rotating {
                    rotated(p, r, page, blend)
                } else {
                    screen::billboard(p, r, page, blend)
                };
                if let Some(q) = sprite {
                    if p.color[3] != 0 {
                        out.push(q);
                    }
                    p.monzen(k, r, &mut false);
                    match k {
                        267 => p.color[3] = (f32::from(p.color[3]) * ctx.opacity) as u8,
                        197 | 301 => {
                            self.size_z *= 0.95;
                            self.radius += self.size_z;
                            p.size.x = self.radius;
                            p.size.y = self.radius;
                        }
                        67 | 69 | 71 | 73 | 75 | 77 | 79 | 81 | 304 | 306..=308 | 310..=314 => {
                            p.velocity *= 0.965
                        }
                        _ => (),
                    }
                }
            }
            p.life -= 1;
            if p.life == 0 && r.repeat {
                sample(p, ctx);
            }
        }
    }
}

// tnDispPolyFT4_Rot clips only the positive half-width terms.
fn rotated(p: &Particle, r: &Recipe, page: usize, blend: Blend) -> Option<Quad> {
    let [x, y] = screen::project(p.position)?;
    let (s, c) = sin_cos(p.angle);
    let scale = (1. / p.position.z) * 450.;
    let cx = fixed(scale * c * p.size.x);
    let sx = fixed(scale * s * p.size.x);
    if cx > 512. || sx > 480. {
        return None;
    }
    let cy = fixed(scale * c * p.size.y * 0.625);
    let sy = fixed(scale * s * p.size.y * 0.625);
    let [u, v] = p.uv.map(|n| f32::from(n) + 0.5);
    let [w, h] = r.texture.extent.map(f32::from);
    let mut q = Quad::rect(page, [0.; 4], [u, v, u + w, v + h], p.color, blend);
    q.xy = [
        [x - cx, y - sy],
        [x + sx, y - cy],
        [x - sx, y + cy],
        [x + cx, y + sy],
    ];
    Some(q)
}
