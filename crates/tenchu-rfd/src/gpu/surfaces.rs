//! Draw the live stage contacts in the game's depth buffer. This runs
//! after the game's frame copies so inspection cannot affect motion trails.
use super::{COLOR, CollisionView, DEPTH, Game, ReadAt, Renderer, View, operations};
use glam::{Mat4, Vec3};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Vertex {
    clip: [f32; 4],
    color: [u8; 4],
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Particle {
    pub clip: [f32; 4],
    pub color: [f32; 4],
    pub uv: [f32; 2],
    pub material: u32,
}

impl Particle {
    pub const SOFT: u32 = 0;
    pub const BLOOD: u32 = 1;
    pub const BLOOD_HD: u32 = 2;
    pub const STAIN: u32 = 3;
    pub const SOLID: u32 = 4;
    /// Color stores coverage, surface brightness, wetness and opacity.
    pub const WEAPON: u32 = 5;
    pub const ROUND: u32 = 6;
}

pub(super) struct Drawing<T = Vertex> {
    pipeline: wgpu::RenderPipeline,
    mode: CollisionView,
    samples: u32,
    mesh: Vec<T>,
    middle: usize,
    buffer: Option<wgpu::Buffer>,
}

impl<S: ReadAt> Game<S> {
    pub fn surface_revision(&self) -> u32 {
        self.host.collision.revision
    }

    pub fn contact_surfaces(
        &self,
        centers: &[Vec3],
        walls: bool,
        mut visit: impl FnMut([Vec3; 3], bool),
    ) {
        let data = self.host.files.stage(self.state().stage as u32).ok();
        let snow = |id| data.is_some_and(|d| d.material(id) == 11);
        self.host
            .terrain
            .surfaces(centers, |[a, b, c], _, mat| visit([a, c, b], snow(mat)));
        self.host.collision.surfaces(|face, _, flags| {
            if flags & 0x20000 != 0 || walls && flags & 0x40000 != 0 {
                visit(face, snow(((flags >> 8) & 7) as u8));
            }
        });
    }
}

impl<T: bytemuck::Pod> Drawing<T> {
    fn new(
        device: &wgpu::Device,
        mode: CollisionView,
        samples: u32,
        effects: Option<(&wgpu::BindGroupLayout, &str)>,
    ) -> Self {
        let particle = effects.is_some();
        let particles = wgpu::vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x2,3=>Uint32];
        let vertices = wgpu::vertex_attr_array![0=>Float32x4,1=>Unorm8x4];
        let layout = effects.map(|(textures, _)| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("RFD effects"),
                bind_group_layouts: &[textures],
                push_constant_ranges: &[],
            })
        });
        let shader = device.create_shader_module(if let Some((_, mask)) = effects {
            let source = concat!(include_str!("magnify.wgsl"), include_str!("particles.wgsl"));
            wgpu::ShaderModuleDescriptor {
                label: Some("RFD effects"),
                source: wgpu::ShaderSource::Wgsl(format!("{source}\n{mask}").into()),
            }
        } else {
            wgpu::include_wgsl!("surfaces.wgsl")
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("RFD stage contacts"),
            layout: layout.as_ref(),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some(if particle { "particle" } else { "surface" }),
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: size_of::<T>() as u64,
                    attributes: if particle { &particles } else { &vertices },
                    step_mode: wgpu::VertexStepMode::Vertex,
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(if particle { "opacity" } else { "outline" }),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: COLOR,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: mode == CollisionView::Only,
                depth_compare: if mode == CollisionView::Xray {
                    wgpu::CompareFunction::Always
                } else {
                    wgpu::CompareFunction::LessEqual
                },
                stencil: Default::default(),
                bias: wgpu::DepthBiasState {
                    constant: -2,
                    slope_scale: -1.,
                    clamp: 0.,
                },
            }),
            multisample: wgpu::MultisampleState {
                count: samples,
                ..Default::default()
            },
            primitive: Default::default(),
            multiview: None,
            cache: None,
        });
        Self {
            pipeline,
            mode,
            samples,
            mesh: Vec::new(),
            middle: 0,
            buffer: None,
        }
    }
}

impl Drawing {
    fn append(&mut self, game: &Game<impl ReadAt>, matrix: Mat4, player: usize) {
        let alpha = match self.mode {
            CollisionView::Xray => 8,
            CollisionView::Only => 255,
            _ => 56,
        };
        let transform = matrix * Mat4::from_scale(Vec3::new(1., -1., 1.));
        let mut triangle = |points: [Vec3; 3], [r, g, b]: [u8; 3]| {
            let clip = points.map(|p| transform * p.extend(1.));
            if clip.iter().all(|p| p.z < 0.)
                || clip.iter().all(|p| p.z > p.w)
                || clip.iter().all(|p| p.x < -p.w)
                || clip.iter().all(|p| p.x > p.w)
                || clip.iter().all(|p| p.y < -p.w)
                || clip.iter().all(|p| p.y > p.w)
            {
                return;
            }
            self.mesh.extend(clip.map(|p| Vertex {
                clip: p.to_array(),
                color: [r, g, b, alpha],
            }));
        };
        let mut center = transform.inverse().project_point3(Vec3::ZERO);
        center.y = game.state().players[player].position[1];
        game.host.terrain.surfaces(&[center], |face, steep, _| {
            triangle(
                face,
                if steep {
                    [255, 123, 56]
                } else {
                    [39, 227, 191]
                },
            )
        });
        game.host.collision.surfaces(|face, normal, _| {
            let color = if normal.y < -0.6 {
                [112, 172, 255]
            } else if normal.y > 0.6 {
                [210, 123, 255]
            } else {
                [255, 181, 52]
            };
            triangle(face, color);
        });
    }
}

impl Renderer {
    pub(super) fn draw_surfaces(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        game: &Game<impl ReadAt>,
        view: View,
    ) {
        let views = [
            Some(view),
            if game.state().flags & (1 << 26) != 0 {
                game.frame().world_view(320)
            } else {
                None
            },
        ];
        if let Some(particles) = &mut self.particles
            && self.options.collision != CollisionView::Only
        {
            let atlas = game
                .textures()
                .find_map(|(id, t)| {
                    t.name
                        .as_deref()
                        .is_some_and(|n| n.eq_ignore_ascii_case("256_candle07.dds"))
                        .then_some(id)
                })
                .unwrap_or(super::WHITE);
            let atlas = self
                .images
                .get_mut(&atlas)
                .unwrap()
                .bind(device, &self.textures, 7)
                .clone();
            particles.draw(
                device,
                queue,
                encoder,
                &self.images[&0],
                views,
                Some(&atlas),
            );
        }
        if self.options.collision == CollisionView::Hidden || !game.state().playing() {
            self.surfaces = None;
            return;
        }
        let mode = self.options.collision;
        let samples = self.options.samples;
        if self
            .surfaces
            .as_ref()
            .is_none_or(|d| d.mode != mode || d.samples != samples)
        {
            self.surfaces = Some(Drawing::new(device, mode, samples, None));
        }
        let drawing = self.surfaces.as_mut().unwrap();
        drawing.mesh.clear();
        drawing.append(
            game,
            self.options.camera.unwrap_or_else(|| view.matrix()),
            0,
        );
        drawing.middle = drawing.mesh.len();
        if let Some(right) = views[1] {
            let camera = self.pose.as_ref().and_then(|p| p.camera(1));
            drawing.append(game, camera.unwrap_or_else(|| right.matrix()), 1);
        }
        drawing.draw(device, queue, encoder, &self.images[&0], views, None);
    }

    pub fn set_particles(
        &mut self,
        device: &wgpu::Device,
        mask: &str,
        [mut left, right]: [Vec<Particle>; 2],
        submerged: Vec<usize>,
    ) {
        if self.submerged != submerged {
            self.submerged = submerged;
            self.drawn = None;
        }
        if left.is_empty() && right.is_empty() {
            if self.particles.take().is_some() {
                self.drawn = None;
            }
            return;
        }
        let drawing = self.particles.get_or_insert_with(|| {
            Drawing::new(
                device,
                CollisionView::Hidden,
                self.options.samples,
                Some((&self.textures, mask)),
            )
        });
        let middle = left.len();
        left.extend(right);
        if middle != drawing.middle || drawing.mesh != left {
            drawing.mesh = left;
            drawing.middle = middle;
            self.drawn = None;
        }
    }
}

impl<T: bytemuck::Pod> Drawing<T> {
    fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &super::Image,
        views: [Option<View>; 2],
        atlas: Option<&wgpu::BindGroup>,
    ) {
        let bytes = bytemuck::cast_slice(&self.mesh);
        let len = bytes.len() as u64;
        if self.buffer.as_ref().is_none_or(|b| b.size() < len) {
            self.buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("RFD stage triangles"),
                size: len.max(4).next_power_of_two(),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        let buffer = self.buffer.as_ref().unwrap();
        if !bytes.is_empty() {
            queue.write_buffer(buffer, 0, bytes);
        }
        let clear = self.mode == CollisionView::Only;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("RFD stage contacts"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target.multisampled.as_ref().unwrap_or(&target.view),
                resolve_target: target.multisampled.as_ref().map(|_| &target.view),
                ops: operations(
                    clear,
                    wgpu::Color {
                        r: 0.025,
                        g: 0.04,
                        b: 0.08,
                        a: 1.,
                    },
                ),
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth.as_ref().unwrap().attachment,
                depth_ops: Some(operations(clear, 1.)),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        if let Some(atlas) = atlas {
            pass.set_bind_group(0, atlas, &[]);
        }
        let size = [target.texture.width(), target.texture.height()];
        pass.set_vertex_buffer(0, buffer.slice(..));
        let middle = self.middle as u32;
        for (view, range) in views
            .into_iter()
            .zip([0..middle, middle..self.mesh.len() as u32])
        {
            let Some(View { viewport, .. }) = view else {
                continue;
            };
            if range.is_empty() {
                continue;
            }
            let [x, y, w, h] = viewport.map(|v| v as f32);
            let sx = size[0] as f32 / 640.;
            let sy = size[1] as f32 / 480.;
            pass.set_viewport(x * sx, y * sy, w * sx, h * sy, 0., 1.);
            pass.draw(range, 0..1);
        }
    }
}
