//! Draw the live stage contacts in the game's depth buffer. This runs
//! after the game's frame copies so inspection cannot affect motion trails.
use super::{COLOR, CollisionView, DEPTH, Game, ReadAt, Renderer, View, operations};
use glam::{Mat4, Vec3};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    clip: [f32; 4],
    color: [u8; 4],
}

pub(super) struct Drawing {
    pipeline: wgpu::RenderPipeline,
    mode: CollisionView,
    samples: u32,
    mesh: Vec<Vertex>,
    buffer: Option<wgpu::Buffer>,
}

impl Drawing {
    fn new(device: &wgpu::Device, mode: CollisionView, samples: u32) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("surfaces.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("RFD stage contacts"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("surface"),
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    attributes: &wgpu::vertex_attr_array![0=>Float32x4,1=>Unorm8x4],
                    step_mode: wgpu::VertexStepMode::Vertex,
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("outline"),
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
            buffer: None,
        }
    }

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
        game.host.terrain.surfaces(center, |face, steep| {
            triangle(
                face,
                if steep {
                    [255, 123, 56]
                } else {
                    [39, 227, 191]
                },
            )
        });
        game.host.collision.surfaces(|face, normal| {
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
        let mode = self.options.collision;
        let samples = self.options.samples;
        if self
            .surfaces
            .as_ref()
            .is_none_or(|d| d.mode != mode || d.samples != samples)
        {
            self.surfaces = Some(Drawing::new(device, mode, samples));
        }
        let drawing = self.surfaces.as_mut().unwrap();
        drawing.mesh.clear();
        drawing.append(
            game,
            self.options.camera.unwrap_or_else(|| view.matrix()),
            0,
        );
        let middle = drawing.mesh.len() as u32;
        let mut views = [(view.viewport, 0..middle), ([0; 4], 0..0)];
        if game.state().flags & (1 << 26) != 0
            && let Some(right) = game.frame().world_view(320)
        {
            drawing.append(game, right.matrix(), 1);
            views[1] = (right.viewport, middle..drawing.mesh.len() as u32);
        }

        let bytes = bytemuck::cast_slice(&drawing.mesh);
        let len = bytes.len() as u64;
        if drawing.buffer.as_ref().is_none_or(|b| b.size() < len) {
            drawing.buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("RFD collision triangles"),
                size: len.max(4).next_power_of_two(),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        let buffer = drawing.buffer.as_ref().unwrap();
        if !bytes.is_empty() {
            queue.write_buffer(buffer, 0, bytes);
        }
        let target = &self.images[&0];
        let clear = mode == CollisionView::Only;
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
        pass.set_pipeline(&drawing.pipeline);
        pass.set_vertex_buffer(0, buffer.slice(..));
        for (viewport, range) in views {
            if range.is_empty() {
                continue;
            }
            let [x, y, w, h] = viewport.map(|v| v as f32);
            let sx = self.size[0] as f32 / 640.;
            let sy = self.size[1] as f32 / 480.;
            pass.set_viewport(x * sx, y * sy, w * sx, h * sy, 0., 1.);
            pass.draw(range, 0..1);
        }
    }
}
