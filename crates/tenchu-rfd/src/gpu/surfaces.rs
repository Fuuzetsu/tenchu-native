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
    /// Marks projected onto collision must also have a visible receiver.
    pub const CONTACT: u32 = 1 << 30;
    pub const SOLID: u32 = 4;
    /// Color stores coverage, surface brightness, wetness and opacity.
    pub const WEAPON: u32 = 5;
    pub const ROUND: u32 = 6;
    /// A ground track in native stage coordinates. UV stores the lens Z scale and offset.
    pub const TRACK: u32 = 7;
}

/// A page of immutable ground marks in world coordinates. Both local views
/// draw the same buffer, with their own camera and viewport.
#[derive(Clone, PartialEq)]
pub struct DecalPage(Vec<Triangles>);

impl DecalPage {
    pub fn new(device: &wgpu::Device, vertices: &[Particle]) -> Self {
        Self(
            vertices
                .chunks(TRIANGLE_LIMIT)
                .map(|v| Triangles::new(device, v))
                .collect(),
        )
    }
}

// The projector emits small triangle fans. Share their centers and edges
// without welding seams, changing draw order or hashing a whole history.
pub(super) const TRIANGLE_LIMIT: usize = u16::MAX as usize;

fn indexed<T: bytemuck::Pod>(input: &[T]) -> (Vec<T>, Vec<u16>) {
    assert!(input.len() <= TRIANGLE_LIMIT);
    let mut vertices = Vec::with_capacity(input.len() / 2);
    let mut indices = Vec::with_capacity(input.len());
    for v in input {
        let start = vertices.len().saturating_sub(8);
        let index = vertices[start..]
            .iter()
            .rposition(|other| bytemuck::bytes_of(other) == bytemuck::bytes_of(v))
            .map_or_else(
                || {
                    vertices.push(*v);
                    vertices.len() - 1
                },
                |i| start + i,
            );
        indices.push(index as u16);
    }
    (vertices, indices)
}

#[derive(Clone, PartialEq)]
pub(super) struct Triangles {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
}

impl Triangles {
    pub(super) fn new<T: bytemuck::Pod>(device: &wgpu::Device, input: &[T]) -> Self {
        use wgpu::util::DeviceExt;
        let (vertices, indices) = indexed(input);
        let upload = |contents, usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("RFD blood triangles"),
                contents,
                usage,
            })
        };
        Self {
            vertices: upload(bytemuck::cast_slice(&vertices), wgpu::BufferUsages::VERTEX),
            indices: upload(bytemuck::cast_slice(&indices), wgpu::BufferUsages::INDEX),
            count: indices.len() as u32,
        }
    }

    pub(super) fn bytes(&self) -> u64 {
        self.vertices.size() + self.indices.size()
    }

    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..self.count, 0, 0..1);
    }
}

#[derive(Default, PartialEq)]
pub struct Decals {
    pub views: [Option<Mat4>; 2],
    pub pages: Vec<DecalPage>,
    /// First dynamic particle after the body marks, relative to each view.
    pub bodies: [Option<usize>; 2],
}

const MATRIX_BYTES: u64 = size_of::<[f32; 16]>() as u64;

pub(super) struct Drawing<T = Vertex> {
    pipeline: wgpu::RenderPipeline,
    mode: CollisionView,
    samples: u32,
    mesh: Vec<T>,
    middle: usize,
    buffers: Vec<wgpu::Buffer>,
    transforms: Option<wgpu::Buffer>,
    manual_depth: bool,
    receiver: Option<(wgpu::TextureView, wgpu::BindGroup)>,
    decals: Decals,
    views: [Option<Mat4>; 2],
}

impl<S: ReadAt> Game<S> {
    pub fn surface_revision(&self) -> u32 {
        self.host.collision.revision
    }

    pub fn contact_surfaces(
        &self,
        centers: &[Vec3],
        walls: bool,
        mut terrain: impl FnMut([Vec3; 3], bool),
        mut mesh: impl FnMut([Vec3; 3], bool),
    ) {
        let data = self.host.files.stage(self.state().stage as u32).ok();
        let snow = |id| data.is_some_and(|d| d.material(id) == 11);
        self.host
            .terrain
            .surfaces(centers, |[a, b, c], _, mat| terrain([a, c, b], snow(mat)));
        self.host.collision.surfaces(|face, _, flags| {
            if flags & 0x20000 != 0 || walls && flags & 0x40000 != 0 {
                mesh(face, snow(((flags >> 8) & 7) as u8));
            }
        });
    }
}

// The GL backend has no depth textureLoad. A comparison sampler also
// excludes the clear value when the distance threshold reaches the far plane.
const RECEIVER: &str = r"
@group(1) @binding(0) var receiver_depth: texture_depth_2d;
@group(1) @binding(1) var receiver_test: sampler_comparison;
fn has_receiver(pixel: vec2f, limit: f32) -> bool {
    let uv = pixel / vec2f(textureDimensions(receiver_depth));
    return textureSampleCompareLevel(receiver_depth, receiver_test, uv, limit) > 0.0;
}
";
const MULTISAMPLED_RECEIVER: &str = r"
@group(1) @binding(0) var receiver_depth: texture_depth_multisampled_2d;
fn has_receiver(pixel: vec2f, limit: f32) -> bool {
    for (var sample = 0; sample < SAMPLE_COUNT; sample++) {
        if textureLoad(receiver_depth, vec2i(pixel), sample) < limit { return true; }
    }
    return false;
}
";

impl<T: bytemuck::Pod> Drawing<T> {
    fn new(
        device: &wgpu::Device,
        mode: CollisionView,
        samples: u32,
        effects: Option<(&wgpu::BindGroupLayout, &str)>,
        manual_depth: bool,
    ) -> Self {
        let particle = effects.is_some();
        let particles = wgpu::vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x2,3=>Uint32];
        let vertices = wgpu::vertex_attr_array![0=>Float32x4,1=>Unorm8x4];
        let layout = effects.map(|(textures, _)| {
            let entries = [
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: samples > 1,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ];
            let depth = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("RFD decal receiver depth"),
                entries: &entries[..if samples > 1 { 1 } else { 2 }],
            });
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("RFD effects"),
                bind_group_layouts: &[textures, &depth],
                push_constant_ranges: &[],
            })
        });
        let shader = device.create_shader_module(if let Some((_, mask)) = effects {
            let source = concat!(include_str!("magnify.wgsl"), include_str!("particles.wgsl"));
            wgpu::ShaderModuleDescriptor {
                label: Some("RFD effects"),
                source: wgpu::ShaderSource::Wgsl(
                    format!("const MANUAL_DEPTH = {manual_depth};\n{source}\n{mask}")
                        .replace(
                            "RECEIVER_TEST",
                            if samples > 1 {
                                MULTISAMPLED_RECEIVER
                            } else {
                                RECEIVER
                            },
                        )
                        .replace("SAMPLE_COUNT", &samples.to_string())
                        .into(),
                ),
            }
        } else {
            wgpu::include_wgsl!("surfaces.wgsl")
        });
        let columns = wgpu::vertex_attr_array![4=>Float32x4,5=>Float32x4,6=>Float32x4,7=>Float32x4];
        let mut layouts = vec![wgpu::VertexBufferLayout {
            array_stride: size_of::<T>() as u64,
            attributes: if particle { &particles } else { &vertices },
            step_mode: wgpu::VertexStepMode::Vertex,
        }];
        let transforms = particle.then(|| {
            layouts.push(wgpu::VertexBufferLayout {
                array_stride: MATRIX_BYTES,
                attributes: &columns,
                step_mode: wgpu::VertexStepMode::Instance,
            });
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("RFD mark projections"),
                size: 4 * MATRIX_BYTES,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("RFD stage contacts"),
            layout: layout.as_ref(),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some(if particle { "particle" } else { "surface" }),
                compilation_options: Default::default(),
                buffers: &layouts,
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
            depth_stencil: (!manual_depth).then(|| depth_state(mode)),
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
            buffers: Vec::new(),
            transforms,
            manual_depth,
            receiver: None,
            decals: Decals::default(),
            views: [None; 2],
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
    // Particles are a separate pass, so their texture may never appear
    // in a game draw command. Include it when preparing this frame.
    pub(super) fn particle_atlas(&self, game: &Game<impl ReadAt>) -> Option<u32> {
        if self.particles.is_none() || self.options.collision == CollisionView::Only {
            return None;
        }
        let atlas = game.textures().find_map(|(id, t)| {
            t.name
                .as_deref()
                .is_some_and(|n| n.eq_ignore_ascii_case("256_candle07.dds"))
                .then_some(id)
        });
        Some(atlas.unwrap_or(super::WHITE))
    }

    pub(super) fn draw_surfaces(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        game: &Game<impl ReadAt>,
        view: View,
        particle_atlas: Option<u32>,
    ) {
        let mut views = [
            Some(view),
            if game.state().flags & (1 << 26) != 0 {
                game.frame().world_view(320)
            } else {
                None
            },
        ];
        if let Some(selected) = self.options.single_view {
            for (index, view) in views.iter_mut().enumerate() {
                if index == usize::from(selected) {
                    if let Some(view) = view {
                        view.viewport = [0, 0, 640, 480];
                    }
                } else {
                    *view = None;
                }
            }
        }
        if let (Some(particles), Some(atlas)) = (&mut self.particles, particle_atlas) {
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
                Some(Effects {
                    atlas: &atlas,
                    stains: self.stains.as_ref().zip(self.buffers.as_ref()),
                }),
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
            self.surfaces = Some(Drawing::new(device, mode, samples, None, false));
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
            let camera = if self.options.single_view.is_some() {
                self.options.camera
            } else {
                self.options
                    .second_camera
                    .or_else(|| self.pose.as_ref().and_then(|p| p.camera(1)))
            };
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
        decals: Decals,
        views: [Option<Mat4>; 2],
    ) {
        if self.submerged != submerged {
            self.submerged = submerged;
            self.drawn = None;
        }
        if left.is_empty()
            && right.is_empty()
            && decals.pages.is_empty()
            && decals.bodies == [None; 2]
        {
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
                self.gl,
            )
        });
        let middle = left.len();
        left.extend(right);
        for vertex in &mut left {
            if vertex.material != Particle::TRACK {
                vertex.material |= 1 << 31;
            }
        }
        if middle != drawing.middle
            || drawing.mesh != left
            || drawing.decals != decals
            || drawing.views != views
        {
            drawing.decals = decals;
            drawing.views = views;
            drawing.mesh = left;
            drawing.middle = middle;
            self.drawn = None;
        }
    }
}

struct Effects<'a> {
    atlas: &'a wgpu::BindGroup,
    stains: Option<(&'a super::stains::Atlas, &'a super::Buffers)>,
}

impl<T: bytemuck::Pod> Drawing<T> {
    fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &super::Image,
        views: [Option<View>; 2],
        effects: Option<Effects<'_>>,
    ) {
        // Keep whole triangles together and bound the allocation even for
        // very large effects, including the combined mesh of two cameras.
        let limit = device.limits().max_buffer_size.min(4 << 20);
        let page = limit as usize / (size_of::<T>() * 3) * 3;
        let chunks = self.mesh.chunks(page);
        self.buffers.truncate(chunks.len());
        for (i, chunk) in chunks.enumerate() {
            let bytes = bytemuck::cast_slice(chunk);
            let len = bytes.len() as u64;
            if self.buffers.get(i).is_none_or(|b| b.size() < len) {
                self.buffers.truncate(i);
                self.buffers
                    .push(device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("RFD stage triangles"),
                        size: len.next_power_of_two().min(limit),
                        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    }));
            }
            queue.write_buffer(&self.buffers[i], 0, bytes);
        }
        if let Some(transforms) = &self.transforms {
            let [left, right] = self
                .decals
                .views
                .map(|m| m.unwrap_or(Mat4::IDENTITY).to_cols_array());
            let [first, second] = self
                .views
                .map(|m| m.unwrap_or(Mat4::IDENTITY).to_cols_array());
            queue.write_buffer(
                transforms,
                0,
                bytemuck::cast_slice(&[left, right, first, second]),
            );
        }
        let depth = target.depth.as_ref().unwrap();
        if effects.is_some()
            && self
                .receiver
                .as_ref()
                .is_none_or(|(view, _)| *view != depth.sampled)
        {
            let mut entries = vec![wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&depth.sampled),
            }];
            let sampler;
            if self.samples == 1 {
                sampler = device.create_sampler(&wgpu::SamplerDescriptor {
                    compare: Some(wgpu::CompareFunction::Greater),
                    ..Default::default()
                });
                entries.push(wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                });
            }
            let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("RFD decal receivers"),
                layout: &self.pipeline.get_bind_group_layout(1),
                entries: &entries,
            });
            self.receiver = Some((depth.sampled.clone(), binding));
        }
        let clear = self.mode == CollisionView::Only;
        let colors = [Some(wgpu::RenderPassColorAttachment {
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
        })];
        let descriptor = |attach: bool| wgpu::RenderPassDescriptor {
            label: Some("RFD stage contacts"),
            color_attachments: &colors,
            depth_stencil_attachment: attach.then(|| wgpu::RenderPassDepthStencilAttachment {
                view: &depth.attachment,
                depth_ops: (effects.is_none() || self.manual_depth).then(|| operations(clear, 1.)),
                stencil_ops: None,
            }),
            ..Default::default()
        };
        let mut pass = encoder.begin_render_pass(&descriptor(!self.manual_depth));
        pass.set_pipeline(&self.pipeline);
        if let Some(effects) = &effects {
            pass.set_bind_group(0, effects.atlas, &[]);
            pass.set_bind_group(1, &self.receiver.as_ref().unwrap().1, &[]);
        }
        let size = [target.texture.width(), target.texture.height()];
        let middle = self.middle;
        for (half, (view, range)) in views
            .into_iter()
            .zip([0..middle, middle..self.mesh.len()])
            .enumerate()
        {
            let Some(View { viewport, .. }) = view else {
                continue;
            };
            let [x, y, w, h] = super::scaled_viewport(viewport, size);
            pass.set_viewport(x, y, w, h, 0., 1.);
            if let Some(transforms) = &self.transforms {
                if self.decals.views[half].is_some() {
                    pass.set_vertex_buffer(1, transforms.slice(half as u64 * MATRIX_BYTES..));
                    for page in self.decals.pages.iter().flat_map(|p| &p.0) {
                        page.draw(&mut pass);
                    }
                }
                pass.set_vertex_buffer(1, transforms.slice((2 + half as u64) * MATRIX_BYTES..));
            }
            let dynamic = |pass: &mut wgpu::RenderPass<'_>, range: std::ops::Range<usize>| {
                for (i, buffer) in self.buffers.iter().enumerate() {
                    let start = range.start.saturating_sub(i * page);
                    let end = range.end.saturating_sub(i * page).min(page);
                    if start < end {
                        pass.set_vertex_buffer(0, buffer.slice(..));
                        pass.draw(start as u32..end as u32, 0..1);
                    }
                }
            };
            if let Some(at) = self.decals.bodies[half]
                && let Some(Effects {
                    atlas,
                    stains: Some((stains, buffers)),
                }) = &effects
            {
                let at = range.start + at;
                dynamic(&mut pass, range.start..at);
                // GLES cannot sample an attached depth texture. Keep skinned
                // marks on the mesh depth test between the two effects batches.
                if self.manual_depth {
                    drop(pass);
                    pass = encoder.begin_render_pass(&descriptor(true));
                    pass.set_viewport(x, y, w, h, 0., 1.);
                }
                stains.draw(half, &mut pass, buffers);
                if self.manual_depth {
                    drop(pass);
                    pass = encoder.begin_render_pass(&descriptor(false));
                    pass.set_viewport(x, y, w, h, 0., 1.);
                }
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, *atlas, &[]);
                pass.set_bind_group(1, &self.receiver.as_ref().unwrap().1, &[]);
                if let Some(transforms) = &self.transforms {
                    pass.set_vertex_buffer(1, transforms.slice((2 + half as u64) * MATRIX_BYTES..));
                }
                dynamic(&mut pass, at..range.end);
            } else {
                dynamic(&mut pass, range);
            }
        }
    }
}

pub(super) fn depth_state(mode: CollisionView) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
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
    }
}
