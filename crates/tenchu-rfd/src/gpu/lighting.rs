//! The desktop renderer supplies its light grid, receiver shader and depth
//! targets. Shadow passes replay the same skinned vertices and alpha tests.
use super::*;
use glam::Mat4;
use wgpu::util::DeviceExt;

pub struct ShadowFace {
    pub shelter: bool,
    pub matrix: Mat4,
    pub emission: [f32; 4],
    pub source_size: f32,
    pub depth: wgpu::TextureView,
    pub readable: Option<wgpu::TextureView>,
    pub size: u32,
}

pub struct Lighting {
    pub units: f32,
    pub enabled: bool,
    pub relighting: f32,
    pub day: f32,
    pub horizon: Option<[f32; 3]>,
    pub weapon_reflections: f32,
    pub water: water::Water,
    pub bindings: wgpu::BindGroup,
    pub faces: Vec<ShadowFace>,
}

const SOURCE: &str = concat!(
    include_str!("magnify.wgsl"),
    include_str!("draw.wgsl"),
    include_str!("relief.wgsl"),
    "\n",
    include_str!("model.wgsl")
);

pub(super) fn shader(device: &wgpu::Device, extra: &str, gl: bool) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("RFD"),
        source: wgpu::ShaderSource::Wgsl(
            format!(
                "const GL_PALETTE = {gl};\n{}\n{}\n{SOURCE}\n{extra}",
                tenchu_assets::FOLIAGE_SHADER,
                tenchu_assets::BLOOD_SHADER
            )
            .into(),
        ),
    })
}

pub(super) const ORIGINAL: &str = "
fn project(p: vec4f, world: vec3f) -> vec4f { return p; }
fn sky_exposure(position: vec3f) -> f32 { return 1.0; }
fn shade_surface(f: Fragment, rgb: vec3f, slope: vec3f, outdoors: f32) -> vec3f { return rgb; }
";

struct Layer {
    data: wgpu::Buffer,
    bindings: wgpu::BindGroup,
}

pub(super) struct Programs {
    pub layout: wgpu::PipelineLayout,
    pub receiver: wgpu::ShaderModule,
    caster: wgpu::ShaderModule,
    face_layout: wgpu::BindGroupLayout,
    caster_layout: wgpu::PipelineLayout,
    casters: HashMap<u32, wgpu::RenderPipeline>,
    layers: Vec<Layer>,
}

impl Renderer {
    /// Use the same group-three layout and WGSL for the lifetime of this renderer.
    pub fn set_lighting(
        &mut self,
        device: &wgpu::Device,
        lighting: Lighting,
        program: impl FnOnce() -> (wgpu::BindGroupLayout, String),
    ) {
        if self.programs.is_none() {
            let (layout, source) = program();
            let face_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("RFD shadow face"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
            let pipeline_layout = |fourth: &wgpu::BindGroupLayout| {
                device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("RFD scene lighting"),
                    bind_group_layouts: &[&self.uniforms, &self.textures, &self.textures, fourth],
                    push_constant_ranges: &[],
                })
            };
            self.programs = Some(Programs {
                layout: pipeline_layout(&layout),
                receiver: shader(device, &source, self.gl),
                caster: shader(device, include_str!("caster.wgsl"), self.gl),
                caster_layout: pipeline_layout(&face_layout),
                face_layout,
                casters: HashMap::new(),
                layers: Vec::new(),
            });
        }
        self.drawn = None;
        self.lighting = Some(lighting);
    }

    pub fn clear_lighting(&mut self) {
        if self.lighting.take().is_some() {
            self.drawn = None;
        }
    }

    pub(super) fn cast_shadows(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
    ) -> Result<()> {
        let (Some(lights), Some(programs), Some(buffers)) =
            (&self.lighting, &mut self.programs, &self.buffers)
        else {
            return Ok(());
        };
        let Some(first) = lights.faces.first() else {
            return Ok(());
        };
        let mut draws = Vec::new();
        for record in &self.batch.records {
            if !record.caster || record.indices.is_empty() {
                continue;
            }
            let id = record.pipeline.shader;
            if let Entry::Vacant(slot) = programs.casters.entry(id) {
                slot.insert(caster(
                    device,
                    &programs.caster_layout,
                    &programs.caster,
                    id,
                    first.readable.is_some(),
                )?);
            }
            draws.push(record);
        }
        for (i, face) in lights.faces.iter().enumerate() {
            let mut data = [0f32; 24];
            data[..16].copy_from_slice(&face.matrix.to_cols_array());
            data[16..20].copy_from_slice(&face.emission);
            data[20] = face.source_size;
            if i == programs.layers.len() {
                let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("RFD depth projection"),
                    contents: bytemuck::bytes_of(&data),
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                });
                let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("RFD depth projection"),
                    layout: &programs.face_layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buffer.as_entire_binding(),
                    }],
                });
                programs.layers.push(Layer {
                    data: buffer,
                    bindings,
                });
            } else {
                queue.write_buffer(&programs.layers[i].data, 0, bytemuck::bytes_of(&data));
            }
            let colors = [face
                .readable
                .as_ref()
                .map(|view| wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: operations(true, wgpu::Color::WHITE),
                })];
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("RFD shadow"),
                color_attachments: if face.readable.is_some() {
                    &colors
                } else {
                    &[]
                },
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &face.depth,
                    depth_ops: Some(operations(true, 1.)),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_viewport(0., 0., face.size as f32, face.size as f32, 0., 1.);
            pass.set_bind_group(3, &programs.layers[i].bindings, &[]);
            let mut previous: Option<&data::Record> = None;
            for &record in &draws {
                if face.shelter && !record.shelter {
                    continue;
                }
                if previous.is_none_or(|p| p.pipeline.shader != record.pipeline.shader) {
                    pass.set_pipeline(&programs.casters[&record.pipeline.shader]);
                }
                record.draw(&mut pass, buffers, &self.images, previous);
                previous = Some(record);
            }
        }
        Ok(())
    }
}

fn caster(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    module: &wgpu::ShaderModule,
    id: u32,
    gl: bool,
) -> Result<wgpu::RenderPipeline> {
    let (entry, buffers) = pipeline::vertex_formats(id)?;
    Ok(
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("RFD shadow caster"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some(entry),
                buffers: &buffers,
                compilation_options: Default::default(),
            },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.,
                },
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some(if gl { "readable_depth" } else { "depth" }),
                compilation_options: Default::default(),
                targets: if gl {
                    &[Some(wgpu::ColorTargetState {
                        format: wgpu::TextureFormat::R32Float,
                        blend: None,
                        write_mask: wgpu::ColorWrites::RED,
                    })]
                } else {
                    &[]
                },
            }),
            multiview: None,
            cache: None,
        }),
    )
}
