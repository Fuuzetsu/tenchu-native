use super::*;
use glam::Mat4;
use wgpu::util::DeviceExt;

impl Renderer {
    pub fn weapon_transform(&self, transform: Mat4) -> Mat4 {
        self.pose
            .as_ref()
            .map_or(transform, |p| p.weapon(transform))
    }
}

type SkinKey = (usize, usize);

#[derive(Default)]
pub(super) struct Overlay {
    pub tiles: BTreeMap<usize, BTreeMap<usize, usize>>,
    pub meshes: HashMap<SkinKey, Cached>,
    draws: [Vec<(u32, wgpu::Buffer, wgpu::Buffer)>; 2],
    pipeline: Option<(u32, wgpu::RenderPipeline)>,
}

// A camera, pose or pigment change only updates the ordinary model uniform.
// Bind-space deformation, a new key frame or a model swap can change the mesh.
#[derive(Default)]
pub(super) struct Cached {
    base: Vec<u8>,
    streams: [Vec<u8>; 3],
    indices: Vec<u16>,
    primitive: u32,
    refined: bool,
    views: u8,
    binding: Option<(wgpu::Buffer, Vec<u16>)>,
    positions: Option<wgpu::Buffer>,
}

#[repr(C)]
#[derive(bytemuck::Pod, bytemuck::Zeroable, Clone, Copy)]
struct BindVertex {
    joints: [i16; 4],
    weights: [f32; 2],
    alternate: [f32; 3],
    uv: [f32; 2],
}

impl stains::Atlas {
    pub(super) fn begin(
        &mut self,
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        uniforms: &wgpu::BindGroupLayout,
        textures: &wgpu::BindGroupLayout,
        samples: u32,
    ) {
        let overlay = &mut self.overlay;
        overlay.draws.iter_mut().for_each(Vec::clear);
        overlay
            .meshes
            .retain(|_, mesh| std::mem::take(&mut mesh.views) != 0);
        if overlay
            .pipeline
            .as_ref()
            .is_some_and(|(n, _)| *n == samples)
        {
            return;
        }
        let label = Some("RFD skinned blood");
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label,
            bind_group_layouts: &[uniforms, textures],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_stained"),
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: size_of::<BindVertex>() as u64,
                    attributes: &wgpu::vertex_attr_array![1=>Sint16x4,2=>Float32x2,3=>Float32x3,4=>Float32x2],
                    step_mode: wgpu::VertexStepMode::Vertex,
                }, wgpu::VertexBufferLayout {
                    array_stride: size_of::<[f32; 3]>() as u64,
                    attributes: &wgpu::vertex_attr_array![0=>Float32x3],
                    step_mode: wgpu::VertexStepMode::Vertex,
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_stained"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: COLOR,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            depth_stencil: Some(surfaces::depth_state(CollisionView::Hidden)),
            multisample: wgpu::MultisampleState { count: samples, ..Default::default() },
            primitive: Default::default(),
            multiview: None,
            cache: None,
        });
        overlay.pipeline = Some((samples, pipeline));
    }

    pub(super) fn attach(
        &mut self,
        device: &wgpu::Device,
        draw: &Draw,
        key: SkinKey,
        model: Option<&models::Mesh>,
        streams: [&[u8]; 3],
        uniform: u32,
    ) {
        let Some(tiles) = self.overlay.tiles.get(&key.0) else {
            return;
        };
        let end = key
            .1
            .saturating_add(draw.indices.len().saturating_sub(2) * 2);
        if tiles.range(key.1..end).next().is_none()
            || draw.strides[..2] != [32, 20]
            || !matches!(draw.device.shader, 0x1000 | 0x1001 | 0x1003..=0x1005)
        {
            return;
        }
        // Repeated passes of the same material must only darken the skin once.
        let half = usize::from(draw.device.viewport[0] != 0);
        let entry = self.overlay.meshes.entry(key).or_default();
        if entry.views & (1 << half) != 0 {
            return;
        }
        entry.views |= 1 << half;
        if entry.primitive != draw.primitive
            || entry.refined != model.is_some()
            || entry.indices != draw.indices
            || entry.base != draw.streams[0]
            || entry.streams[1] != streams[1]
            || entry.streams[2] != streams[2]
        {
            entry.primitive = draw.primitive;
            entry.refined = model.is_some();
            entry.indices.clone_from(&draw.indices);
            entry.base.clone_from(&draw.streams[0]);
            for i in [1, 2] {
                entry.streams[i].clear();
                entry.streams[i].extend_from_slice(streams[i]);
            }
            let (vertices, corners) = overlay_vertices(draw, model, streams, tiles, self.grid);
            entry.binding = (!vertices.is_empty()).then(|| {
                let binding = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("RFD stained skin"),
                    contents: bytemuck::cast_slice(&vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });
                (binding, corners)
            });
            entry.positions = None;
        }
        let Some((binding, corners)) = &entry.binding else {
            return;
        };
        // Hair and cloth can move in bind space every tick. Reuse the
        // corner mapping, atlas coordinates and weights on those frames.
        if entry.streams[0] != streams[0] {
            entry.streams[0].clear();
            entry.streams[0].extend_from_slice(streams[0]);
            entry.positions = None;
        }
        let positions = entry.positions.get_or_insert_with(|| {
            let points: Vec<[f32; 3]> = corners
                .iter()
                .map(|&index| {
                    let offset = usize::from(index) * 32;
                    bytemuck::pod_read_unaligned(&streams[0][offset..offset + 12])
                })
                .collect();
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("RFD stained skin positions"),
                contents: bytemuck::cast_slice(&points),
                usage: wgpu::BufferUsages::VERTEX,
            })
        });
        self.overlay.draws[half].push((uniform, binding.clone(), positions.clone()));
    }

    pub(super) fn draw(&self, half: usize, pass: &mut wgpu::RenderPass<'_>, buffers: &Buffers) {
        let Some((_, pipeline)) = &self.overlay.pipeline else {
            return;
        };
        pass.set_pipeline(pipeline);
        pass.set_bind_group(1, &self.binding, &[]);
        for (uniform, buffer, positions) in &self.overlay.draws[half] {
            pass.set_bind_group(0, &buffers.bindings, &[*uniform]);
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.set_vertex_buffer(1, positions.slice(..));
            pass.draw(
                0..(buffer.size() / size_of::<BindVertex>() as u64) as u32,
                0..1,
            );
        }
    }
}

fn overlay_vertices(
    draw: &Draw,
    model: Option<&models::Mesh>,
    [points, weights, second]: [&[u8]; 3],
    tiles: &BTreeMap<usize, usize>,
    grid: stains::Grid,
) -> (Vec<BindVertex>, Vec<u16>) {
    let mut vertices = Vec::new();
    let mut corners = Vec::new();
    let mut append = |tile, coordinates, indices: [u16; 3]| {
        let uv = grid.uv(tile, coordinates);
        if indices
            .iter()
            .any(|&i| usize::from(i) >= points.len() / 32 || usize::from(i) >= weights.len() / 20)
        {
            return;
        }
        for (index, uv) in indices.into_iter().zip(uv) {
            let i = usize::from(index);
            corners.push(index);
            let alternate = second
                .get(32 * i..32 * i + 12)
                .map_or([0.; 3], bytemuck::pod_read_unaligned);
            let joints = bytemuck::pod_read_unaligned(&weights[20 * i..20 * i + 8]);
            let weights = bytemuck::pod_read_unaligned(&weights[20 * i + 8..20 * i + 16]);
            vertices.push(BindVertex {
                alternate,
                joints,
                weights,
                uv,
            });
        }
    };
    if let Some(mesh) = model {
        // Refinement keeps the children of an original face consecutive.
        let mut indices = mesh.indices.as_slice();
        for group in mesh.origins.chunk_by(|a, b| a.0 == b.0) {
            let (triangles, rest) = indices.split_at(group.len() * 3);
            indices = rest;
            if let Some(&tile) = tiles.get(&group[0].0) {
                for ((_, coordinates), tri) in group.iter().zip(triangles.chunks_exact(3)) {
                    append(tile, *coordinates, [tri[0], tri[1], tri[2]]);
                }
            }
        }
    } else if let Some(skin) = draw.skin() {
        for face in skin.faces() {
            let Some(&tile) = tiles.get(&face) else {
                continue;
            };
            if let Some(indices) = skin.triangle_indices(face) {
                append(tile, [[0., 0.], [1., 0.], [0., 1.]], indices);
            }
        }
    }
    (vertices, corners)
}
