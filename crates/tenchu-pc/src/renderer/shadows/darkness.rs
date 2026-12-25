//! RFD supplies skinned draw records and two possible receiver views.
use super::*;
use crate::visuals::{sky::Daylight, weather::SurfaceWeather};
use tenchu_rfd::gpu::{Lighting, Renderer, ShadowFace};

/// Convert the Xbox stage's centimetres to the shared light grid's millimetres.
pub(crate) const UNITS: f32 = 10.;

pub(crate) struct Stage {
    maps: Shadows,
    last: Option<Snapshot>,
}

struct Snapshot {
    tick: u32,
    camera: Mat4,
    second: Option<Mat4>,
    settings: crate::settings::Lighting,
    water: crate::settings::Water,
    weapon_reflections: u16,
    weather: crate::settings::Weather,
    sample: SurfaceWeather,
    daylight: Option<Daylight>,
    shelter: bool,
    lights: Vec<Light>,
}

pub(crate) struct Scene<'a> {
    pub graphics: &'a crate::settings::Graphics,
    pub lights: &'a [Light],
    pub second: Option<Mat4>,
    pub daylight: Option<Daylight>,
    pub weather: SurfaceWeather,
    pub tick: u32,
}

impl Scene<'_> {
    pub fn time(&self) -> f32 {
        self.tick as f32 / tenchu_rfd::TICKS_PER_SECOND as f32
    }
    pub fn billboard(projection: Mat4) -> glam::Mat3 {
        let axes = projection.transpose();
        glam::Mat3::from_cols(
            axes.x_axis.truncate().normalize_or_zero(),
            -axes.y_axis.truncate().normalize_or_zero(),
            axes.w_axis.truncate().normalize_or_zero(),
        )
    }

    pub fn projection(matrix: Mat4) -> Mat4 {
        matrix * Mat4::from_scale(Vec3::new(1., -1., 1.) / UNITS)
    }
}

impl Stage {
    pub(crate) fn new(device: &wgpu::Device, gl: bool) -> Self {
        Self {
            maps: Shadows::create(device, None, gl),
            last: None,
        }
    }

    pub(crate) fn suspend(&mut self) {
        self.last = None;
        self.maps.selection = Default::default();
        self.maps.point_sizes.fill(1);
    }

    pub(crate) fn apply(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        renderer: &mut Renderer,
        game: &tenchu_rfd::Game<impl tenchu_assets::ReadAt>,
        camera: Mat4,
        scene: &Scene<'_>,
    ) {
        let settings = &scene.graphics.lighting;
        let shelter = scene.daylight.is_some() && scene.graphics.sky.rfd_shelter;
        if self.last.as_ref().is_some_and(|s| {
            s.tick == scene.tick
                && s.camera == camera
                && s.second == scene.second
                && s.daylight == scene.daylight
                && s.shelter == shelter
                && s.settings == *settings
                && s.water == scene.graphics.water
                && s.weapon_reflections == scene.graphics.weapon_reflections
                && s.weather == scene.graphics.weather
                && s.sample == scene.weather
                && s.lights == scene.lights
        }) {
            return;
        }
        let mut frame = crate::renderer::sun::Frame::new(settings, scene.daylight)
            .with_weather(scene.weather, &scene.graphics.weather);
        if shelter {
            frame.indoor_ambient = Some(if settings.enabled {
                f32::from(settings.ambient) / 100.
            } else {
                1.
            });
            // Reuse both precipitation depth maps, even during clear weather.
            frame.weather_resolution = frame.weather_resolution.max(512);
        }
        frame.adaptive_shadows = true;
        frame.radius_scaled_shadows = true;
        frame.visual_time = scene.time();
        frame.elapsed = self
            .last
            .as_ref()
            .and_then(|s| scene.tick.checked_sub(s.tick))
            .map(|d| d as f32 / tenchu_rfd::TICKS_PER_SECOND as f32);
        let snapshot = self.last.get_or_insert_with(|| Snapshot {
            tick: scene.tick,
            camera,
            second: scene.second,
            settings: settings.clone(),
            water: scene.graphics.water.clone(),
            weapon_reflections: scene.graphics.weapon_reflections,
            weather: scene.graphics.weather.clone(),
            sample: scene.weather,
            daylight: scene.daylight,
            shelter,
            lights: Vec::new(),
        });
        snapshot.tick = scene.tick;
        snapshot.camera = camera;
        snapshot.second = scene.second;
        snapshot.daylight = scene.daylight;
        snapshot.shelter = shelter;
        snapshot.settings.clone_from(settings);
        snapshot.water.clone_from(&scene.graphics.water);
        snapshot.weapon_reflections = scene.graphics.weapon_reflections;
        snapshot.weather.clone_from(&scene.graphics.weather);
        snapshot.sample = scene.weather;
        snapshot.lights.clear();
        snapshot.lights.extend_from_slice(scene.lights);
        let maps = &mut self.maps;
        // A hit can add and remove several lights over consecutive ticks.
        // Keep the allocated faces, but only draw the current selection.
        let capacity = if maps.resolution == settings.resolution {
            maps.views.len() / 6
        } else {
            0
        };
        maps.configure(device, &frame, scene.lights.len().max(capacity), false);
        let (views, _) = maps.prepare(
            queue,
            &frame,
            Scene::projection(camera),
            scene.lights,
            &[],
            scene.second.map(Scene::projection),
        );
        let faces = views
            .into_iter()
            .map(
                |Face {
                     index,
                     matrix,
                     options,
                 }| {
                    let (depth, size) = if index >= FACES {
                        (&maps.weather_layers[index - FACES], maps.weather_resolution)
                    } else if index == FACES - 1 {
                        (&maps.sun, maps.sun_resolution)
                    } else {
                        (&maps.views[index], maps.point_sizes[index / 6])
                    };
                    ShadowFace {
                        shelter: index >= FACES,
                        matrix,
                        depth: depth.clone(),
                        size,
                        readable: maps.gl.then(|| maps.readable.face(index).clone()),
                        emission: [options[4], options[5], options[6], options[8]],
                        source_size: if index < FACES - 1 { options[7] } else { 0. },
                    }
                },
            )
            .collect();
        let lighting = Lighting {
            units: UNITS,
            enabled: frame.settings.enabled || frame.weather_resolution > 1,
            relighting: scene.daylight.map_or(0., |sky| sky.relighting),
            day: frame.day,
            horizon: scene.daylight.map(|sky| sky.horizon.to_array()),
            weapon_reflections: f32::from(scene.graphics.weapon_reflections) / 100.,
            water: crate::visuals::water::darkness::prepare(
                game,
                &scene.graphics.water,
                [
                    Some(Scene::projection(camera)),
                    scene.second.map(Scene::projection),
                ],
            ),
            bindings: maps.bindings.clone(),
            faces,
        };
        renderer.set_lighting(device, lighting, || (maps.layout.clone(), shader(maps.gl)));
    }
}

fn shader(gl: bool) -> String {
    let depth = if gl {
        include_str!("../depth_gl.wgsl")
    } else {
        include_str!("../depth.wgsl")
    };
    let shared = include_str!("../lighting.wgsl");
    let water = include_str!("../water.wgsl");
    let mist = include_str!("../mist.wgsl");
    let weather = include_str!("../weather.wgsl");
    let gradient = include_str!("../sky_gradient.wgsl");
    let ray = include_str!("../rain_ray.wgsl");
    let receiver = include_str!("darkness.wgsl");
    let bounds = include_str!("bounds_query.wgsl");
    format!(
        r#"
const LIGHTING_ENABLED = true;
const MAX_SCENE_LIGHTS = {MAX_SCENE_LIGHTS}u;
const MAX_LIGHTS = {MAX_LIGHTS}u;
const SHADOW_FACES = {FACES}u;
const SHADOW_FILTER_SAMPLES = {FILTER_SAMPLES}u;
const SHADOW_FILTER_TAPS = {ADAPTIVE_FILTER_SAMPLES}u;
const SHADOW_FILTER_GROUP = {FILTER_GROUP_SAMPLES}u;
const SHADOW_BOUND_TILE = {BOUNDS_TILE}u;
const SHADOW_NEAR:f32 = {NEAR};
const ADAPTIVE_SHADOWS = true;
const COARSE_SHADOWS = false;
const WEATHER_ENABLED = true;
const RAIN_ENABLED = true;
const FLAME_MOTION = true;
{shared}
{depth}
{bounds}
{water}
{ray}
{mist}
{weather}
{gradient}
{receiver}
"#
    )
    .replace("@group(1)", "@group(3)")
}
