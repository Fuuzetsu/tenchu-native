use super::{
    stages::{Layer, Stage, Triangle, Vertex},
    texture::Image,
};
use crate::{
    Result,
    model::{Corner, Face, Geometry, Part},
};
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Scene {
    pub stage: u8,
    pub variant: u32,
    pub chunks: Vec<Chunk>,
    pub textures: Vec<Image>,
    pub texture_names: Vec<String>,
    pub bounds: [f32; 4],
    pub mesh_collision: bool,
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Chunk {
    pub position: [i16; 3],
    pub triangles: Vec<Triangle>,
}

impl Scene {
    const ARENA: u32 = u32::MAX;
    pub const STUDIO: u8 = u8::MAX;

    pub fn studio(area: super::stages::Area) -> Result<Self> {
        let stage = Stage {
            id: Self::STUDIO,
            areas: vec![area],
            regions: vec![],
        };
        Self::build(&stage, 0, &[Layer { area: 0, kind: 0 }])
    }

    pub fn new(stage: &Stage, region: usize) -> Result<Self> {
        let region = stage.regions.get(region).ok_or("Missing stage region")?;
        Self::build(stage, region.variant, &region.layers)
    }

    pub fn arena(stage: &Stage) -> Result<Self> {
        let mut layers = Vec::new();
        let mut used = std::collections::BTreeSet::new();
        // Geometry is already in shared stage coordinates. Draw slots are
        // streaming destinations, so distinct meshes can reuse a slot.
        for region in &stage.regions {
            let mesh = region.variant;
            if (stage.id, mesh) == (0, 14) {
                // Tesshu's event-only room replaces the normal scenery.
                continue;
            }
            if matches!(stage.id, 4 | 5 | 10) && !used.insert(mesh) {
                continue;
            }
            layers.extend_from_slice(&region.layers);
        }
        Self::build(stage, Self::ARENA, &layers)
    }

    fn build(stage: &Stage, variant: u32, layers: &[Layer]) -> Result<Self> {
        let mut out = Self {
            stage: stage.id,
            variant,
            chunks: Vec::new(),
            textures: Vec::new(),
            texture_names: Vec::new(),
            bounds: [
                f32::INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::NEG_INFINITY,
            ],
            mesh_collision: false,
        };
        let mut chunks = BTreeMap::<[i16; 3], Vec<Triangle>>::new();
        let mut count = 0;
        let mut shared = std::collections::HashMap::new();
        for layer in layers {
            let area = &stage.areas[layer.area];
            let base = out.textures.len();
            out.textures.extend(area.textures.iter().cloned());
            out.texture_names.extend(area.texture_names.iter().cloned());
            for triangle in &area.triangles {
                // Type 3 layers include runtime effects. Their arrow textures
                // are authoring placeholders, not visible scenery.
                if layer.kind == 3
                    && matches!(
                        area.texture_names[triangle.texture].as_str(),
                        "yajirusi" | "yazirusi" | "yazirushi" | "uemizu"
                    )
                {
                    continue;
                }
                // Neighboring meshes repeat faces along their common edge.
                // Preserve intentional passes in the same model.
                if variant == Self::ARENA && stage.regions.len() > 1 {
                    let mut key = triangle.vertices.map(|v| v.position.map(f32::to_bits));
                    let first = (0..3).min_by_key(|&i| key[i]).unwrap();
                    key.rotate_left(first);
                    if *shared.entry(key).or_insert(layer.area) != layer.area {
                        continue;
                    }
                }
                let mut pending = vec![triangle.clone()];
                while let Some(mut triangle) = pending.pop() {
                    let center: [f32; 3] = std::array::from_fn(|i| {
                        triangle.vertices.iter().map(|v| v.position[i]).sum::<f32>() / 3.0
                    });
                    let position = center.map(|v| (v / 1000.0).floor() * 1000.0 + 500.0);
                    if position
                        .iter()
                        .any(|v| *v < f32::from(i16::MIN) || *v > f32::from(i16::MAX))
                    {
                        return Err("Stage geometry exceeds native coordinates".into());
                    }
                    if triangle
                        .vertices
                        .iter()
                        .any(|v| (0..3).any(|i| (v.position[i] - position[i]).abs() > 3200.0))
                    {
                        let length = |i: usize| {
                            (0..3)
                                .map(|axis| {
                                    (triangle.vertices[i].position[axis]
                                        - triangle.vertices[(i + 1) % 3].position[axis])
                                        .powi(2)
                                })
                                .sum::<f32>()
                        };
                        let edge = (0..3)
                            .max_by(|&a, &b| length(a).total_cmp(&length(b)))
                            .unwrap();
                        let [a, b, c] = [
                            triangle.vertices[edge],
                            triangle.vertices[(edge + 1) % 3],
                            triangle.vertices[(edge + 2) % 3],
                        ];
                        let midpoint = Vertex {
                            position: std::array::from_fn(|i| {
                                (a.position[i] + b.position[i]) * 0.5
                            }),
                            uv: std::array::from_fn(|i| (a.uv[i] + b.uv[i]) * 0.5),
                            color: std::array::from_fn(|i| {
                                ((u16::from(a.color[i]) + u16::from(b.color[i])) / 2) as u8
                            }),
                        };
                        pending.push(Triangle {
                            vertices: [a, midpoint, c],
                            texture: triangle.texture,
                            translucent: triangle.translucent,
                        });
                        pending.push(Triangle {
                            vertices: [midpoint, b, c],
                            texture: triangle.texture,
                            translucent: triangle.translucent,
                        });
                        continue;
                    }
                    for v in &triangle.vertices {
                        for (axis, value) in [v.position[0], v.position[2]].into_iter().enumerate()
                        {
                            out.bounds[axis] = out.bounds[axis].min(value);
                            out.bounds[axis + 2] = out.bounds[axis + 2].max(value);
                        }
                    }
                    count += 1;
                    if stage.id == Self::STUDIO && count > 500_000 {
                        return Err(
                            "Art OBJ exceeds 500,000 triangles after splitting long edges".into(),
                        );
                    }
                    triangle.texture += base;
                    chunks
                        .entry(position.map(|v| v as i16))
                        .or_default()
                        .push(triangle);
                }
            }
        }
        // Keep each native mesh below its u16 vertex-index limit.
        for (position, triangles) in chunks {
            for triangles in triangles.chunks(20_000) {
                out.chunks.push(Chunk {
                    position,
                    triangles: triangles.to_vec(),
                });
            }
        }
        Ok(out)
    }

    pub fn map(&self) -> Vec<Part> {
        self.chunks
            .iter()
            .map(|chunk| {
                let mut geometry = Geometry {
                    vertices: Vec::new(),
                    joints: Vec::new(),
                    normals: Vec::new(),
                    faces: Vec::new(),
                };
                for triangle in &chunk.triangles {
                    let base = geometry.vertices.len();
                    geometry.vertices.extend(triangle.vertices.map(|v| {
                        std::array::from_fn(|i| {
                            ((v.position[i] - f32::from(chunk.position[i])) * 10.0).round() as i16
                        })
                    }));
                    geometry.faces.push(Face {
                        // The host mesh carries baked vertex colors and no normals.
                        // The separate scene pack supplies its full textures.
                        mode: 0x30,
                        flags: 1,
                        corners: triangle
                            .vertices
                            .iter()
                            .enumerate()
                            .map(|(i, v)| Corner {
                                vertex: (base + i) as u16,
                                normal: None,
                                color: v.color,
                                uv: [0; 2],
                            })
                            .collect(),
                        texture: None,
                        double_sided: false,
                        translucent: false,
                    });
                }
                Part {
                    parent: -1,
                    child: -1,
                    position: chunk.position,
                    geometry: vec![geometry],
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::darkness::stages::{Area, Region};

    #[test]
    fn arena_keeps_neighboring_geometry_and_remaps_textures_across_a_shared_edge() {
        let triangle = |x: f32| Triangle {
            vertices: [[x, 0., 0.], [x + 50., 0., 0.], [x, 0., 50.]].map(|position| Vertex {
                position,
                uv: [0.; 2],
                color: [128; 3],
            }),
            texture: 0,
            translucent: false,
        };
        let area = |name: &str, triangles| Area {
            offset: 0,
            triangles,
            textures: vec![Image {
                size: [1, 1],
                rgba: vec![255; 4],
            }],
            texture_names: vec![name.into()],
        };
        let mut shared = triangle(0.);
        shared.vertices.rotate_left(2);
        let stage = Stage {
            id: 4,
            areas: vec![
                area("west", vec![triangle(-2500.), triangle(0.)]),
                area("east", vec![shared, triangle(2500.)]),
                area("alternate", vec![triangle(5000.)]),
            ],
            regions: [0, 1, 1]
                .into_iter()
                .enumerate()
                .map(|(area, variant)| Region {
                    variant,
                    layers: vec![Layer { area, kind: 0 }],
                })
                .collect(),
        };
        let scene = Scene::arena(&stage).unwrap();
        assert_eq!(scene.bounds, [-2500., 0., 2550., 50.]);
        assert_eq!(scene.texture_names, ["west", "east"]);
        let textures: Vec<_> = scene
            .chunks
            .iter()
            .flat_map(|c| &c.triangles)
            .map(|t| t.texture)
            .collect();
        assert_eq!(textures, [0, 0, 1]);
        assert_eq!(Scene::new(&stage, 2).unwrap().texture_names, ["alternate"]);
    }
}
