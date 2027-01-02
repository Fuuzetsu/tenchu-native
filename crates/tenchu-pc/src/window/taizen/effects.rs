//! A separate 30 Hz presentation state for each PSP viewport.
use super::*;
use crate::{
    settings::{BloodStyle, Graphics},
    visuals::{
        blood::{Blood, PartPose, SurfacePool},
        footprints::Footprints,
        interpolation::Part,
        motion,
        sky::Clock,
        surfaces::{GridFace, Surfaces},
        weather::Weather,
    },
};
use glam::{Mat3, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use tenchu_assets::texture::Image;
use tenchu_core::{effects::RumbleAction, game::bleeding};
use tenchu_taizen::practice::Actor;

#[derive(Serialize, Deserialize)]
struct Sample {
    id: i16,
    health: f32,
    position: Vec3,
    stained: bool,
    dead: u16,
    weapon: Option<u64>,
}
#[derive(Serialize, Deserialize)]
pub(super) struct Particle {
    pub position: Vec3,
    pub velocity: Vec3,
    pub age: u16,
    pub kind: u8,
}
#[derive(Default, Serialize, Deserialize)]
pub(super) struct World {
    #[serde(skip)]
    pub animation: interpolation::Animation,
    pub overrides: BTreeMap<usize, tenchu_core::ai::profiles::Overrides>,
    #[serde(skip)]
    pub floor: Option<Surfaces>,
    pub clock: Clock,
    pub weather: Weather,
    pub tracks: Footprints,
    pub motion: motion::Motion,
    pub blood: Blood,
    pub trail: VecDeque<Vec3>,
    pub particles: VecDeque<Particle>,
    actors: BTreeMap<usize, Sample>,
    pub tick: u64,
    pub encounters: tenchu_core::ai::escalation::Encounters,
    pub bleeding: Option<bleeding::State>,
    #[serde(skip)]
    rumble: Option<(RumbleAction, u8)>,
}

fn floor(game: &Game) -> Surfaces {
    let mut grid = Vec::new();
    game.terrain(|p, _| {
        let mut positions = p.map(|v| v * 10.);
        let normal = (positions[1] - positions[0]).cross(positions[2] - positions[0]);
        if normal.y > 0. {
            positions.swap(1, 2);
        }
        if normal.length_squared() > 0.1 {
            grid.push(GridFace {
                positions,
                flags: 0,
            });
        }
    });
    Surfaces::with_grid(&[], grid)
}
fn part(a: &Actor, model: usize) -> Part {
    Part::Actor {
        root: a.slot,
        model,
        kind: a.id,
        inspection: false,
    }
}
fn anchor(a: &Actor) -> PartPose {
    PartPose {
        rotation: Mat3::from_rotation_y(a.yaw),
        translation: a.center * 10.,
    }
}
fn feet(game: &Game, actors: &[Actor]) -> Vec<(Part, Vec3, Vec3)> {
    let mut feet = Vec::new();
    for a in actors.iter().filter(|a| a.health > 0.) {
        let forward = Vec3::new(a.yaw.sin(), 0., a.yaw.cos());
        for i in [23, 26] {
            if let Some(m) = game.joint(a.slot, i) {
                let mut foot = m.w_axis.truncate();
                if foot.distance(a.position) < 130. {
                    foot.y += 10.;
                    feet.push((part(a, i), foot * 10., forward));
                }
            }
        }
    }
    feet
}
fn square(p: Vec3, r: f32) -> [Vec3; 4] {
    let (x, z) = (Vec3::X * r, Vec3::Z * r);
    [p - x - z, p + x - z, p - x + z, p + x + z]
}
// The CPU renderer uses normalized stain coordinates, with no PS1 texture page.
const STAIN: Image = Image {
    uv: [0; 2],
    size: [32; 2],
    page: 0,
    palette: 0,
};
impl World {
    pub(super) fn alpha(&self) -> f32 {
        self.animation.phase.unwrap_or(1.)
    }
    pub(super) fn seconds(&self) -> f32 {
        (self.tick as f32 - (1. - self.alpha())) / tenchu_taizen::TICK_RATE as f32
    }
    pub(super) fn rebind(&mut self, g: &Game) {
        self.floor = Some(floor(g));
    }
    pub(super) fn preview(&mut self, seconds: u16, g: &Game, s: &Graphics) {
        let floor = self.floor.get_or_insert_with(|| floor(g));
        self.weather
            .seek(seconds, self.tick, g.view().eye * 10., floor, &s.weather);
    }
    pub(super) fn clear_blood(&mut self) {
        self.blood.clear();
        self.particles.retain(|p| p.kind > 1);
        for a in self.actors.values_mut() {
            a.stained = false;
            a.weapon = None;
            a.dead = u16::MAX;
        }
    }
    pub(super) fn models(
        &self,
        g: &Game,
        view: tenchu_taizen::practice::View,
        s: &Graphics,
        scale: usize,
        color: Vec3,
    ) -> Vec<tenchu_taizen::render::Model> {
        let motion = self.motion.sample(self.alpha());
        let b = s.blood;
        let blood = g.blood_enabled() && b.amount != 0;
        g.actors()
            .map(|a| {
                let state = self.actors.get(&a.slot);
                let offsets = motion
                    .get(&part(&a, 0))
                    .map_or([Vec3::ZERO; 4], |pose| pose.offsets.map(|p| p * 0.1));
                let coat = state
                    .and_then(|v| v.weapon)
                    .filter(|_| blood && b.weapons)
                    .map_or(0., |t| {
                        let age = self.tick.saturating_sub(t) as f32;
                        let fade = 1. / (1. + age * f32::from(b.weapon_flow) / 12000.);
                        fade * f32::from(b.weapon_coverage) * 0.008
                    });
                let wound = state
                    .filter(|v| v.stained && blood && b.model_stains)
                    .and_then(|_| {
                        let p = view.world() * a.center.extend(1.);
                        let width = (WIDTH * scale) as f32;
                        let height = (HEIGHT * scale) as f32;
                        (p.w > 0.).then(|| {
                            Vec3::new(
                                (1. + p.x / p.w) * 0.5 * width,
                                (1. - p.y / p.w) * 0.5 * height,
                                height * 48. / p.w,
                            )
                        })
                    });
                tenchu_taizen::render::Model {
                    slot: a.slot,
                    offsets,
                    wound,
                    coat,
                    metal_only: b.weapon_metal_only,
                    color,
                    reflect: f32::from(s.weapon_reflections) * 0.01,
                }
            })
            .collect()
    }
    fn burst(&mut self, p: Vec3, kind: u8, count: u16) {
        for i in 0..count.min(128) {
            let n = i as f32 + self.tick as f32;
            let dir = n * 2.399963;
            let speed = (n * 1.731).sin() * 52. + 83.;
            self.particles.push_back(Particle {
                position: p,
                velocity: Vec3::new(dir.cos(), -0.3 - (n * 0.75).cos().abs(), dir.sin()) * speed,
                age: 0,
                kind,
            });
        }
        while self.particles.len() > 1024 {
            self.particles.pop_front();
        }
    }
    pub(super) fn tick(&mut self, g: &Game, s: &Graphics) {
        self.animation.tick(g, s.interpolation);
        if !g.playing() {
            if self.tick != 0 {
                *self = Self::default();
            }
            return;
        }
        if !g.mission_active() {
            return;
        }
        let Some(player) = g.actor(0) else { return };
        self.tick += 1;
        let tick = self.tick;
        self.clock.tick(tick, &s.sky);
        if self.trail.back() != Some(&player.position) {
            self.trail.push_back(player.position);
            if self.trail.len() > 600 {
                self.trail.pop_front();
            }
        }
        let actors: Vec<_> = g.actors().collect();
        let mut inputs = Vec::new();
        let m = &s.motion;
        if m.actors() {
            for a in &actors {
                for (index, (enabled, bone, limit)) in [
                    (m.hair, 11, 42.),
                    (m.cloth, 1, 28.),
                    (m.equipment, 15, 12.),
                    (m.body, 3, 10.),
                ]
                .into_iter()
                .enumerate()
                {
                    if !enabled {
                        continue;
                    }
                    let anchor = g
                        .joint(a.slot, bone)
                        .map_or(a.center, |m| m.w_axis.truncate());
                    inputs.push(motion::Input {
                        key: (part(a, 0), index),
                        geometry: a.id as usize,
                        anchor: anchor * 10.,
                        limit: limit * f32::from(m.strength) / 100.,
                        wind: index < 2,
                    });
                }
            }
        }
        self.motion.update(tick, &inputs, m);
        let b = s.blood;
        let enabled = g.blood_enabled();
        for (kind, p) in g.contacts() {
            match kind {
                35 | 36 if enabled && b.hit == BloodStyle::Modern => {
                    self.burst(p * 10., 0, b.amount / 4)
                }
                38 if s.effects.sparks => self.burst(p * 10., 2, s.effects.spark_density / 6),
                38 => self.rumble = Some((RumbleAction::WeaponClash, 4)),
                _ => {}
            }
        }
        if let Some((_, t)) = &mut self.rumble {
            *t = t.saturating_sub(1);
        }
        let floor = self.floor.get_or_insert_with(|| floor(g));
        self.weather
            .tick(tick, player.center * 10., floor, &s.weather);
        let weather = self.weather.sample(&s.weather, 1.);
        let contacts = if s.weather.footprints || b.footprints {
            feet(g, &actors)
        } else {
            Vec::new()
        };
        self.tracks
            .tick_contacts(tick, || contacts.clone(), floor, &s.weather, weather.snow);
        self.blood.ground_tick(tick, floor, &[STAIN], &b);
        let mut poses = BTreeMap::new();
        self.actors
            .retain(|i, _| actors.iter().any(|a| a.slot == *i));
        let mut bursts = Vec::new();
        let mut weapons = Vec::new();
        for a in &actors {
            let key = part(a, 0);
            poses.insert(key, anchor(a));
            let prior = self.actors.entry(a.slot).or_insert(Sample {
                id: a.id,
                health: a.health,
                position: a.position,
                stained: false,
                dead: 0,
                weapon: None,
            });
            let hit = prior.id == a.id && prior.health > a.health;
            if prior.id != a.id || a.health > 0. && prior.health <= 0. {
                prior.stained = false;
                prior.dead = 0;
            }
            if hit {
                self.rumble = Some((
                    if a.slot == 0 {
                        RumbleAction::Damage
                    } else {
                        RumbleAction::Hit
                    },
                    6,
                ));
                if a.slot == 0
                    && let Some(state) = &mut self.bleeding
                {
                    state.hit();
                }
                if enabled && b.amount > 0 {
                    prior.stained = b.model_stains;
                    if b.weapons
                        && let Some(slot) = g.attacker(a.slot)
                    {
                        weapons.push(slot);
                    }
                    if b.wounds() {
                        self.blood.start_wound(key, Vec3::ZERO, Vec3::Z);
                    }
                    if a.health <= 0. && b.gush(a.slot == 0) {
                        self.blood.start_gush(a.slot, key, Vec3::ZERO);
                    }
                    if b.retained_ground() {
                        self.blood.ground_stamp(
                            floor,
                            square(a.position * 10., 150.),
                            STAIN,
                            tick,
                            None,
                        );
                    }
                    if b.hit == BloodStyle::Modern {
                        bursts.push((a.center * 10., 0, b.amount / 6));
                    }
                }
            } else if prior.health < a.health
                && a.slot == 0
                && let Some(ref mut state) = self.bleeding
                && state.settings.medicine
            {
                state.clear();
            }
            if a.slot == 0 && prior.position.distance(a.position) > 8. && tick.is_multiple_of(6) {
                if weather.wet > 0.1 && s.effects.splashes {
                    bursts.push((a.position * 10., 3, 6));
                }
                if s.effects.scatter {
                    bursts.push((a.position * 10., 4, 4));
                }
            }
            if enabled && a.health <= 0. && b.custom_death(a.slot == 0) && prior.dead < 60 {
                prior.dead += 1;
                self.blood.surface_pool(
                    floor,
                    SurfacePool {
                        id: a.slot,
                        player: a.slot == 0,
                        corners: square(
                            a.position * 10.,
                            500. * (f32::from(prior.dead) / 60.).sqrt(),
                        ),
                        image: STAIN,
                        finished: prior.dead == 60,
                        tick,
                    },
                );
            }
            prior.id = a.id;
            prior.health = a.health;
            prior.position = a.position;
        }
        for slot in weapons {
            if let Some(state) = self.actors.get_mut(&slot) {
                state.weapon = Some(tick);
            }
        }
        for (&slot, state) in &mut self.actors {
            if !b.weapons {
                state.weapon = None;
            }
            if state.weapon.is_some()
                && b.weapon_flow > 0
                && tick.is_multiple_of(20)
                && let Some([_, tip]) = g.blade(slot)
            {
                bursts.push((tip * 10., 1, 1));
            }
        }
        let mut impacts = Vec::new();
        self.blood.step_spray(tick, &poses, |a, b| {
            if floor.blocked(a, b) {
                impacts.push((a, b));
                true
            } else {
                false
            }
        });
        self.particles.retain_mut(|p| {
            p.age += 1;
            let before = p.position;
            p.velocity.y += 10.9;
            p.position += p.velocity;
            if floor.blocked(before, p.position) {
                if p.kind <= 1 {
                    impacts.push((before, p.position));
                }
                false
            } else {
                p.age < 36
            }
        });
        for (a, z) in impacts {
            self.blood.spray_contact(floor, a, z, &[STAIN]);
        }
        if b.footprints || b.smears {
            self.blood.trail_tick(
                tick,
                floor,
                contacts,
                actors
                    .iter()
                    .filter(|a| a.health <= 0.)
                    .map(|a| (a.slot, a.position * 10.))
                    .collect(),
            );
        }
        for (p, kind, n) in bursts {
            self.burst(p, kind, n);
        }
    }
    pub(super) fn ambience(&self, media: &mut media::Media, s: &Settings, audible: bool) {
        if let Some(output) = &mut media.output {
            if let Some(floor) = &self.floor
                && audible
                && !s.taizen.muted
                && !s.retro
                && s.volume != 0
            {
                let mut w = s.graphics.weather.clone();
                for volume in [&mut w.rain_volume, &mut w.wind_volume, &mut w.thunder] {
                    *volume = *volume * s.volume / 100;
                }
                output.weather(
                    self.weather.ambience(floor, &w),
                    self.weather.sample(&w, 1.).conditions.mode.storm(),
                    self.weather.thunder(),
                );
            } else {
                output.stop_ambience();
            }
        }
    }
}
impl Session {
    pub(super) fn feedback(&mut self, audible: bool) {
        self.world
            .ambience(&mut self.media, &self.settings, audible);
        let mut motors = [[0; 2]; 4];
        let mut gains = [0.; 4];
        for (slot, world) in [&self.world, &self.partner_world].into_iter().enumerate() {
            if let Some((action, left)) = world.rumble
                && left > 0
                && audible
                && self.settings.frontend.rumble
            {
                motors[slot] = [35000, 28000];
                gains[slot] = self.settings.vibration.gain(action);
            }
        }
        self.controls.xbox_feedback(motors, gains);
        if self.peer.is_none() && self.game.mission_active() {
            let seen = self.game.actors().any(|a| a.sees_player);
            let calm = !seen && self.game.actors().all(|a| a.slot == 0 || a.reaction < 8);
            let enabled = self.settings.damage_escalation.enabled();
            self.world.encounters.prepare(enabled, calm);
            if seen && enabled {
                self.world.encounters.see_player();
            }
            bleeding::State::configure(
                &mut self.world.bleeding,
                self.settings.bleeding,
                self.game.frame(),
            );
            if let Some(b) = &mut self.world.bleeding {
                b.input(self.controls.bandage());
                b.treat(!self.game.menu_controls());
                self.game.bleed(b.advance());
                if let Some(a) = self.game.actor(0)
                    && let Some(state) = self.world.actors.get_mut(&0)
                {
                    state.health = a.health;
                }
            }
        }
    }
}
