use crate::render_mesh::Vertex;
use crate::visuals::{models::Material, vegetation::Kind};
use glam::Vec3;
use std::collections::BTreeMap;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Canopy {
    pub min: Vec3,
    pub max: Vec3,
    pub color: [f32; 3],
    pub blossom: bool,
}
impl Canopy {
    pub fn local(
        vertices: &[Vertex],
        materials: &[Material],
        rules: &BTreeMap<String, Kind>,
    ) -> Vec<Self> {
        [Kind::Blossoms, Kind::Autumn]
            .into_iter()
            .filter_map(|kind| {
                let mut min = Vec3::splat(f32::INFINITY);
                let mut max = Vec3::splat(f32::NEG_INFINITY);
                let mut tint = Tint::default();
                for (i, m) in materials
                    .iter()
                    .enumerate()
                    .filter(|(_, m)| rules.get(&m.id) == Some(&kind))
                {
                    let mut used = false;
                    for v in vertices.iter().filter(|v| v.material == i as u32 + 1) {
                        min = min.min(v.position.into());
                        max = max.max(v.position.into());
                        used = true;
                    }
                    if used {
                        tint.sample(&m.image.rgba);
                    }
                }
                if !min.is_finite() {
                    return None;
                }
                let blossom = kind == Kind::Blossoms;
                Some(Self {
                    min,
                    max,
                    color: tint.color(blossom),
                    blossom,
                })
            })
            .collect()
    }
    pub fn transformed(self, mut transform: impl FnMut(Vec3) -> Vec3) -> Self {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for x in [self.min.x, self.max.x] {
            for y in [self.min.y, self.max.y] {
                for z in [self.min.z, self.max.z] {
                    let p = transform(Vec3::new(x, y, z));
                    min = min.min(p);
                    max = max.max(p);
                }
            }
        }
        Self { min, max, ..self }
    }
}

#[derive(Default)]
pub(crate) struct Tint {
    sum: Vec3,
    count: f32,
}

impl Tint {
    pub fn sample(&mut self, pixels: &[u8]) {
        for p in pixels
            .chunks_exact(4)
            .filter(|p| p[3] > 200 && p[0] > p[1] && p[0] > 30)
        {
            self.sum += Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
            self.count += 1.;
        }
    }
    pub fn color(self, blossom: bool) -> [f32; 3] {
        let mut color = self.sum / self.count.max(1.);
        color /= color.max_element().max(1.);
        if blossom {
            color = color.lerp(Vec3::ONE, 0.4);
        }
        (color * 0.85).to_array()
    }
}

pub(crate) fn wind(weather: &crate::settings::Weather, breeze: u16) -> Vec3 {
    let strength = if weather.mode.precipitates() {
        weather.wind
    } else {
        breeze
    };
    let heading = f32::from(weather.heading).to_radians();
    Vec3::new(heading.sin(), 0.0, heading.cos()) * f32::from(strength) * 0.5
}

/// One 30 Hz source. Rebuild its still-living particles on a seek using
/// the same emission and surface contacts as real-time playback. Each
/// canopy can emit at most one leaf per tick, below the contact limit.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct Branch {
    seed: u32,
    center: Vec3,
    field: super::Contact,
    // Keep one sample per second for the host's 30-second rewind window.
    // This cache is never part of a saved game or recording.
    history: [(u32, Vec<super::Particle>); 31],
}

#[cfg(not(target_arch = "wasm32"))]
impl Branch {
    pub fn new(seed: u32, canopy: Canopy) -> Self {
        let center = (canopy.min + canopy.max) * 0.5;
        Self {
            seed,
            center,
            history: std::array::from_fn(|_| (u32::MAX, Vec::new())),
            field: super::Contact {
                canopies: vec![canopy],
                ..Default::default()
            },
        }
    }

    pub fn sample(
        &mut self,
        tick: u32,
        surfaces: &super::Surfaces,
        settings: &crate::settings::Effects,
        mut wind: impl FnMut(u32) -> Vec3,
        out: &mut super::Contact,
    ) {
        // Up to 60 seconds of life. Allow for accumulation in f32.
        const HISTORY: u32 = 60 * 30 + 1;
        let anchor = tick - tick % 30;
        let samples = self.history.len();
        let slot = |t: u32| (t / 30) as usize % samples;
        let last = self.field.tick.map(|n| n as u32);
        let (start, valid) = match last {
            Some(t) if (t..=t.saturating_add(HISTORY)).contains(&tick) => (t, t),
            _ if self.history[slot(anchor)].0 == anchor => {
                self.field
                    .particles
                    .clone_from(&self.history[slot(anchor)].1);
                (anchor, anchor)
            }
            _ => {
                self.field.clear();
                // If playback jumps backwards beyond the cached samples,
                // restore the preceding window as well. An older partial
                // history is not valid until every leaf has had time to die.
                let from = if last.is_some_and(|t| tick < t) {
                    anchor.saturating_sub((samples as u32 - 1) * 30)
                } else {
                    anchor
                };
                let start = from.saturating_sub(HISTORY);
                (start, if start == 0 { 0 } else { from })
            }
        };
        for t in start..tick {
            if t >= valid && t.is_multiple_of(30) {
                let (time, particles) = &mut self.history[slot(t)];
                if *time != t {
                    *time = t;
                    particles.clone_from(&self.field.particles);
                }
            }
            // The random numbers consumed by a birth must not shift the
            // next birth when density changes or an older tick expires.
            self.field.seed = self.seed ^ t.wrapping_mul(0x9e37_79b9).rotate_left(13);
            self.field
                .advance_with(surfaces, settings, wind(t), &[self.center]);
        }
        self.field.tick = Some(u64::from(tick));
        out.particles.extend_from_slice(&self.field.particles);
    }
}
