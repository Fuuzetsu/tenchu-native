//! The game emits impact positions at 60 Hz. The shared contact effects
//! simulate at 30 Hz, so accept events on either tick of a pair.
use super::{Game, weather::Contacts};
use crate::{
    lighting::{Source, sparks},
    renderer::darkness::{Scene, UNITS},
    settings::{Effects, Graphics},
    visuals::contact::Contact,
};
use glam::{Mat4, Vec3};
use tenchu_rfd::gpu::Particle;

#[derive(Default)]
pub(super) struct Impacts {
    stage: Option<i32>,
    time: u32,
    ground: Contacts,
    particles: Contact,
}

fn enabled(settings: &Effects) -> bool {
    settings.sparks && settings.spark_density > 0
}

impl Impacts {
    pub fn advance(&mut self, game: &Game, graphics: &Graphics) {
        let state = game.state();
        let settings = &graphics.effects;
        let active = matches!(state.mode, 3 | 5) && enabled(settings);
        if self.stage.is_some()
            && (!active || self.stage != Some(state.stage) || state.unpaused < self.time)
        {
            *self = Self::default();
        }
        if !active || self.stage.is_some() && self.time == state.unpaused {
            return;
        }
        if self.stage.is_none() && game.impact_points().is_empty() {
            return;
        }
        self.stage = Some(state.stage);
        self.time = state.unpaused;
        let tick = u64::from(self.time) / 2;
        if self.particles.last_tick() != Some(tick) {
            self.ground.update(game, true, false);
            let eye = Vec3::from_array(state.players[0].position) * UNITS;
            self.particles
                .begin_tick(tick, &self.ground.surfaces, graphics, eye);
        }
        for &position in game.impact_points() {
            self.particles.spark(
                position * UNITS,
                Vec3::NEG_Y,
                settings.spark_density,
                [1., 0.64, 0.2],
            );
        }
    }

    pub fn lights(&self, settings: &Effects) -> Vec<Source> {
        if !enabled(settings) || self.stage.is_none() {
            return Vec::new();
        }
        let mut sources = sparks::clusters(self.particles.spark_lights(1.));
        sources.extend(self.particles.lights().into_iter().take(2));
        sources
    }

    pub fn append(&self, settings: &Effects, view: Mat4, out: &mut Vec<Particle>) {
        if !enabled(settings) || self.stage.is_none() {
            return;
        }
        let camera = Scene::projection(view);
        let streaks = self.particles.geometry(camera, 1., settings);
        let flash = self.particles.impact_geometry(camera, 0., settings);
        out.extend(
            streaks
                .vertices
                .into_iter()
                .chain(flash.vertices)
                .map(|v| Particle {
                    material: Particle::SOFT,
                    clip: (camera * Vec3::from_array(v.position).extend(1.)).to_array(),
                    color: [v.color[0], v.color[1], v.color[2], v.opacity],
                    uv: v.uv,
                }),
        );
    }
}
