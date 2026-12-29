use super::gpu::{Gpu, Mode};
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4};
use std::ops::Range;
use tenchu_assets::kurenai::scenery::{ModelLighting, Scenery};
use tenchu_kurenai::skin;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Vertex {
    position: [f32; 4],
    uv: [f32; 2],
    color: [f32; 4],
    cutoff: f32,
}

pub(super) struct Batch {
    pub image: usize,
    pub mode: Mode,
    pub fringe: bool,
    pub indices: Range<u32>,
}

#[derive(Default)]
pub(super) struct Mesh {
    pub batches: Vec<Batch>,
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    buffers: Option<(wgpu::Buffer, wgpu::Buffer)>,
}

impl Mesh {
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
        self.batches.clear();
    }

    pub fn upload(&mut self, gpu: &Gpu) {
        if self.indices.is_empty() {
            return;
        }
        let vertices = bytemuck::cast_slice(&self.vertices);
        let indices = bytemuck::cast_slice(&self.indices);
        if self.buffers.as_ref().is_none_or(|(v, i)| {
            v.size() < vertices.len() as u64 || i.size() < indices.len() as u64
        }) {
            let buffer = |data: &[u8], usage| {
                gpu.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Kurenai mesh"),
                    size: data.len().next_power_of_two() as u64,
                    usage: usage | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            };
            self.buffers = Some((
                buffer(vertices, wgpu::BufferUsages::VERTEX),
                buffer(indices, wgpu::BufferUsages::INDEX),
            ));
        }
        let (v, i) = self.buffers.as_ref().unwrap();
        gpu.queue.write_buffer(v, 0, vertices);
        gpu.queue.write_buffer(i, 0, indices);
    }

    pub fn bind(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some((v, i)) = &self.buffers {
            pass.set_vertex_buffer(0, v.slice(..));
            pass.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
        }
    }

    pub fn scenery(gpu: &mut Gpu, scene: &mut Scenery) -> (Self, Vec<Range<usize>>) {
        let base = gpu.upload(&scene.textures);
        scene.textures = Vec::new();
        let mut mesh = Self::default();
        let mut ranges = Vec::new();
        for chunk in &mut scene.chunks {
            let start = mesh.batches.len();
            for batch in std::mem::take(&mut chunk.batches) {
                if batch.indices.is_empty() {
                    continue;
                }
                let mode = if !batch.translucent {
                    Mode::Opaque
                } else {
                    match chunk.alpha {
                        0x48 => Mode::Add,
                        0x49 => Mode::Brighten,
                        0x42 => Mode::Subtract,
                        _ => Mode::Alpha,
                    }
                };
                let indices = mesh.indices.len() as u32;
                let first = mesh.vertices.len() as u32;
                mesh.vertices.extend(batch.vertices.iter().map(|v| Vertex {
                    position: Vec3::from(v.position).extend(1.).into(),
                    uv: v.uv,
                    color: v.color,
                    cutoff: 0.5 / 255.,
                }));
                mesh.indices.extend(batch.indices.iter().map(|i| first + i));
                mesh.batches.push(Batch {
                    image: batch.texture.map_or(0, |page| base + page),
                    mode,
                    indices: indices..mesh.indices.len() as u32,
                    fringe: false,
                });
            }
            ranges.push(start..mesh.batches.len());
        }
        mesh.upload(gpu);
        mesh.vertices = Vec::new();
        mesh.indices = Vec::new();
        (mesh, ranges)
    }

    pub fn triangle(
        &mut self,
        base: usize,
        lighting: &ModelLighting,
        mat: skin::Material,
        tri: [skin::Vertex; 3],
    ) {
        let offset = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        let image = mat.texture.map_or(0, |i| base + i);
        let mode = if mat.cull {
            Mode::Weapon
        } else if mat.blend {
            Mode::Alpha
        } else {
            Mode::Opaque
        };
        let fringe = mat.alpha_test > 2;
        self.vertices.extend(tri.map(|v| {
            let mut rgb = Vec3::from(lighting.ambient);
            for (direction, color) in lighting.directions.iter().zip(&lighting.colors) {
                rgb += Vec3::from(*color) * v.normal.dot(Vec3::from(*direction)).max(0.);
            }
            Vertex {
                position: v.position.extend(v.w).into(),
                uv: v.uv,
                color: if mat.lit {
                    (Vec4::from(v.color) * rgb.extend(1.)).into()
                } else {
                    v.color
                },
                cutoff: (f32::from(mat.alpha_test) - 0.5) / 255.,
            }
        }));
        self.indices.extend([offset, offset + 1, offset + 2]);
        if let Some(last) = self.batches.last_mut()
            && (last.image, last.mode, last.fringe) == (image, mode, fringe)
        {
            last.indices.end += 3;
        } else {
            self.batches.push(Batch {
                image,
                mode,
                fringe,
                indices: start..start + 3,
            });
        }
    }

    pub fn rect(&mut self, [left, top, right, bottom]: [f32; 4], color: [f32; 4]) {
        let first = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        self.vertices.extend(
            [[left, top], [right, top], [left, bottom], [right, bottom]].map(|[x, y]| Vertex {
                position: [x, y, 0., 1.],
                uv: [0.; 2],
                color,
                cutoff: 0.,
            }),
        );
        self.indices.extend([0, 1, 2, 2, 1, 3].map(|i| first + i));
        self.batches.push(Batch {
            image: 0,
            mode: Mode::Overlay,
            fringe: false,
            indices: start..start + 6,
        });
    }
}
