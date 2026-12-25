//! Accumulate blood coverage in the barycentric coordinates of each original
//! skin triangle. Animation, mesh refinement and cameras never invalidate it.
use super::surfaces::{TRIANGLE_LIMIT, Triangles};
use super::{BTreeMap, Image, Renderer, attachments, operations};
use glam::Vec2;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

pub struct StainVertex {
    pub tile: usize,
    pub position: [f32; 2],
    pub uv: [f32; 2],
    pub opacity: f32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Stamp {
    clip: [f32; 2],
    uv: [f32; 2],
    opacity: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Grid {
    side: u32,
    tile: u32,
}

impl Grid {
    fn new(limit: u32, faces: usize) -> Self {
        let side = limit.min(4096);
        let mut tile = 64;
        while tile > 1 && (side / tile).pow(2) < faces as u32 {
            tile /= 2;
        }
        Self { side, tile }
    }

    fn origin(self, index: usize) -> Vec2 {
        let stride = self.side / self.tile;
        Vec2::new(
            (index as u32 % stride) as f32,
            (index as u32 / stride) as f32,
        ) * self.tile as f32
    }

    fn stamp(self, v: StainVertex) -> Stamp {
        let local = Vec2::from(v.position).clamp(Vec2::ZERO, Vec2::ONE);
        let pos = self.origin(v.tile) + local * self.tile as f32;
        Stamp {
            clip: (pos * Vec2::new(2., -2.) / self.side as f32 + Vec2::new(-1., 1.)).to_array(),
            uv: v.uv,
            opacity: v.opacity,
        }
    }

    pub(super) fn uv(self, index: usize, coordinates: [[f32; 2]; 3]) -> [[f32; 2]; 3] {
        // Keep the whole bilinear footprint inside this triangle, including
        // along its diagonal. Neighbouring tiles can belong to another actor.
        let first = self.origin(index) + Vec2::splat(0.5);
        let span = self.tile.saturating_sub(3) as f32;
        coordinates.map(|xy| ((first + Vec2::from(xy) * span) / self.side as f32).to_array())
    }
}

pub type StainTiles = BTreeMap<usize, BTreeMap<usize, usize>>;

pub struct StainPage(Vec<Triangles>);

impl StainPage {
    pub fn bytes(&self) -> u64 {
        self.0.iter().map(Triangles::bytes).sum()
    }
}

pub(super) struct Atlas {
    pub grid: Grid,
    pub overlay: attachments::Overlay,
    target: wgpu::TextureView,
    pub binding: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
}

impl Atlas {
    fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, grid: Grid) -> Self {
        let label = Some("RFD body stains");
        let target = device
            .create_texture(&wgpu::TextureDescriptor {
                label,
                size: wgpu::Extent3d {
                    width: grid.side,
                    height: grid.side,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let binding = Image::binding(device, layout, 7, &target, Some(&target));
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label,
            source: wgpu::ShaderSource::Wgsl(
                format!(
                    "{}\n{}",
                    include_str!("stains.wgsl"),
                    tenchu_assets::BLOOD_SHADER
                )
                .into(),
            ),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("stamp"),
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: size_of::<Stamp>() as u64,
                    attributes: &wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32],
                    step_mode: wgpu::VertexStepMode::Vertex,
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("coverage"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::RED,
                })],
            }),
            depth_stencil: None,
            multisample: Default::default(),
            primitive: Default::default(),
            multiview: None,
            cache: None,
        });
        Self {
            grid,
            overlay: Default::default(),
            target,
            binding,
            pipeline,
        }
    }
}

impl Renderer {
    /// Returns true if all retained marks need repainting.
    pub fn prepare_stains(
        &mut self,
        device: &wgpu::Device,
        faces: usize,
        tiles: &StainTiles,
    ) -> bool {
        if faces == 0 {
            if self.stains.take().is_some() {
                self.drawn = None;
            }
            return false;
        }
        let grid = Grid::new(device.limits().max_texture_dimension_2d, faces);
        let created = self.stains.is_none();
        let atlas = self
            .stains
            .get_or_insert_with(|| Atlas::new(device, &self.textures, grid));
        let changed = atlas.grid != grid;
        atlas.grid = grid;
        let overlay = &mut atlas.overlay;
        if changed || overlay.tiles != *tiles {
            overlay
                .meshes
                .retain(|(actor, _), _| !changed && overlay.tiles.get(actor) == tiles.get(actor));
            overlay.tiles.clone_from(tiles);
        }
        created || changed
    }

    pub fn stain_page(
        &self,
        device: &wgpu::Device,
        mut vertices: impl Iterator<Item = StainVertex>,
    ) -> StainPage {
        let mut buffers = Vec::new();
        let Some(atlas) = &self.stains else {
            return StainPage(buffers);
        };
        // Keep whole triangles together and bound individual uploads on rewind.
        let mut batch = Vec::new();
        loop {
            batch.clear();
            batch.extend(
                vertices
                    .by_ref()
                    .take(TRIANGLE_LIMIT)
                    .map(|v| atlas.grid.stamp(v)),
            );
            if batch.is_empty() {
                break;
            }
            buffers.push(Triangles::new(device, &batch));
        }
        StainPage(buffers)
    }

    pub fn paint_stains<'a>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        clear: bool,
        pages: impl Iterator<Item = &'a StainPage>,
    ) {
        let Some(atlas) = &self.stains else { return };
        self.drawn = None;
        let label = Some("RFD paint body stains");
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &atlas.target,
                resolve_target: None,
                ops: operations(clear, wgpu::Color::TRANSPARENT),
            })],
            ..Default::default()
        });
        pass.set_pipeline(&atlas.pipeline);
        for buffer in pages.flat_map(|page| &page.0) {
            buffer.draw(&mut pass);
        }
        drop(pass);
        queue.submit([encoder.finish()]);
    }
}
