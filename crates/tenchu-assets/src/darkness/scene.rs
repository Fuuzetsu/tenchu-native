use super::{
    stages::{Stage, Triangle, Vertex},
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
    pub fn new(stage: &Stage, region: usize) -> Result<Self> {
        let region = stage
            .regions
            .get(region)
            .ok_or("Missing Return from Darkness region")?;
        let mut out = Self {
            stage: stage.id,
            variant: region.variant,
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
        for layer in &region.layers {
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
                        return Err(
                            "Return from Darkness geometry exceeds native coordinates".into()
                        );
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
                        mode: 0,
                        flags: 0,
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
