//! Nominal-field weather contacts. Keep only world-space anchors in recordings.
//! Each view clips the soles to the opaque strips in its own loaded rooms.
use super::stains::Stains;
use crate::{
    settings::{Climate, Weather, WeatherMode},
    visuals::weather::Accumulation,
};
use glam::Vec3;
use std::collections::VecDeque;
use tenchu_assets::kurenai::sequence::Event;
use tenchu_kurenai::{player::Actor, world::World};

const LIMIT: usize = 512;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct Print {
    pub owner: usize,
    field: u32,
    snow: u32,
    pub position: Vec3,
    pub heading: f32,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct Step {
    pub owner: usize,
    field: u32,
    pub position: Vec3,
    pub strength: f32,
    pub snow: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Preview {
    anchor: u32,
    seconds: u16,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Tracks {
    #[serde(default)]
    preview: Option<Preview>,
    #[serde(default)]
    pub stains: Stains,
    #[serde(default)]
    pub spray: super::graphics::Spray,
    #[serde(default)]
    steps: VecDeque<Step>,
    prints: VecDeque<Print>,
    field: u32,
    snow: u32,
    #[serde(skip)]
    accumulation: Option<Box<Accumulation>>,
}

pub(super) fn climate(world: &World) -> Climate {
    Climate {
        stage: usize::from(world.stage.episode),
        snow: false,
    }
}

pub(super) fn water_attribute(world: &World, attr: u8) -> bool {
    matches!(attr, 13 | 15) || attr == 12 && matches!(world.stage.episode, 13 | 14 | 28 | 37)
}

pub(super) fn contacts<'a>(world: &'a World, mut visit: impl FnMut(&'a Actor, bool)) {
    let mut contact = |unit: &'a Actor| {
        let attr = world.stage.attributes[usize::from(unit.actor.ground_type)];
        visit(unit, water_attribute(world, attr));
    };
    contact(&world.player);
    if let Some(p) = &world.partner
        && p.visible
    {
        contact(&p.player);
    }
    for slot in 0..world.roster.slot_count() {
        if let Some(enemy) = world.roster.get(slot)
            && !enemy.state.sleep
        {
            contact(&enemy.unit);
        }
    }
}

impl Tracks {
    pub fn preview(&mut self, world: &World, seconds: u16) {
        self.field = world.mission.particles.stage.weather_fields();
        self.preview = Some(Preview {
            anchor: self.field,
            seconds,
        });
        self.prints.clear();
        self.steps.clear();
        self.snow = 0;
        self.accumulation = None;
    }

    pub fn previewing(&self) -> bool {
        self.preview.is_some()
    }

    // Contacts, stains and the original PS2 effects keep their own ages.
    pub fn weather_fields(world: &World, tracks: Option<&Self>) -> u32 {
        let field = world.mission.particles.stage.weather_fields();
        if let Some(p) = tracks.and_then(|t| t.preview.as_ref())
            && let Some(elapsed) = field.checked_sub(p.anchor)
        {
            elapsed.saturating_add(u32::from(p.seconds.min(3600)) * 60)
        } else {
            field
        }
    }

    pub fn active(s: &Weather) -> bool {
        s.footprints
            && s.amount != 0
            && s.snow != 0
            && (s.mode.snow() || s.mode == WeatherMode::Random)
    }

    pub fn clear(&mut self) {
        self.prints.clear();
    }

    pub fn empty(&self) -> bool {
        self.prints.is_empty()
    }

    pub fn scattering(&self) -> bool {
        !self.steps.is_empty()
    }

    pub fn steps(&self) -> impl Iterator<Item = (Step, u32)> + '_ {
        self.steps
            .iter()
            .rev()
            .take(128)
            .map(|s| (*s, self.field.wrapping_sub(s.field)))
    }

    pub fn advance(&mut self, world: &World, settings: &Weather, scatter: bool) {
        let field = world.mission.particles.stage.weather_fields();
        if self.preview.as_ref().is_some_and(|p| p.anchor > field) {
            self.preview = None;
        }
        let prints = Self::active(settings);
        let scatter = scatter
            && settings.amount != 0
            && (settings.mode.precipitates() || settings.mode == WeatherMode::Random);
        if !prints {
            self.clear();
        }
        if !scatter {
            self.steps.clear();
        }
        if !prints && !scatter {
            self.field = 0;
            self.snow = 0;
            self.accumulation = None;
            return;
        }
        if self.field == field || world.mission.game.paused {
            return;
        }
        self.field = field;
        let elapsed = Self::weather_fields(world, Some(self));
        let sample = self
            .accumulation
            .get_or_insert_with(Default::default)
            .sample(elapsed, climate(world), settings);
        let prints = prints && sample.snow > 0.01;
        if !prints {
            self.clear();
        }
        self.steps.retain(|s| self.field.wrapping_sub(s.field) < 78);
        let scatter = scatter && (sample.snow > 0.03 || sample.puddles > 0.04 && sample.wet > 0.2);
        if !prints && !scatter {
            return;
        }
        if prints && sample.conditions.mode.snow() {
            let amount = settings.resolved(sample.conditions).amount;
            self.snow = self.snow.wrapping_add(u32::from(amount));
        }
        while self
            .prints
            .front()
            .is_some_and(|p| self.alpha(p, settings) < 0.005)
        {
            self.prints.pop_front();
        }
        if !world.playing() || world.mission.game.hidden {
            return;
        }
        contacts(world, |unit, water| {
            self.actor(unit, prints, scatter && !water, sample.snow > 0.03);
        });
    }

    fn actor(&mut self, unit: &Actor, prints: bool, scatter: bool, snow: bool) {
        let c = &unit.actor;
        if c.life < 1. || c.definition == 49 {
            return;
        }
        for &event in &unit.events {
            let Event::Foot { kind, bone } = event else {
                continue;
            };
            // Command 12 uses the ankle for steps and the root for a
            // jump or landing. Running against a wall repeats the clip.
            let strength = match (kind, bone) {
                (0 | 10 | 20, 2 | 3) => 0.75,
                (1 | 11 | 21, 2 | 3) => 1.3,
                (3..=5 | 13..=15 | 23..=25, 0) => 2.25,
                (30..=32, 0) => 1.5,
                _ => continue,
            };
            let position = unit.model.bone_position(bone as usize);
            if scatter
                && (bone == 0
                    || !self
                        .steps
                        .iter()
                        .rev()
                        .find(|s| s.owner == c.id)
                        .is_some_and(|s| s.position.distance_squared(position) < 16. * 16.))
            {
                while self.steps.len() >= 128 {
                    self.steps.pop_front();
                }
                self.steps.push_back(Step {
                    owner: c.id,
                    field: self.field,
                    position,
                    strength,
                    snow,
                });
            }
            if !prints || bone == 0 {
                continue;
            }
            if self
                .prints
                .iter()
                .rev()
                .find(|p| p.owner == c.id)
                .is_some_and(|p| p.position.distance_squared(position) < 16. * 16.)
            {
                continue;
            }
            while self.prints.len() >= LIMIT {
                self.prints.pop_front();
            }
            self.prints.push_back(Print {
                owner: c.id,
                field: self.field,
                snow: self.snow,
                position,
                heading: c.rotation.y,
            });
        }
    }

    fn alpha(&self, p: &Print, s: &Weather) -> f32 {
        let covered =
            self.snow.wrapping_sub(p.snow) as f32 / (6000. * f32::from(s.footprint_seconds.max(1)));
        let age = self.field.wrapping_sub(p.field) as f32 / (60. * 600.);
        (1. - covered).max(0.).powi(2) * (1. - age).max(0.)
    }

    pub fn marks<'a>(&'a self, s: &'a Weather) -> impl Iterator<Item = (Print, f32)> + 'a {
        self.prints
            .iter()
            .take(LIMIT)
            .map(|p| (*p, self.alpha(p, s)))
    }
}
