use crate::{
    render_effects,
    render_mesh::{self, Vertex},
    renderer::{Mesh, Renderer},
    settings::{Graphics, WeatherMode},
    visuals::{
        footprints::Footprints, interpolation::Part, models::Meshes, surfaces::Surfaces,
        weather::Weather,
    },
};
use glam::{Mat4, Vec3};
use tenchu_assets::tenchu2::level::Level;
use tenchu_core::{
    math::{Math, Matrix},
    tenchu2::world::{Assets, World},
};

#[cfg(not(target_arch = "wasm32"))]
mod state;
#[cfg(not(target_arch = "wasm32"))]
pub(super) use state::State;

pub(super) struct Environment {
    pub caster: Mesh,
    pub stale: bool,
    pub surfaces: Surfaces,
    weather: Weather,
    footprints: Footprints,
    tick: Option<u64>,
    thunder: Option<tenchu_audio::ThunderCue>,
    spray: crate::visuals::water::Spray,
    pub contact: crate::visuals::contact::Contact,
    pub blood: crate::visuals::blood::Blood,
    blood_pools_changed: bool,
    blood_serial: usize,
    player_pool_age: Option<u64>,
    corpse_pool_ages: std::collections::BTreeMap<usize, u64>,
}

pub(super) struct Frame<'a> {
    pub level: &'a Level,
    pub meshes: &'a Meshes,
    pub math: &'a Math,
    pub tick: u64,
    pub camera: Mat4,
    pub alpha: f32,
    pub contact: Option<&'a super::super::contact::History>,
    pub world: Option<(&'a World, &'a Assets)>,
    pub scenery: Option<&'a tenchu_core::tenchu2::environment::scenery::Frame>,
    pub sprites: &'a tenchu_assets::tenchu2::effects::Sprites,
}

impl Environment {
    fn bind_canopies(&mut self, frame: &Frame<'_>) {
        let canopies = &mut self.contact.canopies;
        canopies.clear();
        let mut append = |part: &tenchu_assets::model::Part, matrix| {
            frame
                .meshes
                .visit_canopies(&part.geometry, matrix, |canopy| canopies.push(canopy));
        };
        for part in &frame.level.map {
            append(
                part,
                Matrix {
                    translation: part.position.map(|v| i32::from(v) * 10).into(),
                    ..Default::default()
                },
            );
        }
        let phases = frame
            .world
            .map(|(world, _)| world.environment.static_phases.as_slice());
        for (part, matrix) in super::static_models(frame.level, frame.math, phases) {
            append(part, matrix);
        }
        if let Some(scenery) = frame.scenery {
            for model in &scenery.models {
                use tenchu_core::tenchu2::environment::scenery::Source;
                if matches!(model.source, Source::Static(_)) {
                    continue;
                }
                let part = if model.stump {
                    frame.level.stumps.get(&model.model)
                } else {
                    frame.level.objects.get(model.model)
                };
                if let Some(part) = part {
                    append(
                        part,
                        Matrix {
                            translation: model.position,
                            rotation: frame.math.rotate_yxz(model.rotation),
                        },
                    );
                }
            }
        } else {
            for object in &frame.level.scene.dynamic {
                if let Some(model) = object.model {
                    append(
                        &frame.level.objects[model],
                        Matrix {
                            translation: object.position.into(),
                            rotation: frame.math.rotate_yxz([0, object.facing, 0]),
                        },
                    );
                }
            }
        }
    }

    pub fn new(level: &Level, meshes: &Meshes, math: &Math, renderer: &mut Renderer) -> Self {
        let mut vertices = Vec::new();
        let mut water = Vec::new();
        let mut original = Vec::new();
        let mut append = |part: &tenchu_assets::model::Part, matrix| {
            render_mesh::append_geometry(&mut original, &part.geometry, matrix, None);
            meshes.visit(&part.geometry, matrix, false, 0, None, |triangle| {
                if triangle[0].flags & render_mesh::WATER != 0 {
                    water.extend(triangle.into_iter().copied());
                } else if triangle[0].flags & render_mesh::SKY == 0 {
                    vertices.extend(triangle.map(|v| Vertex {
                        flags: v.flags | render_mesh::SCENERY,
                        ..*v
                    }));
                }
            });
        };
        for part in &level.map {
            append(
                part,
                Matrix {
                    translation: part.position.map(|v| i32::from(v) * 10).into(),
                    ..Default::default()
                },
            );
        }
        for (part, matrix) in super::static_models(level, math, None) {
            append(part, matrix);
        }
        let caster = renderer.upload_shadow(&vertices);
        vertices.extend_from_slice(&water);
        let mut surfaces = Surfaces::new(&vertices);
        for animation in level.vram.animations.iter().filter(|a| a.water) {
            let pixels = (4 >> ((animation.image.page >> 7) & 3)).max(1) as f32;
            surfaces.add_water_flow(
                &original,
                animation.image.word_rect(),
                [
                    f32::from(animation.velocity[0]) / pixels,
                    f32::from(animation.velocity[1]),
                ],
            );
        }
        Self {
            caster,
            stale: false,
            surfaces,
            weather: Default::default(),
            footprints: Default::default(),
            tick: None,
            thunder: None,
            spray: crate::visuals::water::Spray::new(&water),
            contact: Default::default(),
            blood: Default::default(),
            blood_pools_changed: false,
            blood_serial: 0,
            player_pool_age: None,
            corpse_pool_ages: Default::default(),
        }
    }

    pub fn rebuild(
        &mut self,
        level: &Level,
        meshes: &Meshes,
        math: &Math,
        renderer: &mut Renderer,
    ) {
        let mut replacement = Self::new(level, meshes, math, renderer);
        replacement.weather = std::mem::take(&mut self.weather);
        replacement.footprints = std::mem::take(&mut self.footprints);
        replacement.tick = self.tick;
        replacement.contact = std::mem::take(&mut self.contact);
        replacement.thunder = self.thunder.take();
        replacement.blood = std::mem::take(&mut self.blood);
        replacement.blood_pools_changed = self.blood_pools_changed;
        replacement.blood_serial = self.blood_serial;
        replacement.player_pool_age = self.player_pool_age;
        replacement.corpse_pool_ages = std::mem::take(&mut self.corpse_pool_ages);
        *self = replacement;
    }

    pub fn clear(&mut self) {
        self.weather = Default::default();
        self.footprints.clear();
        self.thunder = None;
    }

    pub fn seek_weather(&mut self, seconds: u16, settings: &crate::settings::Weather) {
        self.weather
            .seek_at_current_view(seconds, &self.surfaces, settings);
        self.footprints.clear();
        self.contact.clear_weather();
        self.thunder = None;
        self.stale = true;
    }

    pub fn clear_footprints(&mut self) {
        self.footprints.clear();
    }

    pub fn configure_blood(&mut self, settings: &crate::settings::Blood) {
        self.blood_pools_changed |= self.blood.configure_ground(settings);
    }

    pub fn advance(&mut self, frame: &Frame<'_>, graphics: &Graphics) {
        self.configure_blood(&graphics.blood);
        let Frame {
            tick,
            camera,
            world,
            ..
        } = *frame;
        let inverse = camera.inverse();
        let center = inverse.project_point3(Vec3::ZERO);
        if graphics.effects.leaves || graphics.effects.scatter {
            self.bind_canopies(frame);
        } else {
            self.contact.canopies.clear();
        }
        // Fast-forward may advance hundreds of source updates between presentations.
        let start = self
            .tick
            .map_or(tick, |old| (old + 1).max(tick.saturating_sub(29)));
        for step in start..=tick {
            self.weather
                .tick(step, center, &self.surfaces, &graphics.weather);
            if let Some(cue) = self.weather.thunder() {
                self.thunder = Some(cue);
            }
            self.footprints.tick_contacts(
                step,
                || world.map_or_else(Vec::new, |(world, assets)| contacts(world, assets)),
                &self.surfaces,
                &graphics.weather,
                self.weather.sample(&graphics.weather, 1.0).snow,
            );
        }
        self.footprints.tick_contacts(
            tick,
            || world.map_or_else(Vec::new, |(world, assets)| contacts(world, assets)),
            &self.surfaces,
            &graphics.weather,
            self.weather.sample(&graphics.weather, 1.0).snow,
        );
        let start = self
            .contact
            .last_tick()
            .map_or(tick.saturating_sub(29), |old| {
                (old + 1).max(tick.saturating_sub(29))
            });
        for step in start..=tick {
            if !self
                .contact
                .begin_tick(step, &self.surfaces, graphics, center)
            {
                continue;
            }
            if let Some(history) = frame.contact {
                use tenchu_core::tenchu2::effects::Contact;
                let point =
                    |p: tenchu_core::math::Position| Vec3::from(p.to_array().map(|v| v as f32));
                for &event in history.events(step) {
                    match event {
                        Contact::Spark { position, parried } if graphics.effects.sparks => {
                            self.contact.spark(
                                point(position),
                                Vec3::NEG_Y,
                                graphics.effects.spark_density,
                                if parried {
                                    [0.4, 0.65, 1.0]
                                } else {
                                    [1.0, 0.64, 0.2]
                                },
                            );
                        }
                        Contact::Splash { position, size } if graphics.effects.splashes => {
                            self.contact.splash(
                                point(position),
                                (f32::from(size) / 1024.0).clamp(0.35, 3.0),
                            );
                        }
                        Contact::Ripple { position, speed } if graphics.effects.splashes => {
                            self.contact
                                .ripple(point(position), (speed as f32 / 40.0).clamp(0.25, 2.0));
                        }
                        _ => {}
                    }
                }
            }
            if step == tick
                && let Some((world, _)) = frame.world
            {
                self.contact.scatter(
                    world
                        .actors
                        .iter()
                        .zip(&world.instances)
                        .map(|(agent, instance)| {
                            let actor = &agent.actor;
                            crate::visuals::contact::StepActor {
                                id: instance.rig.root,
                                position: Vec3::from(actor.position.to_array().map(|n| n as f32)),
                                airborne: actor.terrain.floor.is_none()
                                    || actor.terrain.height.abs() > 160,
                                active: actor.health > 0 && actor.flags & 8 == 0,
                            }
                        }),
                    &self.surfaces,
                    graphics,
                    self.weather.sample(&graphics.weather, 1.0),
                    center,
                );
            }
        }
        {
            let image = frame.sprites.effects[2];
            let pools_changed = std::mem::take(&mut self.blood_pools_changed)
                | self
                    .blood
                    .ground_tick(tick, &self.surfaces, &[image; 3], &graphics.blood);
            if let Some(history) = frame.contact {
                use super::super::contact::blood::Phase;
                for (id, phase, quad) in history
                    .blood
                    .since(self.blood_serial)
                    .chain(history.blood.pools().filter(|_| pools_changed))
                {
                    if let Phase::WaterAt(started) = phase {
                        self.blood.water_contact(
                            &self.surfaces,
                            Vec3::from(quad.position.to_array().map(|n| n as f32)),
                            90.0 * (f32::from(graphics.blood.amount) / 100.0).sqrt(),
                            started,
                        );
                        continue;
                    }
                    let death =
                        quad.blood == Some(tenchu_core::tenchu2::effects::surface::Blood::Death);
                    let accepted = match phase {
                        Phase::Landed => {
                            if death {
                                graphics.blood.death == crate::settings::BloodStyle::Modern
                            } else {
                                graphics.blood.ground == crate::settings::BloodStyle::Modern
                            }
                        }
                        Phase::Faded | Phase::FadedAt(_) => {
                            if death {
                                graphics.blood.custom_death(false)
                            } else {
                                graphics.blood.ground.uses_original()
                                    && (graphics.blood.retain_original
                                        || graphics.blood.timed_original())
                            }
                        }
                        Phase::WaterAt(_) => unreachable!(),
                        Phase::Changed => {
                            death && graphics.blood.death == crate::settings::BloodStyle::Modern
                        }
                    };
                    if !accepted {
                        continue;
                    }
                    let tenchu_core::tenchu2::effects::surface::Image::Effect(image_id) =
                        quad.image
                    else {
                        continue;
                    };
                    let corners = quad.corners.map(|p| {
                        Vec3::from(
                            quad.position
                                .wrapping_add(p.map(i32::from))
                                .to_array()
                                .map(|v| v as f32),
                        )
                    });
                    let image = frame.sprites.effects[usize::from(image_id)];
                    let started = if let Phase::FadedAt(at) = phase {
                        at
                    } else {
                        tick
                    };
                    if death {
                        self.blood.surface_pool(
                            &self.surfaces,
                            crate::visuals::blood::SurfacePool {
                                id,
                                player: false,
                                corners,
                                image,
                                finished: matches!(phase, Phase::Faded | Phase::FadedAt(_)),
                                tick: started,
                            },
                        );
                    } else {
                        self.blood
                            .ground_stamp(&self.surfaces, corners, image, started);
                    }
                }
                self.blood_serial = history.blood.latest();
                self.corpse_pool_ages
                    .retain(|root, _| history.corpses.contains_key(root));
                for (&root, corpse) in history
                    .corpses
                    .iter()
                    .filter(|(_, corpse)| !corpse.source_pool)
                {
                    let age = tick.saturating_sub(corpse.tick).min(39) + 1;
                    if !pools_changed && self.corpse_pool_ages.get(&root) == Some(&age) {
                        continue;
                    }
                    self.corpse_pool_ages.insert(root, age);
                    let radius = ((age + 20) * 10) as f32;
                    let center = Vec3::from(corpse.position.to_array().map(|n| n as f32));
                    let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
                        .map(|(x, z)| center + Vec3::new(x * radius, 0.0, z * radius));
                    self.blood.surface_pool(
                        &self.surfaces,
                        crate::visuals::blood::SurfacePool {
                            id: usize::MAX - root - 1,
                            player: false,
                            corners,
                            image: frame.sprites.effects[4],
                            tick: corpse.tick + 39,
                            finished: age == 40,
                        },
                    );
                }
                const PLAYER_POOL: usize = usize::MAX;
                if let Some(corpse) = history.player_corpse.filter(|p| !p.source_pool) {
                    let age = tick.saturating_sub(corpse.tick).min(39) + 1;
                    if pools_changed || self.player_pool_age != Some(age) {
                        self.player_pool_age = Some(age);
                        let radius = ((age + 20) * 10) as f32;
                        let center = Vec3::from(corpse.position.to_array().map(|n| n as f32));
                        let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
                            .map(|(x, z)| center + Vec3::new(x * radius, 0.0, z * radius));
                        self.blood.surface_pool(
                            &self.surfaces,
                            crate::visuals::blood::SurfacePool {
                                id: PLAYER_POOL,
                                player: true,
                                corners,
                                image: frame.sprites.effects[4],
                                tick: corpse.tick + 39,
                                finished: age == 40
                                    && (graphics.blood.retain_original
                                        || graphics.blood.timed_original()
                                        || graphics.blood.death
                                            == crate::settings::BloodStyle::Modern),
                            },
                        );
                    }
                } else if self.player_pool_age.take().is_some() {
                    self.blood.forget_surface_pool(PLAYER_POOL);
                }
            }
        }
        if let Some((world, assets)) = world
            && (graphics.blood.footprints || graphics.blood.smears)
        {
            let feet = if graphics.blood.footprints {
                contacts(world, assets)
            } else {
                Vec::new()
            };
            let mut scene = world.scene.clone();
            let bodies = world
                .actors
                .iter()
                .zip(&world.instances)
                .filter(|(a, _)| {
                    a.actor.health == 0
                        && a.actor.state == tenchu_core::tenchu2::actor::State::Dead
                        && (a.actor.motion.loops == i16::MIN || a.actor.motion.action == 0xb09)
                        && a.actor.flags & 8 == 0
                        && a.actor.velocity.y == 0
                        && a.actor
                            .terrain
                            .floor
                            .is_some_and(|floor| floor.abs_diff(a.actor.position.y) <= 160)
                })
                .filter_map(|(agent, instance)| {
                    let matrix = scene.world(*instance.rig.joints.get(1)?).ok()?;
                    Some((
                        instance.rig.root,
                        Vec3::new(
                            matrix.translation.x as f32,
                            agent.actor.terrain.floor? as f32,
                            matrix.translation.z as f32,
                        ),
                    ))
                })
                .collect();
            self.blood.trail_tick(tick, &self.surfaces, feet, bodies);
        }
        self.tick = Some(tick);
        if graphics.weather.mode == WeatherMode::Original {
            self.weather = Default::default();
            self.thunder = None;
        }
    }

    pub fn update(
        &mut self,
        frame: &Frame<'_>,
        graphics: &Graphics,
        renderer: &mut Renderer,
    ) -> render_effects::Geometry {
        self.advance(frame, graphics);
        let Frame {
            tick,
            camera,
            alpha,
            ..
        } = *frame;
        renderer.set_projected_decals(self.blood.projected_pages());
        renderer.weather = self.weather.sample(&graphics.weather, 1.0);
        let mut geometry = self.weather.geometry(camera, 1.0, &graphics.weather);
        geometry.append(
            self.footprints
                .geometry(&graphics.weather, Some(camera), 0.0),
        );
        geometry.append(self.blood.pool_geometry());
        geometry.append(self.blood.temporary_ground_geometry());
        geometry.append(self.blood.water_geometry(&self.surfaces, alpha));
        geometry.append(self.contact.geometry(camera, alpha, &graphics.effects));
        geometry.append(
            self.contact
                .impact_geometry(camera, alpha, &graphics.effects),
        );
        geometry.append(
            self.spray
                .geometry(tick as f32 / 30.0, camera, &graphics.water),
        );
        geometry
    }

    pub fn audio(
        &mut self,
        settings: &crate::settings::Weather,
    ) -> (tenchu_audio::Ambience, Option<tenchu_audio::ThunderCue>) {
        (
            self.weather.ambience(&self.surfaces, settings),
            self.thunder.take(),
        )
    }
}

fn contacts(world: &World, assets: &Assets) -> Vec<(Part, Vec3, Vec3)> {
    let mut scene = world.scene.clone();
    let mut contacts = Vec::new();
    for (agent, instance) in world.actors.iter().zip(&world.instances) {
        let actor = &agent.actor;
        if actor.flags & 8 != 0 || actor.health <= 0 || actor.kind & 0xf0 == 0x70 {
            continue;
        }
        let Some(definition) = assets.resources.registry.actor(actor.definition_kind()) else {
            continue;
        };
        let parts = &assets.models[&definition.model].parts;
        for index in [8, 14] {
            let Some((&joint, part)) = instance.rig.joints.get(index).zip(parts.get(index)) else {
                continue;
            };
            let Ok(matrix) = scene.world(joint) else {
                continue;
            };
            let Some(sole) = part
                .geometry
                .iter()
                .flat_map(|g| &g.vertices)
                .map(|v| v[1])
                .max()
            else {
                continue;
            };
            contacts.push((
                Part::Actor {
                    root: instance.rig.root,
                    model: joint,
                    kind: actor.kind,
                    inspection: false,
                },
                Vec3::from(matrix.transform([0, sole, 0]).to_array().map(|v| v as f32)),
                crate::visuals::models::rotation(matrix) * Vec3::Z,
            ));
        }
    }
    contacts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires TENCHU2_DISC; authored T2 sole transforms transfer a finite trail without changing World"]
    fn native_authored_soles_transfer_blood() {
        let (mut session, _) = crate::tenchu2::native::dismemberment_tests::fixture(0);
        let mut floor = crate::render_effects::quad(
            [
                [-10000.0, 0.0, -10000.0],
                [10000.0, 0.0, -10000.0],
                [-10000.0, 0.0, 10000.0],
                [10000.0, 0.0, 10000.0],
            ],
            [[0.4; 3]; 4],
            None,
            0,
        );
        for v in &mut floor {
            v.flags = render_mesh::DOUBLE_SIDED;
            v.normal = [0.0, -1.0, 0.0];
        }
        let surfaces = Surfaces::new(&floor);
        let mut blood = crate::visuals::blood::Blood::default();
        let settings = crate::settings::Blood::modern();
        blood.ground_tick(0, &surfaces, &session.assets.sprites.effects, &settings);
        blood.surface_pool(
            &surfaces,
            crate::visuals::blood::SurfacePool {
                id: usize::MAX,
                player: false,
                corners: [
                    Vec3::new(-800.0, 0.0, -800.0),
                    Vec3::new(800.0, 0.0, -800.0),
                    Vec3::new(-800.0, 0.0, 800.0),
                    Vec3::new(800.0, 0.0, 800.0),
                ],
                image: session.assets.sprites.effects[4],
                finished: true,
                tick: 0,
            },
        );
        let initial: usize = blood.pages().map(|p| p.len()).sum();
        assert!(initial > 0);
        for tick in 1..=50 {
            let player = session.world.player;
            session.world.actors[player].actor.position.z = (tick as i32 - 1) * 120;
            session.world.publish(player, &session.assets);
            let before = postcard::to_allocvec(&session.world).unwrap();
            blood.ground_tick(tick, &surfaces, &session.assets.sprites.effects, &settings);
            blood.trail_tick(
                tick,
                &surfaces,
                contacts(&session.world, &session.assets),
                Vec::new(),
            );
            assert_eq!(postcard::to_allocvec(&session.world).unwrap(), before);
        }
        assert!(blood.pages().map(|p| p.len()).sum::<usize>() > initial + 100);
    }

    #[test]
    #[ignore = "requires Japanese TENCHU2_DISC, TENCHU_MODEL_REVIEW and GPU; verifies shared snow/rain with native geometry"]
    fn native_weather_preserves_logic_and_uses_stage_surfaces() {
        let disc =
            crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
        let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
        std::fs::create_dir_all(&output).unwrap();
        let mut session = crate::tenchu2::native::Session::load(&disc, 9, 1).unwrap();
        for _ in 0..30 {
            session.step(0).unwrap();
        }
        let before = serde_json::to_vec(&session.world).unwrap();
        for mode in [
            WeatherMode::Original,
            WeatherMode::Snow,
            WeatherMode::Rain,
            WeatherMode::Blizzard,
        ] {
            let mut graphics = Graphics {
                fog: false,
                asset_pack: false,
                ..Default::default()
            };
            graphics.weather.mode = mode;
            graphics.weather.amount = 100;
            graphics.weather.snow = 100;
            graphics.weather.pooling = 1000;
            if mode == WeatherMode::Blizzard {
                graphics.weather.wind = 100;
                graphics.weather.haze = 100;
            }
            let path = output.join(format!("native-weather-{mode:?}.png"));
            super::super::capture_frame(
                &session.assets.sprites.vram,
                &graphics,
                &path,
                |renderer| {
                    let mut drawing = super::super::Drawing::new(&session, &graphics, renderer)?;
                    drawing.update(&session, renderer, None)?;
                    if mode != WeatherMode::Original {
                        drawing.seek_weather(0, &graphics.weather);
                        drawing.update(&session, renderer, None)?;
                        assert_eq!(renderer.weather.snow, 0.0);
                        assert_eq!(renderer.weather.wet, 0.0);
                        drawing.seek_weather(60, &graphics.weather);
                        let e = drawing.scene.environment.as_mut().unwrap();
                        let eye = crate::debug::camera::Camera::from_view(
                            session.world.camera.view,
                            300.0,
                        )
                        .position;
                        assert!(
                            e.surfaces
                                .cast(eye - Vec3::Y * 5000.0, eye + Vec3::Y * 20000.0)
                                .is_some()
                        );
                        let snow = e.weather.sample(&graphics.weather, 1.0).snow;
                        let feet = contacts(&session.world, &session.assets);
                        assert!(!feet.is_empty());
                        e.footprints.tick_contacts(
                            31,
                            || feet,
                            &e.surfaces,
                            &graphics.weather,
                            snow,
                        );
                        if mode.snow() {
                            assert!(snow > 0.5);
                            assert!(
                                !e.footprints
                                    .geometry(&graphics.weather, None, 0.0)
                                    .vertices
                                    .is_empty(),
                                "native soles did not leave tracks"
                            );
                        }
                        drawing.update(&session, renderer, None)?;
                        let sample = renderer.weather;
                        drawing.update(&session, renderer, None)?;
                        assert_eq!(
                            renderer.weather.snow, sample.snow,
                            "pause must freeze accumulation"
                        );
                        assert_eq!(renderer.weather.wet, sample.wet);
                        let environment = drawing.scene.environment.as_ref().unwrap();
                        let footprints = postcard::to_allocvec(&environment.footprints).unwrap();
                        let weather = postcard::to_allocvec(&environment.weather).unwrap();
                        let mut rebuilt =
                            super::super::Drawing::new(&session, &graphics, renderer)?;
                        rebuilt.preserve_environment(&mut drawing);
                        rebuilt.update(&session, renderer, None)?;
                        let environment = rebuilt.scene.environment.as_ref().unwrap();
                        assert_eq!(
                            postcard::to_allocvec(&environment.footprints).unwrap(),
                            footprints,
                            "visual rebuild removed or advanced tracks"
                        );
                        assert_eq!(
                            postcard::to_allocvec(&environment.weather).unwrap(),
                            weather
                        );
                        drawing = rebuilt;
                    }
                    assert_eq!(serde_json::to_vec(&session.world).unwrap(), before);
                    Ok((drawing.scene, session.world.camera.view, Vec::new()))
                },
            )
            .unwrap();
        }
    }
}

#[cfg(test)]
mod vegetation_tests;
