//! A seekable version of roof runoff. Trace a bounded set of paths on
//! fixed surfaces. Each camera selects the current point on each path
//! from the same stage clock, including after a backward seek.
use super::*;

const PERIOD: u32 = 32;

#[derive(Default)]
pub(in crate::visuals::weather) struct Catchment {
    signature: Option<(usize, u16, u16, u16)>,
    tiles: Vec<Tile>,
}

struct Tile {
    cell: [i32; 2],
    paths: Vec<Path>,
}

struct Path {
    start: Vec3,
    seed: u32,
    drip: bool,
    size: f32,
    points: Vec<(Vec3, Vec3)>,
    landing: Option<Hit>,
}

impl Path {
    fn trace(
        mut p: Particle,
        seed: u32,
        surfaces: &Surfaces,
        settings: &Settings,
        height: &impl Fn(Vec3) -> Option<f32>,
    ) -> (Self, Option<Particle>) {
        let wind = runoff_wind(settings);
        let mut path = Self {
            start: p.position,
            seed,
            drip: p.hit.is_none(),
            size: p.size,
            points: Vec::new(),
            landing: None,
        };
        let mut drip = None;
        while p.life > 0 {
            path.points.push((p.position, p.velocity));
            match p.runoff_step(surfaces, wind) {
                Motion::Stop => break,
                Motion::Travel => (),
                Motion::Edge => {
                    let below = p.position + Vec3::Y * 350.;
                    if !surfaces.blocked(p.position, below)
                        && height(below).is_none_or(|y| y > below.y)
                    {
                        drip = Some(Particle::drip(p.position, p.velocity * 0.2, settings));
                    }
                }
                Motion::Landed(hit) => {
                    path.landing = Some(hit);
                    break;
                }
            }
            if p.hit.is_none()
                && let Some(y) = height(p.position)
                && p.position.y >= y
            {
                if let Some(previous) = height(p.previous)
                    && p.previous.y < previous
                {
                    let d = p.position.y - y;
                    let fraction = d / (d + previous - p.previous.y);
                    path.landing = Some(Hit {
                        position: p.position.lerp(p.previous, fraction),
                        normal: Vec3::NEG_Y,
                        fraction: 1. - fraction,
                        flags: render_mesh::FOG,
                    });
                }
                break;
            }
        }
        (path, drip)
    }

    fn sample(&self, weather: &mut Weather, fields: u32, intensity: f32) {
        // Random thinning at a fixed wet-roof cadence keeps in-flight
        // droplets on their paths as the rain gets heavier.
        let period = if self.drip {
            u32::from(interval(1., 1.))
        } else {
            PERIOD
        };
        let tick = fields / 2;
        let mut age = (tick + (self.seed % period)) % period;
        let end = self.points.len() as u32;
        while age <= tick && age < end + 14 && weather.runoff.len() < RUNOFF_LIMIT {
            let release = tick - age;
            let mut lane = self.seed ^ release.wrapping_mul(0x9e3779b9);
            if random(&mut lane) <= intensity {
                if age < end {
                    let (mut position, velocity) = self.points[age as usize];
                    if fields & 1 != 0 {
                        if let Some(next) = self.points.get(age as usize + 1) {
                            position = position.lerp(next.0, 0.5);
                        } else if let Some(hit) = self.landing {
                            position = position.lerp(hit.position, 0.5);
                        }
                    }
                    weather.runoff.push(Particle {
                        position,
                        previous: position,
                        velocity,
                        size: self.size,
                        life: 1,
                        hit: None,
                    });
                } else if let Some(hit) = self.landing
                    && weather.splashes.len() < SPLASH_LIMIT
                {
                    weather.splashes.push(Splash {
                        hit,
                        age: (age - end) as u16,
                    });
                }
            }
            age += period;
        }
    }
}

impl Tile {
    fn trace(
        cell: [i32; 2],
        stage: usize,
        settings: &Settings,
        surfaces: &Surfaces,
        height: &impl Fn(Vec3) -> Option<f32>,
    ) -> Self {
        let [x, z] = cell;
        let mut seed = (x as u32).wrapping_mul(0x9e3779b9)
            ^ (z as u32).rotate_left(16).wrapping_mul(0x85ebca6b)
            ^ (stage as u32).wrapping_mul(0xc2b2ae35);
        let bottom = surfaces.bottom() + 100.;
        let mut paths = Vec::new();
        // A tile is one quarter of the shared 20 m rain square, so a
        // cycle has 1, 2 or 3 fresh roof samples per step here.
        for _ in 0..PERIOD * (1 + u32::from(settings.quality.min(2))) {
            let top = Vec3::new(
                (x as f32 + random(&mut seed)) * RADIUS,
                surfaces.top() - 100.,
                (z as f32 + random(&mut seed)) * RADIUS,
            );
            let size = 4. + random(&mut seed) * 3.;
            let Some(hit) = surfaces.cast(top, Vec3 { y: bottom, ..top }) else {
                continue;
            };
            if !exposed_roof(&hit, surfaces, settings)
                || height(hit.position).is_some_and(|y| y < hit.position.y - 5.)
            {
                continue;
            }
            let (run, edge) =
                Path::trace(Particle::flow(hit, size), seed, surfaces, settings, height);
            paths.push(run);
            if let Some(drip) = edge {
                paths.push(Path::trace(drip, !seed, surfaces, settings, height).0);
            }
        }
        Self { cell, paths }
    }
}

impl Catchment {
    pub(in crate::visuals::weather) fn sample(
        &mut self,
        weather: &mut Weather,
        fields: u32,
        eye: Vec3,
        settings: &Settings,
        surfaces: &Surfaces,
        height: impl Fn(Vec3) -> Option<f32>,
    ) {
        let intensity = flow(settings) * weather.wet;
        if !settings.runoff || !settings.mode.rain() || intensity == 0. {
            return;
        }
        let stage = weather.climate.stage;
        let sig = (stage, settings.wind, settings.heading, settings.quality);
        if self.signature != Some(sig) {
            self.signature = Some(sig);
            self.tiles.clear();
        }
        let [x, z] =
            [eye.x, eye.z].map(|v| ((v / RADIUS).floor() as i32).clamp(i32::MIN + 1, i32::MAX - 1));
        self.tiles
            .retain(|t| t.cell[0].abs_diff(x) <= 1 && t.cell[1].abs_diff(z) <= 1);
        // Visit in world order even when just one column needs retracing.
        for i in -1..=1 {
            for j in -1..=1 {
                let cell = [x + i, z + j];
                let tile = if let Some(index) = self.tiles.iter().position(|t| t.cell == cell) {
                    self.tiles.remove(index)
                } else {
                    Tile::trace(cell, stage, settings, surfaces, &height)
                };
                self.tiles.push(tile);
            }
        }
        let mut nearby: Vec<_> = self
            .tiles
            .iter()
            .flat_map(|tile| &tile.paths)
            .filter(|path| path.start.distance_squared(eye) < RADIUS * RADIUS)
            .collect();
        nearby.sort_by(|a, b| {
            a.start
                .distance_squared(eye)
                .total_cmp(&b.start.distance_squared(eye))
        });
        let mut edges = Vec::new();
        for path in nearby {
            if weather.runoff.len() >= RUNOFF_LIMIT {
                break;
            }
            if path.drip {
                if edges.len() >= EAVE_LIMIT
                    || edges
                        .iter()
                        .any(|p: &Vec3| p.distance_squared(path.start) < 250. * 250.)
                {
                    continue;
                }
                edges.push(path.start);
            }
            path.sample(weather, fields, intensity);
        }
    }
}
