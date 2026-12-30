//! Optional scene sky. Elapsed time lives in the existing 60 Hz stage
//! weather task, so both views and a restored world sample the same sky.
use super::{Gpu, Options, World};
use crate::{
    renderer::{sky::Background, sun},
    settings,
    visuals::sky::Daylight,
};
use glam::{Mat4, Vec3};
use tenchu_rfd::gpu::{SkyDrawing, SkyTarget};

fn minutes(sky: &settings::Sky, fields: u32) -> f64 {
    let elapsed = u64::from(fields) * u64::from(sky.speed.min(120));
    (f64::from(sky.time) + (elapsed % 86400) as f64 / 60.).rem_euclid(1440.)
}

impl Options {
    pub(super) fn scene_sky(&self, world: &World) -> bool {
        let m = &world.mission;
        self.shading
            && !m.in_cutscene
            && m.game.cutscene_status & 1 == 0
            && !m.game.event_active
            && !m.game.hidden
            && world
                .story
                .as_ref()
                .is_none_or(|s| s.projection().is_none())
    }

    pub(super) fn daylight(&self, world: &World) -> Option<Daylight> {
        (self.sky.enabled && self.scene_sky(world)).then(|| {
            let fields = world.mission.particles.stage.weather_fields();
            Daylight::at(minutes(&self.sky, fields), &self.sky)
        })
    }

    pub(super) fn sky_key(&self, world: &World) -> Option<(Vec3, Vec3, f32)> {
        if let Some(s) = self.daylight(world) {
            return Some((s.direction, s.color * s.strength, s.day));
        }
        let light = &self.lighting.directional;
        (self.lighting.enabled && light.intensity != 0 && self.scene_sky(world)).then(|| {
            (
                sun::direction(light),
                Vec3::from(sun::color(light)) * (f32::from(light.intensity) / 400.),
                0.,
            )
        })
    }
}

pub(super) struct ActorSky<'a> {
    pub daylight: Daylight,
    pub cover: &'a crate::visuals::surfaces::Surfaces,
    pub shelter: bool,
    pub shadows: bool,
}

pub(super) struct Key {
    ambient: Vec3,
    direction: Vec3,
    color: Vec3,
}

impl ActorSky<'_> {
    pub fn key(&self, world: &World, bounds: [Vec3; 2], shaded: bool) -> Option<Key> {
        let center = (bounds[0] + bounds[1]) * 0.5;
        let point = center * super::weather::UNITS;
        if self.shelter
            && (shaded
                || !super::weather::exposed(
                    point,
                    Vec3::Y,
                    self.cover,
                    &tenchu_kurenai::ground::Ground::new(&world.stage),
                ))
        {
            return None;
        }
        let s = self.daylight;
        let visible = !self.shadows || self.cover.exposed(point, -s.direction);
        let tint = Vec3::ONE.lerp(Vec3::new(0.6, 0.75, 1.), s.tint);
        // The skin packet adds in display RGB. Match the two endpoints
        // of the linear scenery shader (back-facing and normal incidence).
        let ambient = tint * s.ambient;
        let diffuse = ambient.powf(1. / 2.2);
        Some(Key {
            ambient: diffuse,
            direction: s.direction,
            color: if visible {
                (ambient + s.color * s.strength).powf(1. / 2.2) - diffuse
            } else {
                Vec3::ZERO
            },
        })
    }
}

impl Key {
    pub fn apply(&self, light: &mut tenchu_assets::kurenai::scenery::ModelLighting) {
        // _getModelLightMatrix3 uses the final lane for the stage key.
        // Leave the character's two local lamp slots exactly as chosen.
        light.ambient = self.ambient.to_array();
        light.directions[2] = self.direction.to_array();
        light.colors[2] = self.color.to_array();
    }
}

#[derive(Default)]
pub(super) struct Dome(Option<SkyDrawing>);

impl Dome {
    pub fn prepare(
        &mut self,
        gpu: &Gpu,
        world: &World,
        options: &Options,
        camera: Mat4,
        horizon: Vec3,
        exposure: f32,
    ) {
        Background {
            settings: &options.sky,
            daylight: options.daylight(world),
            camera,
            second: None,
            horizon,
            time: world.mission.particles.stage.weather_fields() as f32 / 60.,
            exposure: exposure.powf(2.2),
            // Kurenai applies its haze and storm flash later in screen space.
            weather: [0.; 4],
        }
        .prepare(|sky, panorama, atmosphere| {
            let target = SkyTarget {
                color: gpu.format,
                depth: wgpu::TextureFormat::Depth32Float,
                samples: gpu.samples(),
            };
            SkyDrawing::prepare(
                &mut self.0,
                &gpu.device,
                &gpu.queue,
                target,
                sky,
                panorama,
                atmosphere,
            );
        });
    }

    pub fn draw(&self, gpu: &Gpu, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(ref drawing) = self.0 {
            gpu.draw_sky(pass, drawing);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kurenai_sky_timeline_and_distant_views() {
        let sky = settings::Sky {
            time: 1439,
            speed: 1,
            ..Default::default()
        };
        assert_eq!(minutes(&sky, 60), 0.);
        let far = 49_000 * 86_400 + 30;
        assert_eq!(minutes(&sky, far), 1439.5);
        let config = settings::Directional {
            radius: 15,
            ..Default::default()
        };
        let direction = sun::direction(&config);
        let a = Mat4::IDENTITY;
        let offset = Vec3::new(90_000., 0., 20_000.);
        let b = Mat4::from_translation(-offset);
        let map = sun::matrix(&config, a, direction, Some(b));
        assert_eq!(map, sun::matrix(&config, b, direction, Some(a)));
        for eye in [Vec3::ZERO, offset] {
            let p = map.project_point3(eye + Vec3::Z * 8000.);
            assert!(p.truncate().abs().max_element() < 0.85 && (0.0..1.).contains(&p.z));
        }
    }
}
