//! The game emits impact positions at 60 Hz. The shared contact effects
//! simulate at 30 Hz, so accept events on either tick of a pair.
mod gun;
use super::{
    Game,
    weather::{Contacts, players},
};
use crate::{
    lighting::{Source, sparks},
    render_mesh,
    renderer::darkness::{Scene, UNITS},
    settings::{Effects, Graphics},
    visuals::{
        contact::{
            Contact, StepActor,
            foliage::{Canopy, Tint},
        },
        weather::SurfaceWeather,
    },
};
use glam::{Mat4, Vec3};
use tenchu_rfd::{WaterContact, gpu::Particle};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Impacts {
    stage: Option<i32>,
    time: u32,
    #[serde(skip)]
    ground: Contacts,
    particles: Contact,
    foliage: u32,
    shots: gun::Shots,
}

fn sparks_enabled(settings: &Effects) -> bool {
    settings.sparks && settings.spark_density > 0
}

fn steps(game: &Game) -> impl Iterator<Item = StepActor> + Clone + '_ {
    let step = |id, position, health: f32, state: u32| StepActor {
        id,
        position: Vec3::from_array(position) * UNITS,
        active: health > 0.,
        airborne: state & 0x200 != 0,
    };
    players(game)
        .iter()
        .enumerate()
        .map(move |(id, p)| step(id, p.position, p.health, p.state))
        .chain(game.actors().iter().map(move |a| {
            step(
                players(game).len().max(2) + a.slot as usize,
                a.position,
                a.health,
                a.state,
            )
        }))
}

impl Impacts {
    fn branches(&mut self, game: &Game) {
        if self.foliage == game.foliage_revision() {
            return;
        }
        self.foliage = game.foliage_revision();
        self.particles.canopies.clear();
        for (texture, branches) in game.foliage() {
            let Some(pixels) = &texture.pixels else {
                continue;
            };
            let mut tint = Tint::default();
            tint.sample(pixels);
            let blossom = branches.blossom;
            let color = tint.color(blossom);
            self.particles
                .canopies
                .extend(branches.patches().map(|([min, max], light)| Canopy {
                    min: min * UNITS,
                    max: max * UNITS,
                    color: (Vec3::from_array(color) * light.map(f32::sqrt)).to_array(),
                    blossom,
                }));
        }
    }

    pub fn clear_weather(&mut self) {
        self.particles.clear_weather();
    }
    pub fn advance(&mut self, game: &Game, graphics: &Graphics, weather: SurfaceWeather) {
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
        if settings.scatter || settings.leaves {
            self.branches(game);
        }
        let trees = !self.particles.canopies.is_empty();
        let falling = settings.leaves && trees;
        let scatter = settings.scatter
            && (trees || state.stage == 1 || weather.snow > 0. || weather.puddles > 0.);
        if self.stage.is_none()
            && !scatter
            && !falling
            && (!sparks_enabled(settings) || game.impact_points().is_empty())
            && (!settings.splashes || game.water_contacts().is_empty())
            && game.gunfire().is_empty()
        {
            return;
        }
        self.stage = Some(state.stage);
        self.time = state.unpaused;
        self.shots.advance(self.time, game.gunfire());
        if !sparks_enabled(settings) && !settings.splashes && !scatter && !falling {
            self.particles.clear();
            return;
        }
        let tick = u64::from(self.time) / 2;
        if self.particles.last_tick() != Some(tick) {
            self.ground.update(game, true, settings.splashes);
            let eyes: Vec<_> = players(game)
                .iter()
                .map(|p| Vec3::from_array(p.position) * UNITS)
                .collect();
            let eyes = eyes.as_slice();
            self.particles
                .begin_views(tick, &self.ground.surfaces, graphics, eyes);
            if scatter {
                self.particles.scatter_on(
                    steps(game),
                    &self.ground.surfaces,
                    graphics,
                    weather,
                    eyes,
                    state.stage == 1,
                );
            }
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
        if !sparks_enabled(settings) && !settings.splashes && !settings.scatter && !settings.leaves
        {
            return;
        }
        let settings = &Effects {
            sparks: sparks_enabled(settings),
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
