use super::geometry::{Mesh, Vertex};
use std::ops::Range;
use tenchu_assets::{Result, pixels::Image};
use wgpu::{self as w, util::DeviceExt};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Opaque,
    Alpha,
    Add,
    Brighten,
    Subtract,
    Weapon,
    Fringe,
    Effect,
    EffectAdd,
    EffectSubtract,
    Line,
    LineAlpha,
    LineAdd,
    LineSubtract,
    Overlay,
    Flat,
    Glow,
    Darken,
    Mask,
    Masked,
}

impl Mode {
    fn blend(self) -> Option<w::BlendState> {
        use w::{BlendComponent as C, BlendFactor as F, BlendOperation as Op};
        let (src_factor, dst_factor, operation) = match self {
            Self::Opaque | Self::Flat | Self::Mask | Self::Line => return None,
            Self::Masked => (F::DstAlpha, F::OneMinusDstAlpha, Op::Add),
            Self::Add | Self::Glow | Self::EffectAdd | Self::LineAdd => {
                (F::SrcAlpha, F::One, Op::Add)
            }
            Self::Brighten => (F::Dst, F::SrcAlpha, Op::Add),
            Self::Subtract | Self::Darken | Self::EffectSubtract | Self::LineSubtract => {
                (F::SrcAlpha, F::One, Op::ReverseSubtract)
            }
            _ => return Some(w::BlendState::ALPHA_BLENDING),
        };
        Some(w::BlendState {
            color: C {
                src_factor,
                dst_factor,
                operation,
            },
            alpha: C::OVER,
        })
    }
}

pub(crate) struct Gpu {
    pub device: w::Device,
    pub queue: w::Queue,
    pub format: w::TextureFormat,
    camera: w::Buffer,
    global: w::BindGroup,
    images: w::BindGroupLayout,
    textures: Vec<w::BindGroup>,
    pipelines: [w::RenderPipeline; 20],
    depth: Option<(w::Extent3d, w::TextureView)>,
}

impl Gpu {
    pub async fn new(adapter: &w::Adapter, format: w::TextureFormat) -> Result<Self> {
        let (device, queue) = adapter
            .request_device(
                &w::DeviceDescriptor {
                    label: Some("Kurenai"),
                    required_limits: w::Limits::downlevel_defaults()
                        .using_resolution(adapter.limits()),
                    ..Default::default()
                },
                None,
            )
            .await
            .map_err(|e| e.to_string())?;
        let shader = device.create_shader_module(w::include_wgsl!("stage.wgsl"));
        let camera = device.create_buffer(&w::BufferDescriptor {
            label: Some("Kurenai camera"),
            size: 96,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&w::SamplerDescriptor {
            address_mode_u: w::AddressMode::Repeat,
            address_mode_v: w::AddressMode::Repeat,
            mag_filter: w::FilterMode::Linear,
            min_filter: w::FilterMode::Linear,
            ..Default::default()
        });
        let globals = device.create_bind_group_layout(&w::BindGroupLayoutDescriptor {
            label: Some("Kurenai camera layout"),
            entries: &[
                w::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: w::ShaderStages::VERTEX_FRAGMENT,
                    ty: w::BindingType::Buffer {
                        ty: w::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                w::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: w::ShaderStages::FRAGMENT,
                    ty: w::BindingType::Sampler(w::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let global = device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Kurenai camera and filter"),
            layout: &globals,
            entries: &[
                w::BindGroupEntry {
                    binding: 0,
                    resource: camera.as_entire_binding(),
                },
                w::BindGroupEntry {
                    binding: 1,
                    resource: w::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let images = device.create_bind_group_layout(&w::BindGroupLayoutDescriptor {
            label: Some("Kurenai image layout"),
            entries: &[w::BindGroupLayoutEntry {
                binding: 0,
                visibility: w::ShaderStages::FRAGMENT,
                count: None,
                ty: w::BindingType::Texture {
                    sample_type: w::TextureSampleType::Float { filterable: true },
                    view_dimension: w::TextureViewDimension::D2,
                    multisampled: false,
                },
            }],
        });
        let layout = device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
            label: Some("Kurenai pipeline layout"),
            bind_group_layouts: &[&globals, &images],
            push_constant_ranges: &[],
        });
        let modes = [
            Mode::Opaque,
            Mode::Alpha,
            Mode::Add,
            Mode::Brighten,
            Mode::Subtract,
            Mode::Weapon,
            Mode::Fringe,
            Mode::Effect,
            Mode::EffectAdd,
            Mode::EffectSubtract,
            Mode::Line,
            Mode::LineAlpha,
            Mode::LineAdd,
            Mode::LineSubtract,
            Mode::Overlay,
            Mode::Flat,
            Mode::Glow,
            Mode::Darken,
            Mode::Mask,
            Mode::Masked,
        ];
        let pipelines = modes.map(|mode| {
            let overlay = mode as usize >= Mode::Overlay as usize;
            let projected = !overlay && mode as usize >= Mode::Effect as usize;
            let vertex = if overlay {
                "screen"
            } else if projected {
                "projected"
            } else {
                "world"
            };
            let fragment = match mode {
                Mode::Fringe => "fringe",
                Mode::Brighten => "brighten",
                _ => "main",
            };
            let mask = if mode == Mode::Mask {
                w::ColorWrites::ALPHA
            } else {
                w::ColorWrites::ALL
            };
            let attributes =
                w::vertex_attr_array![0=>Float32x4,1=>Float32x2,2=>Float32x4,3=>Float32];
            device.create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some("Kurenai textured triangles"),
                layout: Some(&layout),
                vertex: w::VertexState {
                    module: &shader,
                    entry_point: Some(vertex),
                    buffers: &[w::VertexBufferLayout {
                        array_stride: size_of::<Vertex>() as u64,
                        step_mode: w::VertexStepMode::Vertex,
                        attributes: &attributes,
                    }],
                    compilation_options: Default::default(),
                },
                fragment: Some(w::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    targets: &[Some(w::ColorTargetState {
                        format,
                        blend: mode.blend(),
                        write_mask: mask,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: w::PrimitiveState {
                    topology: if projected && mode as usize >= Mode::Line as usize {
                        w::PrimitiveTopology::LineList
                    } else {
                        w::PrimitiveTopology::TriangleList
                    },
                    cull_mode: (mode == Mode::Weapon).then_some(w::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(w::DepthStencilState {
                    format: w::TextureFormat::Depth32Float,
                    depth_write_enabled: !overlay && !projected && mode != Mode::Fringe,
                    depth_compare: if overlay {
                        w::CompareFunction::Always
                    } else {
                        w::CompareFunction::Greater
                    },
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        });
        let mut gpu = Self {
            device,
            queue,
            format,
            camera,
            global,
            images,
            textures: Vec::new(),
            pipelines,
            depth: None,
        };
        gpu.upload(&[Image {
            size: [1, 1],
            rgba: vec![255; 4],
        }]);
        Ok(gpu)
    }

    pub fn release_scene(&mut self) {
        self.textures.truncate(1);
    }

    pub fn upload(&mut self, images: &[Image]) -> usize {
        let base = self.textures.len();
        for image in images {
            let [width, height] = image.size;
            if width == 0 || height == 0 {
                self.textures.push(self.textures[0].clone());
                continue;
            }
            self.upload_material(image);
        }
        base
    }

    pub fn upload_material(&mut self, image: &Image) -> (usize, w::Texture) {
        let [width, height] = image.size;
        let id = self.textures.len();
        let texture = self.device.create_texture_with_data(
            &self.queue,
            &w::TextureDescriptor {
                label: Some("Kurenai material"),
                size: w::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                dimension: w::TextureDimension::D2,
                mip_level_count: 1,
                sample_count: 1,
                format: w::TextureFormat::Rgba8Unorm,
                usage: w::TextureUsages::TEXTURE_BINDING | w::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            w::util::TextureDataOrder::LayerMajor,
            &image.rgba,
        );
        let view = texture.create_view(&Default::default());
        self.textures
            .push(self.device.create_bind_group(&w::BindGroupDescriptor {
                label: Some("Kurenai material"),
                layout: &self.images,
                entries: &[w::BindGroupEntry {
                    binding: 0,
                    resource: w::BindingResource::TextureView(&view),
                }],
            }));
        (id, texture)
    }

    pub fn capture_target(&self, [width, height]: [u32; 2]) -> w::Texture {
        self.device.create_texture(&w::TextureDescriptor {
            label: Some("Kurenai capture"),
            size: w::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            dimension: w::TextureDimension::D2,
            mip_level_count: 1,
            sample_count: 1,
            format: self.format,
            usage: w::TextureUsages::RENDER_ATTACHMENT | w::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }

    pub fn draw(
        &mut self,
        target: &w::Texture,
        view: &[[f32; 4]; 6],
        rect: [f32; 4],
        clear: bool,
        draw: impl FnOnce(&Self, &mut w::RenderPass<'_>),
    ) {
        if self
            .depth
            .as_ref()
            .is_none_or(|(size, _)| *size != target.size())
        {
            let depth = self.device.create_texture(&w::TextureDescriptor {
                label: Some("Kurenai Z"),
                size: target.size(),
                dimension: w::TextureDimension::D2,
                mip_level_count: 1,
                sample_count: 1,
                format: w::TextureFormat::Depth32Float,
                usage: w::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            self.depth = Some((target.size(), depth.create_view(&Default::default())));
        }
        self.queue
            .write_buffer(&self.camera, 0, bytemuck::cast_slice(view));
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let color = target.create_view(&Default::default());
        let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
            label: Some("Kurenai"),
            color_attachments: &[Some(w::RenderPassColorAttachment {
                view: &color,
                resolve_target: None,
                ops: w::Operations {
                    load: if clear {
                        w::LoadOp::Clear(w::Color::BLACK)
                    } else {
                        w::LoadOp::Load
                    },
                    store: w::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(w::RenderPassDepthStencilAttachment {
                view: &self.depth.as_ref().unwrap().1,
                depth_ops: Some(w::Operations {
                    load: w::LoadOp::Clear(0.),
                    store: w::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        let [x, y, w, h] = rect;
        pass.set_viewport(x, y, w, h, 0., 1.);
        pass.set_scissor_rect(
            x as u32,
            y as u32,
            (x + w).ceil().min(target.width() as f32) as u32 - x as u32,
            (y + h).ceil().min(target.height() as f32) as u32 - y as u32,
        );
        pass.set_bind_group(0, &self.global, &[]);
        draw(self, &mut pass);
        drop(pass);
        self.queue.submit([encoder.finish()]);
    }

    pub(super) fn batch(&self, pass: &mut w::RenderPass<'_>, mesh: &Mesh, range: Range<usize>) {
        for batch in &mesh.batches[range] {
            pass.set_bind_group(1, &self.textures[batch.image], &[]);
            pass.set_pipeline(&self.pipelines[batch.mode as usize]);
            pass.draw_indexed(batch.indices.clone(), 0, 0..1);
            if batch.fringe {
                pass.set_pipeline(&self.pipelines[Mode::Fringe as usize]);
                pass.draw_indexed(batch.indices.clone(), 0, 0..1);
            }
        }
    }
}
