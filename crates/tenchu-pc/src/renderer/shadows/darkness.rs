//! RFD supplies skinned draw records and two possible receiver views.
use super::*;
use crate::visuals::sky::Daylight;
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
    settings: crate::settings::Lighting,
    water: crate::settings::Water,
    daylight: Option<Daylight>,
    lights: Vec<Light>,
}

pub(crate) struct Scene<'a> {
    pub graphics: &'a crate::settings::Graphics,
    pub lights: &'a [Light],
    pub second: Option<Mat4>,
    pub daylight: Option<Daylight>,
    pub tick: u32,
}

impl Scene<'_> {
    pub fn time(&self) -> f32 {
        self.tick as f32 / tenchu_rfd::TICKS_PER_SECOND as f32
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
        if self.last.as_ref().is_some_and(|s| {
            s.tick == scene.tick
                && s.camera == camera
                && s.daylight == scene.daylight
                && s.settings == *settings
                && s.water == scene.graphics.water
                && s.lights == scene.lights
        }) {
            return;
        }
        let mut frame = crate::renderer::sun::Frame::new(settings, scene.daylight);
        frame.visual_time = scene.time();
        frame.elapsed = self
            .last
            .as_ref()
            .and_then(|s| scene.tick.checked_sub(s.tick))
            .map(|d| d as f32 / tenchu_rfd::TICKS_PER_SECOND as f32);
        let snapshot = self.last.get_or_insert_with(|| Snapshot {
            tick: scene.tick,
            camera,
            settings: settings.clone(),
            water: scene.graphics.water.clone(),
            daylight: scene.daylight,
            lights: Vec::new(),
        });
        snapshot.tick = scene.tick;
        snapshot.camera = camera;
        snapshot.daylight = scene.daylight;
        snapshot.settings.clone_from(settings);
        snapshot.water.clone_from(&scene.graphics.water);
        snapshot.lights.clear();
        snapshot.lights.extend_from_slice(scene.lights);
        let maps = &mut self.maps;
        maps.configure(device, &frame, scene.lights.len(), false);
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
                    let (depth, size) = if index == FACES - 1 {
                        (&maps.sun, maps.sun_resolution)
                    } else {
                        (&maps.views[index], maps.point_sizes[index / 6])
                    };
                    ShadowFace {
                        matrix,
                        depth: depth.clone(),
                        size,
                        readable: maps.gl.then(|| maps.readable.face(index).clone()),
                        emission: [options[4], options[5], options[6], options[8]],
                    }
                },
            )
            .collect();
        let lighting = Lighting {
            units: UNITS,
            enabled: frame.settings.enabled,
            relighting: scene.daylight.map_or(0., |sky| sky.relighting),
            day: frame.day,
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
    let receiver = include_str!("darkness.wgsl");
    let bounds = include_str!("bounds_query.wgsl");
    format!(
        r#"
const LIGHTING_ENABLED = true;
const MAX_SCENE_LIGHTS = {MAX_SCENE_LIGHTS}u;
const MAX_LIGHTS = {MAX_LIGHTS}u;
const SHADOW_FACES = {FACES}u;
const SHADOW_FILTER_SAMPLES = {FILTER_SAMPLES}u;
const SHADOW_FILTER_TAPS = {FILTER_SAMPLES}u;
const SHADOW_FILTER_GROUP = {FILTER_GROUP_SAMPLES}u;
const SHADOW_BOUND_TILE = {BOUNDS_TILE}u;
const SHADOW_NEAR:f32 = {NEAR};
const ADAPTIVE_SHADOWS = false;
const COARSE_SHADOWS = false;
const WEATHER_ENABLED = false;
const FLAME_MOTION = true;
{shared}
{depth}
{bounds}
{water}
{receiver}
"#
    )
    .replace("@group(1)", "@group(3)")
}
