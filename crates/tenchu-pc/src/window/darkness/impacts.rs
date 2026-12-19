//! The game emits impact positions at 60 Hz. The shared contact effects
//! simulate at 30 Hz, so accept events on either tick of a pair.
mod gun;
use super::{Game, weather::Contacts};
use crate::{
    lighting::{Source, sparks},
    render_mesh,
    renderer::darkness::{Scene, UNITS},
    settings::{Effects, Graphics},
    visuals::contact::Contact,
};
use glam::{Mat4, Vec3};
use tenchu_rfd::{WaterContact, gpu::Particle};

#[derive(Default)]
pub(super) struct Impacts {
    stage: Option<i32>,
    time: u32,
    ground: Contacts,
    particles: Contact,
    shots: gun::Shots,
}

fn sparks_enabled(settings: &Effects) -> bool {
    settings.sparks && settings.spark_density > 0
}

impl Impacts {
    pub fn advance(&mut self, game: &Game, graphics: &Graphics) {
        let state = game.state();
        let settings = &graphics.effects;
        let active = matches!(state.mode, 3 | 5);
        if self.stage.is_some()
            && (!active || self.stage != Some(state.stage) || state.unpaused < self.time)
        {
            *self = Self::default();
        }
        if !active || self.stage.is_some() && self.time == state.unpaused {
            return;
        }
        if self.stage.is_none()
            && (!sparks_enabled(settings) || game.impact_points().is_empty())
            && (!settings.splashes || game.water_contacts().is_empty())
            && game.gunfire().is_empty()
        {
            return;
        }
        self.stage = Some(state.stage);
        self.time = state.unpaused;
        self.shots.advance(self.time, game.gunfire());
        if !sparks_enabled(settings) && !settings.splashes {
            self.particles = Contact::default();
            return;
        }
        let tick = u64::from(self.time) / 2;
        if self.particles.last_tick() != Some(tick) {
            self.ground.update(game, true, settings.splashes);
            let eye = Vec3::from_array(state.players[0].position) * UNITS;
            self.particles
                .begin_tick(tick, &self.ground.surfaces, graphics, eye);
        }
        if settings.splashes {
            self.water(game.water_contacts());
        }
        if sparks_enabled(settings) {
            for &position in game.impact_points() {
                self.particles.spark(
                    position * UNITS,
                    Vec3::NEG_Y,
                    settings.spark_density,
                    [1., 0.64, 0.2],
                );
            }
        }
    }

    fn water(&mut self, contacts: &[WaterContact]) {
        for &contact in contacts {
            let (position, strength) = match contact {
                WaterContact::Ripple { position, wide } => {
                    self.particles
                        .ripple(position * UNITS, if wide { 1.8 } else { 0.75 });
                    continue;
                }
                WaterContact::Spray { position, spread } => {
                    (position, if spread { 1.3 } else { 1. })
                }
                WaterContact::StandingSpray { position } => (position, 0.7),
                WaterContact::FineSpray { position } => {
                    // The foot can be below the water. Its paired ring starts on the surface.
                    let surface = contacts.iter().find_map(|event| match *event {
                        WaterContact::Ripple { position: p, .. }
                            if p.x == position.x && p.z == position.z =>
                        {
                            Some(p)
                        }
                        _ => None,
                    });
                    (surface.unwrap_or(position), 0.55)
                }
            };
            self.particles.droplets(position * UNITS, strength);
        }
    }

    pub fn lights(&self, settings: &Effects) -> Vec<Source> {
        let mut sources = Vec::new();
        if self.stage.is_some() {
            if settings.gunfire {
                sources.extend(self.shots.lights(self.time));
            }
            if sparks_enabled(settings) {
                sources.extend(sparks::clusters(self.particles.spark_lights(1.)));
                sources.extend(self.particles.lights().into_iter().take(2));
            }
        }
        sources
    }

    pub fn append(&self, settings: &Effects, view: Mat4, out: &mut Vec<Particle>) {
        if self.stage.is_none() {
            return;
        }
        let camera = Scene::projection(view);
        if settings.gunfire {
            self.shots.append(self.time, camera, out);
        }
        if !sparks_enabled(settings) && !settings.splashes {
            return;
        }
        let settings = &Effects {
            sparks: sparks_enabled(settings),
            scatter: false,
            ..settings.clone()
        };
        let streaks = self.particles.geometry(camera, 1., settings);
        let flash = self.particles.impact_geometry(camera, 0., settings);
        out.extend(streaks.vertices.into_iter().chain(flash.vertices).map(|v| {
            let soft = v.flags & render_mesh::SOFT != 0;
            let (color, uv) = if v.flags & render_mesh::WET_CONTACT != 0 {
                (
                    [0.04, 0.09, 0.13, 0.35 * v.opacity],
                    [v.color[0], v.color[1]],
                )
            } else {
                ([v.color[0], v.color[1], v.color[2], v.opacity], v.uv)
            };
            Particle {
                material: if soft {
                    Particle::SOFT
                } else {
                    Particle::SOLID
                },
                clip: (camera * Vec3::from_array(v.position).extend(1.)).to_array(),
                color,
                uv,
            }
        }));
    }
}
