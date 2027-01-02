//! Apply the mission environment before compositing PSP overlays.
use super::{COLOR, Target, w};
use w::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(in crate::window::taizen) struct Uniforms {
    pub clip: [[f32; 4]; 4],
    pub inverse: [[f32; 4]; 4],
    pub eye_exposure: [f32; 4],
    pub horizon_sky: [f32; 4],
    pub direction_count: [f32; 4],
    pub sunlight_radius: [f32; 4],
    pub tint_shadows: [f32; 4],
    pub water: [f32; 4],
    pub ripple: [f32; 4],
    pub fires: [[f32; 4]; 32],
}
pub(in crate::window::taizen) struct Environment {
    pub(in crate::window::taizen) uniforms: Uniforms,
    pub(in crate::window::taizen) particles: Vec<[f32; 10]>,
}

pub(super) struct Composite {
    layout: w::BindGroupLayout,
    buffer: w::Buffer,
    environment: w::RenderPipeline,
    paint: w::RenderPipeline,
}

impl Composite {
    pub(super) fn new(device: &w::Device) -> Self {
        let shader = device.create_shader_module(w::include_wgsl!("../environment.wgsl"));
        let texture = |binding| w::BindGroupLayoutEntry {
            binding,
            visibility: w::ShaderStages::VERTEX_FRAGMENT,
            ty: w::BindingType::Texture {
                sample_type: w::TextureSampleType::Float { filterable: false },
                view_dimension: w::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&w::BindGroupLayoutDescriptor {
            label: Some("Taizen scene data"),
            entries: &[
                w::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: w::ShaderStages::FRAGMENT,
                    ty: w::BindingType::Buffer {
                        ty: w::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                texture(1),
                texture(2),
            ],
        });
        let buffer = device.create_buffer(&w::BufferDescriptor {
            label: Some("Taizen environment"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pipeline_layout = device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = |vertex, fragment, buffers: &[w::VertexBufferLayout<'_>], blend| {
            device.create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some(fragment),
                layout: Some(&pipeline_layout),
                vertex: w::VertexState {
                    module: &shader,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers,
                },
                fragment: Some(w::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(w::ColorTargetState {
                        format: COLOR,
                        blend,
                        write_mask: w::ColorWrites::COLOR,
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let environment = pipeline("full_screen", "environment", &[], None);
        let attributes = w::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x2];
        let paint = pipeline(
            "particle",
            "paint",
            &[w::VertexBufferLayout {
                array_stride: std::mem::size_of::<[f32; 10]>() as u64,
                step_mode: w::VertexStepMode::Vertex,
                attributes: &attributes,
            }],
            Some(w::BlendState::ALPHA_BLENDING),
        );
        Self {
            layout,
            buffer,
            environment,
            paint,
        }
    }

    pub(super) fn draw(
        &self,
        d: &w::Device,
        q: &w::Queue,
        encoder: &mut w::CommandEncoder,
        target: &Target,
        scene: &Environment,
    ) {
        q.write_buffer(&self.buffer, 0, bytemuck::bytes_of(&scene.uniforms));
        let group = d.create_bind_group(&w::BindGroupDescriptor {
            label: Some("PSP environment"),
            layout: &self.layout,
            entries: &[
                w::BindGroupEntry {
                    binding: 0,
                    resource: self.buffer.as_entire_binding(),
                },
                w::BindGroupEntry {
                    binding: 1,
                    resource: w::BindingResource::TextureView(&target.scene),
                },
                w::BindGroupEntry {
                    binding: 2,
                    resource: w::BindingResource::TextureView(&target.mask),
                },
            ],
        });
        let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
            color_attachments: &[Some(w::RenderPassColorAttachment {
                view: &target.screen,
                resolve_target: None,
                ops: w::Operations {
                    load: w::LoadOp::Clear(w::Color::BLACK),
                    store: w::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_bind_group(0, &group, &[]);
        pass.set_pipeline(&self.environment);
        pass.draw(0..3, 0..1);
        if !scene.particles.is_empty() {
            let buffer = d.create_buffer_init(&w::util::BufferInitDescriptor {
                label: Some("PSP particles"),
                contents: bytemuck::cast_slice(&scene.particles),
                usage: w::BufferUsages::VERTEX,
            });
            pass.set_pipeline(&self.paint);
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..scene.particles.len() as u32, 0..1);
        }
    }
}
