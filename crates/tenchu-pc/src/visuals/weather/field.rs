//! Seekable precipitation for a host that records the stage clock but
//! doesn't store a cloud in every rewind frame.
use super::*;
use crate::renderer::Frustum;
use glam::DVec3;

/// Wetness and snow are stage-wide. Each 30 Hz step is counted once,
/// irrespective of which camera rendered or whether the host skipped a draw.
#[derive(Default)]
pub(crate) struct Accumulation {
    prior: Option<Settings>,
    weather: Weather,
}

pub(crate) struct Runoff {
    surfaces: Surfaces,
    paths: runoff::Catchment,
}

impl Runoff {
    pub(crate) fn surfaces(&self) -> &Surfaces {
        &self.surfaces
    }

    pub(crate) fn new(surfaces: Surfaces) -> Self {
        Self {
            surfaces,
            paths: Default::default(),
        }
    }
}

impl Accumulation {
    pub(crate) fn sample(
        &mut self,
        fields: u32,
        climate: Climate,
        settings: &Settings,
    ) -> SurfaceWeather {
        if matches!(settings.mode, WeatherMode::Clear | WeatherMode::Original)
            || settings.amount == 0
        {
            return SurfaceWeather::default();
        }
        let end = u64::from(fields / 2);
        let weather = &mut self.weather;
        if weather.tick.is_some_and(|tick| tick > end)
            || weather.climate != climate
            || self.prior.as_ref().is_none_or(|p| {
                p.mode != settings.mode
                    || p.amount != settings.amount
                    || p.pooling != settings.pooling
                    || p.forecast != settings.forecast
            })
        {
            self.prior = Some(settings.clone());
            *weather = Weather {
                climate,
                ..Default::default()
            };
        }
        let start = weather.tick.unwrap_or(0);
        if settings.mode == WeatherMode::Random {
            for conditions in settings
                .forecast
                .series(start, climate)
                .take((end - start) as usize)
            {
                weather.mode = conditions.mode;
                weather.accumulate(&settings.resolved(conditions));
            }
        } else {
            weather.mode = settings.mode;
            for _ in start..end {
                let previous = (weather.wet, weather.puddles, weather.snow);
                weather.accumulate(settings);
                if previous == (weather.wet, weather.puddles, weather.snow) {
                    break;
                }
            }
        }
        weather.tick = Some(end);
        weather.sample(settings, (fields & 1) as f32 * 0.5)
    }

    pub(crate) fn field(
        &mut self,
        fields: u32,
        (camera, eye): (Mat4, Vec3),
        settings: &Settings,
        surfaces: &Surfaces,
        height: impl Fn(Vec3) -> Option<f32>,
        runoff: Option<&mut Runoff>,
    ) -> Geometry {
        let weather = &mut self.weather;
        weather.populate(fields, camera, eye, settings, surfaces, &height);
        if let Some(roof) = runoff {
            roof.paths
                .sample(weather, fields, eye, settings, &roof.surfaces, height);
        }
        weather.geometry_from(camera, 1., settings, Some(eye))
    }

    pub(crate) fn flash(&self, settings: &Settings) -> f32 {
        self.weather.storm.flash(settings, 1.)
    }
}

impl Weather {
    /// Reuse the shared drop sizes, speeds, splashes and soft geometry.
    /// Tile world space around the eye. Moving between two local cameras
    /// changes the selected copies, never the active clock or lane seeds.
    fn populate(
        &mut self,
        fields: u32,
        camera: Mat4,
        eye: Vec3,
        settings: &Settings,
        surfaces: &Surfaces,
        height: impl Fn(Vec3) -> Option<f32>,
    ) {
        self.reset_particles(settings.mode);
        self.seed = (self.climate.stage as u32).wrapping_mul(0x9e3779b9);
        self.storm = Storm::field(fields / 2, eye, settings);
        let time = f64::from(fields) * 0.5;
        let frustum = Frustum::new(camera);
        for i in 0..settings.particles() {
            let radius = if i % 3 == 2 {
                f32::from(settings.distance) * 1000.
            } else {
                RADIUS
            };
            let bounds = Vec3::new(radius, HEIGHT * 0.5, radius).as_dvec3();
            let origin = DVec3::new(
                self.random().into(),
                self.random().into(),
                self.random().into(),
            ) * (2. * bounds);
            let velocity = self.velocity(settings);
            let size = self.size(radius);
            // Do the reduction before converting to f32 so late playback
            // and fast rain retain subpixel motion.
            let relative = origin + velocity.as_dvec3() * time - eye.as_dvec3();
            let position = eye + ((relative + bounds).rem_euclid(2. * bounds) - bounds).as_vec3();
            let extent = Vec3::splat((velocity.length() + size).max(120.));
            if !frustum.contains([position - extent, position + extent], 2.) {
                continue;
            }
            let top =
                position - velocity * ((position.y - surfaces.top() + 100.).max(100.) / velocity.y);
            let hit = surfaces.cast(top, position);
            if let Some(hit) = hit {
                if self.mode.rain() && self.splashes.len() < SPLASH_LIMIT {
                    let age = ((position.y - hit.position.y) / velocity.y) as u16;
                    if age < 14 && height(hit.position).is_none_or(|y| y > hit.position.y) {
                        self.splashes.push(Splash { hit, age });
                    }
                }
                continue;
            }
            if let Some(y) = height(position)
                && position.y >= y
            {
                if self.mode.rain()
                    && self.splashes.len() < SPLASH_LIMIT
                    && let Some(splash) = landing(position, velocity, y, &height)
                {
                    self.splashes.push(splash);
                }
                continue;
            }
            self.particles.push(Particle {
                previous: position,
                position,
                velocity,
                size,
                hit: None,
                life: 1,
            });
        }
    }
}

/// Recover only the short-lived landing, tracing the same falling line
/// backwards through the height samples.
fn landing(
    mut point: Vec3,
    velocity: Vec3,
    mut ground: f32,
    height: &impl Fn(Vec3) -> Option<f32>,
) -> Option<Splash> {
    for age in 0..14 {
        let previous = point - velocity;
        let y = height(previous)?;
        if previous.y < y {
            let distance = point.y - ground;
            let fraction = distance / (distance + y - previous.y);
            let position = point.lerp(previous, fraction);
            return Some(Splash {
                hit: Hit {
                    position,
                    normal: Vec3::NEG_Y,
                    fraction,
                    flags: render_mesh::FOG,
                },
                age,
            });
        }
        point = previous;
        ground = y;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulated_ground_matches_shared_weather_after_skips_and_reverse_seeks() {
        let climate = Climate {
            stage: 13,
            snow: false,
        };
        let mut settings = Settings {
            quality: 0,
            amount: 95,
            ..Default::default()
        };
        settings.forecast.interval = 5;
        settings.forecast.minimum = 12;
        settings.forecast.maximum = 22;
        settings.forecast.chance = 70;
        settings.forecast.fade = 2;
        let mut ground = Accumulation::default();
        let mut reference = Weather {
            climate,
            ..Default::default()
        };
        let surfaces = Surfaces::default();
        for (mode, kind) in [
            (WeatherMode::Rain, 0),
            (WeatherMode::Blizzard, 0),
            (WeatherMode::Random, 1),
            (WeatherMode::Random, 2),
        ] {
            settings.mode = mode;
            settings.forecast.kind = kind;
            for seconds in [0, 3, 16, 27, 82, 120, 19, 20, 120] {
                reference.seek(seconds, 0, Vec3::ZERO, &surfaces, &settings);
                let expected = reference.sample(&settings, 0.);
                for offset in [0, 1, 0] {
                    let current =
                        ground.sample(60 * u32::from(seconds) + offset, climate, &settings);
                    assert_eq!(
                        (current.wet, current.snow, current.puddles),
                        (expected.wet, expected.snow, expected.puddles),
                        "{mode:?} at {seconds}s"
                    );
                }
            }
        }
        settings.mode = WeatherMode::Rain;
        let saturated = ground.sample(u32::MAX, climate, &settings);
        assert_eq!(saturated.puddles, 0.55);
        assert_eq!(saturated.wet, 0.7);
    }

    #[test]
    fn field_uses_half_steps_and_rebuilds_each_seek() {
        let settings = Settings {
            mode: WeatherMode::Snow,
            amount: 100,
            wind: 20,
            heading: 90,
            ..Default::default()
        };
        let camera = Mat4::perspective_lh(1.5, 1.5, 10., 200_000.);
        let eye = Vec3::ZERO;
        let surfaces = Surfaces::default();
        let mut weather = Accumulation::default();
        let sample = |weather: &mut Accumulation, time| {
            let geometry = weather.field(time, (camera, eye), &settings, &surfaces, |_| None, None);
            bytemuck::cast_slice::<_, u8>(&geometry.vertices).to_vec()
        };
        let start = sample(&mut weather, 1_000_000);
        assert!(!start.is_empty());
        let first = weather.weather.particles.clone();
        let next = sample(&mut weather, 1_000_001);
        assert!(start != next);
        let pair = first
            .iter()
            .find_map(|a| {
                weather
                    .weather
                    .particles
                    .iter()
                    .find(|b| a.size == b.size && a.position.distance(b.position) < 100.)
                    .map(|b| (a, b))
            })
            .unwrap();
        assert!(pair.0.velocity.x > 0. && pair.0.velocity.z.abs() < 0.01);
        assert!((pair.0.position + 0.5 * pair.0.velocity).distance(pair.1.position) < 0.05);
        assert!(start == sample(&mut weather, 1_000_000));
        assert!(
            weather
                .field(
                    1_000_000,
                    (camera, eye),
                    &settings,
                    &surfaces,
                    |_| Some(-100_000.),
                    None
                )
                .vertices
                .is_empty()
        );
    }

    #[test]
    fn storm_seek_reproduces_bolt_and_flash_independently_of_view() {
        let settings = Settings {
            mode: WeatherMode::Snowstorm,
            lightning_interval: 8,
            ..Default::default()
        };
        let sample = |tick, center| {
            let storm = Storm::field(tick, center, &settings);
            let mut vertices = Vec::new();
            storm.append(&mut vertices, Vec3::Z, &settings, 1.);
            (storm.flash(&settings, 1.), vertices)
        };
        let flash = (0..240).find(|&i| sample(i, Vec3::ZERO).0 > 0.).unwrap();
        assert!(sample(flash + 18, Vec3::ZERO).1.is_empty());
        let (strength, near) = sample(flash, Vec3::ZERO);
        let (other, far) = sample(flash, Vec3::X * 8000.);
        assert_eq!(strength, other);
        assert!(!near.is_empty());
        assert_eq!(near.len(), far.len());
        assert!((far[0].position[0] - near[0].position[0] - 8000.).abs() < 0.1);
    }
}
