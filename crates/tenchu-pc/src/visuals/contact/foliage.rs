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
