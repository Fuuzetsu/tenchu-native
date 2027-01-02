//! Apply the mission environment before compositing PSP overlays.
use super::{Arc, COLOR, Image, Target, Weak, w};
use crate::{
    renderer::shelter::Shelter,
    settings::Weather,
    visuals::{surfaces::Surfaces, weather::SurfaceWeather},
};
use w::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(in crate::window::taizen) struct Grade {
    pub exposure_gamma: [f32; 4],
    pub fog_haze: [f32; 4],
    pub sharpen: f32,
    pub bloom: f32,
    pub threshold: f32,
    pub vignette: f32,
    pub occlusion: f32,
    pub radius: i32,
    pub contrast: f32,
    pub saturation: f32,
    pub filmic: u32,
    pub enabled: u32,
    pub padding: [u32; 2],
}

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
    pub sky: [f32; 4],
    pub stars: [f32; 4],
    pub weather: [f32; 4],
    pub atmosphere: [f32; 4],
    pub cover: [[[f32; 4]; 4]; 2],
    pub fires: [[f32; 4]; 32],
    pub grade: Grade,
}
pub(in crate::window::taizen) struct Environment {
    pub(in crate::window::taizen) uniforms: Uniforms,
    pub(in crate::window::taizen) panorama: Option<Arc<Image>>,
    pub(in crate::window::taizen) shelter: Option<(Arc<Surfaces>, SurfaceWeather, Weather)>,
    pub(in crate::window::taizen) particles: Vec<[f32; 10]>,
}

pub(super) struct Composite {
    layout: w::BindGroupLayout,
    buffer: w::Buffer,
    environment: w::RenderPipeline,
    paint: w::RenderPipeline,
    grade: w::RenderPipeline,
    panorama: Option<(Weak<Image>, w::TextureView)>,
    shelter: Option<(Weak<Surfaces>, Shelter)>,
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
                texture(3),
                texture(4),
                texture(5),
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
        let grade = pipeline("full_screen", "grade", &[], None);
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
            grade,
            panorama: None,
            shelter: None,
        }
    }

    pub(super) fn draw(
        &mut self,
        d: &w::Device,
        q: &w::Queue,
        encoder: &mut w::CommandEncoder,
        target: &Target,
        scene: &Environment,
    ) {
        let mut uniforms = scene.uniforms;
        let mut sky = &target.mask;
        if let Some(image) = &scene.panorama {
            let key = Arc::downgrade(image);
            if self
                .panorama
                .as_ref()
                .is_none_or(|(old, _)| !key.ptr_eq(old))
            {
                let desc = super::descriptor(image.size, COLOR, w::TextureUsages::TEXTURE_BINDING);
                let texture = d.create_texture_with_data(
                    q,
                    &desc,
                    w::util::TextureDataOrder::LayerMajor,
                    &image.rgba,
                );
                self.panorama = Some((key, texture.create_view(&Default::default())));
            }
            sky = &self.panorama.as_ref().unwrap().1;
        } else {
            self.panorama = None;
        }
        let mut cover = [&target.mask; 2];
        if let Some((floor, weather, settings)) = &scene.shelter {
            let key = Arc::downgrade(floor);
            if self
                .shelter
                .as_ref()
                .is_none_or(|(old, _)| !key.ptr_eq(old))
            {
                let vertices = floor.grid_positions().collect::<Vec<_>>();
                self.shelter = Some((key, Shelter::new(d, true, &vertices)));
            }
            let shelter = &mut self.shelter.as_mut().unwrap().1;
            let mut camera = uniforms.clip;
            for col in &mut camera {
                col[2] = (col[2] + col[3]) * 0.5;
            }
            shelter.prepare(
                d,
                q,
                (glam::Mat4::from_cols_array_2d(&camera), None),
                *weather,
                settings,
                None,
            );
            for (index, view) in cover.iter_mut().enumerate() {
                if let Some((matrix, map)) = shelter.packed_weather(index) {
                    uniforms.cover[index] = matrix.to_cols_array_2d();
                    *view = map;
                }
            }
        } else {
            self.shelter = None;
        }
        q.write_buffer(&self.buffer, 0, bytemuck::bytes_of(&uniforms));
        let group = |input: &w::TextureView| {
            d.create_bind_group(&w::BindGroupDescriptor {
                label: Some("PSP scene inputs"),
                layout: &self.layout,
                entries: &[
                    w::BindGroupEntry {
                        binding: 0,
                        resource: self.buffer.as_entire_binding(),
                    },
                    w::BindGroupEntry {
                        binding: 1,
                        resource: w::BindingResource::TextureView(input),
                    },
                    w::BindGroupEntry {
                        binding: 2,
                        resource: w::BindingResource::TextureView(&target.mask),
                    },
                    w::BindGroupEntry {
                        binding: 3,
                        resource: w::BindingResource::TextureView(sky),
                    },
                    w::BindGroupEntry {
                        binding: 4,
                        resource: w::BindingResource::TextureView(cover[0]),
                    },
                    w::BindGroupEntry {
                        binding: 5,
                        resource: w::BindingResource::TextureView(cover[1]),
                    },
                ],
            })
        };
        fn attachment(output: &w::TextureView) -> w::RenderPassColorAttachment<'_> {
            w::RenderPassColorAttachment {
                view: output,
                resolve_target: None,
                ops: w::Operations {
                    load: w::LoadOp::Clear(w::Color::BLACK),
                    store: w::StoreOp::Store,
                },
            }
        }
        let (input, lit) = target.environment_views(scene);
        let mut environment = encoder.begin_render_pass(&w::RenderPassDescriptor {
            label: Some("PSP environment"),
            color_attachments: &[Some(attachment(lit))],
            ..Default::default()
        });
        environment.set_bind_group(0, &group(input), &[]);
        environment.set_pipeline(&self.environment);
        environment.draw(0..3, 0..1);
        if !scene.particles.is_empty() {
            let buffer = d.create_buffer_init(&w::util::BufferInitDescriptor {
                label: Some("PSP particles"),
                contents: bytemuck::cast_slice(&scene.particles),
                usage: w::BufferUsages::VERTEX,
            });
            environment.set_pipeline(&self.paint);
            environment.set_vertex_buffer(0, buffer.slice(..));
            environment.draw(0..scene.particles.len() as u32, 0..1);
        }
        drop(environment);
        if scene.uniforms.grade.enabled != 0 {
            let mut grade = encoder.begin_render_pass(&w::RenderPassDescriptor {
                label: Some("PSP post-processing"),
                color_attachments: &[Some(attachment(&target.screen))],
                ..Default::default()
            });
            grade.set_bind_group(0, &group(lit), &[]);
            grade.set_pipeline(&self.grade);
            grade.draw(0..3, 0..1);
        }
    }
}
