//! Nominal-field snow contacts. Keep only world-space anchors in recordings.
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

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Tracks {
    #[serde(default)]
    pub stains: Stains,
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

impl Tracks {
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

    pub fn advance(&mut self, world: &World, settings: &Weather) {
        if !Self::active(settings) {
            self.clear();
            self.field = 0;
            self.snow = 0;
            self.accumulation = None;
            return;
        }
        let field = world.mission.particles.stage.weather_fields();
        if self.field == field || world.mission.game.paused {
            return;
        }
        self.field = field;
        let sample = self
            .accumulation
            .get_or_insert_with(Default::default)
            .sample(field, climate(world), settings);
        if sample.snow <= 0.01 {
            self.clear();
            return;
        }
        if sample.conditions.mode.snow() {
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
        self.actor(&world.player);
        if let Some(p) = &world.partner
            && p.visible
        {
            self.actor(&p.player);
        }
        for slot in 0..world.roster.slot_count() {
            if let Some(enemy) = world.roster.get(slot)
                && !enemy.state.sleep
            {
                self.actor(&enemy.unit);
            }
        }
    }

    fn actor(&mut self, unit: &Actor) {
        let c = &unit.actor;
        if c.life < 1. || c.definition == 49 {
            return;
        }
        for &event in &unit.events {
            let Event::Foot {
                kind: 0 | 1 | 10 | 11 | 20 | 21,
                bone: bone @ (2 | 3),
            } = event
            else {
                continue;
            };
            let position = unit.model.bone_position(bone as usize);
            // A running loop continues to fire against a wall.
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
