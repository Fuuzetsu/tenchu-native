//! Optional water materials. Shade the same stage triangles at their
//! original place in the draw list, before any framebuffer wave pass.
use super::{Gpu, Mode, Vertex, w};
use crate::visuals::water::Kind;
use crate::window::kurenai::graphics::{Options, World, model_lights, weather::UNITS};
use glam::Vec3;
use tenchu_assets::kurenai::scenery::{AlphaTest, Batch, Chunk};

pub(in crate::window::kurenai::graphics) fn water_material(
    chunk: &Chunk,
    batch: &Batch,
    name: &str,
) -> Kind {
    // Stage BG flags request framebuffer or scroll waves. The rest are
    // identified translucent SMP surfaces on SLPS-25384. A material kind
    // alone also selects fences, shadows and flare textures. Exclude the
    // multiplicative caustic layers and the base underneath m0anime.
    if !batch.translucent
        || !matches!(chunk.alpha, 0x44 | 0x48)
        || matches!(batch.test, AlphaTest::RgbOnly(_))
    {
        return Kind::Off;
    }
    match name {
        "51water2" | "61water2" | "00xwater" | "06x_water" => Kind::Waterfall,
        _ if chunk.flags & 0xc000_0000 != 0 => Kind::Surface,
        "00water" | "11water" | "12wt_b" | "20wt_b" | "1z0water" | "6zwater" | "61water"
        | "71water" | "zzwater" | "21water" | "31water" | "41water" | "4mizu1" | "2_mizu2" => {
            Kind::Surface
        }
        _ => Kind::Off,
    }
}

const LIGHTS: usize = 128;
type Uniforms = [[f32; 4]; 4 + 2 * LIGHTS];

pub(super) struct Waves {
    samples: u32,
    parameters: w::Buffer,
    binding: w::BindGroup,
    passes: [w::RenderPipeline; 4],
}

impl Gpu {
    pub(in crate::window::kurenai::graphics) fn water(
        &mut self,
        options: &Options,
        world: &World,
        index: usize,
        falling: bool,
        visible: bool,
    ) -> bool {
        self.use_water = visible
            && (options.water.reflections > 0 || (falling && options.water.foam > 0))
            && options.textures
            && options.shading;
        if !self.use_water {
            return false;
        }
        if self
            .waves
            .as_ref()
            .is_none_or(|p| p.samples != self.samples())
        {
            self.waves = Some(Waves::new(self));
        }
        let mut parameters = uniforms(options, world, index);
        parameters[1][3] = f32::from(falling);
        self.queue.write_buffer(
            &self.waves.as_ref().unwrap().parameters,
            0,
            bytemuck::cast_slice(&parameters),
        );
        true
    }
}

pub(in crate::window::kurenai::graphics) fn water_time(world: &World) -> f32 {
    // Use the shared game field clock, never redraw count or host time.
    let fields = world.mission.particles.stage.weather_fields();
    (fields % 72000) as f32 / 60.
}

fn uniforms(options: &Options, world: &World, index: usize) -> Uniforms {
    let mut rows = [[0.; 4]; 4 + 2 * LIGHTS];
    rows[0] = options.water.parameters();
    rows[1][0] = water_time(world);
    rows[1][1] = f32::from(options.water.reflective);
    let environment = &world.display.environment;
    let key = environment.material(false).light;
    if key.enabled {
        rows[2] = (Vec3::from(key.position) * UNITS).extend(1.).into();
        rows[3] = Vec3::from(key.color).extend(0.).into();
    }
    if !options.water.reflective {
        return rows;
    }
    let mut lights = model_lights(world);
    if index == 1
        && let Some(p) = &world.partner
        && world.mission.game.cutscene_status & 1 == 0
    {
        let areas = |position| {
            world
                .streaming
                .layout
                .visibility(
                    &world.stage,
                    position,
                    world.mission.game.cutscene_status,
                    world.mission.game.judgment,
                    0,
                )
                .areas
        };
        let eye = p.player.actor.position.into();
        let extra = areas(eye) & !areas(world.player.actor.position.into());
        if extra != 0 {
            for lamp in environment.lights(eye, extra) {
                if !lights.contains(&lamp) {
                    lights.to_mut().push(lamp);
                }
            }
        }
    }
    let sources = options
        .debug_light
        .iter()
        .chain(lights.iter())
        .filter(|l| l.is_point() && l.radius > 0.)
        .take(LIGHTS);
    for (i, source) in sources.enumerate() {
        rows[1][2] += 1.;
        rows[4 + 2 * i] = (Vec3::from(source.position) * UNITS)
            .extend(source.radius * UNITS)
            .into();
        rows[5 + 2 * i] = Vec3::from(source.color).extend(0.).into();
    }
    rows
}

impl Waves {
    fn new(gpu: &Gpu) -> Self {
        let device = &gpu.device;
        let shader = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Kurenai water lighting"),
            source: w::ShaderSource::Wgsl(
                [
                    tenchu_rfd::gpu::MAGNIFY,
                    tenchu_rfd::gpu::RELIEF,
                    include_str!("stage.wgsl"),
                    include_str!("../../renderer/waves.wgsl"),
                    include_str!("water.wgsl"),
                ]
                .concat()
                .into(),
            ),
        });
        let parameters = device.create_buffer(&w::BufferDescriptor {
            label: Some("Stage water lamps"),
            size: size_of::<Uniforms>() as u64,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let lamps = device.create_bind_group_layout(&w::BindGroupLayoutDescriptor {
            label: Some("Kurenai water parameters"),
            entries: &[w::BindGroupLayoutEntry {
                binding: 1,
                visibility: w::ShaderStages::FRAGMENT,
                ty: w::BindingType::Buffer {
                    ty: w::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let binding = device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Kurenai water parameters"),
            layout: &lamps,
            entries: &[w::BindGroupEntry {
                binding: 1,
                resource: parameters.as_entire_binding(),
            }],
        });
        let globals = gpu.pipelines[Mode::Alpha as usize].get_bind_group_layout(0);
        let layout = device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
            label: Some("Kurenai water materials"),
            bind_group_layouts: &[&globals, &gpu.images, &lamps],
            push_constant_ranges: &[],
        });
        let samples = gpu.samples();
        let passes = [Mode::Alpha, Mode::Add, Mode::FrameAlpha, Mode::FrameAdd].map(|mode| {
            let added = matches!(mode, Mode::Add | Mode::FrameAdd);
            device.create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some("Kurenai water material"),
                layout: Some(&layout),
                vertex: w::VertexState {
                    module: &shader, entry_point: Some("surface_vertex"),
                    buffers: &[w::VertexBufferLayout {
                        array_stride: size_of::<Vertex>() as u64,
                        step_mode: w::VertexStepMode::Vertex,
                        attributes: &w::vertex_attr_array![0=>Float32x4,1=>Float32x2,2=>Float32x4,3=>Float32],
                    }],
                    compilation_options: Default::default(),
                },
                fragment: Some(w::FragmentState {
                    module: &shader, entry_point: Some(if added { "wave_add" } else { "wave_alpha" }),
                    targets: &[Some(w::ColorTargetState {
                        format: gpu.format, blend: mode.blend(), write_mask: w::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: Some(w::DepthStencilState {
                    format: w::TextureFormat::Depth32Float,
                    depth_write_enabled: !matches!(mode, Mode::FrameAlpha | Mode::FrameAdd),
                    depth_compare: w::CompareFunction::Greater,
                    stencil: Default::default(), bias: Default::default(),
                }),
                multisample: w::MultisampleState { count: samples, ..Default::default() },
                multiview: None, cache: None,
            })
        });
        Self {
            samples,
            parameters,
            binding,
            passes,
        }
    }

    pub(super) fn bind(&self, pass: &mut w::RenderPass<'_>, mode: Mode) {
        let i = match mode {
            Mode::Alpha => 0,
            Mode::Add => 1,
            Mode::FrameAlpha => 2,
            Mode::FrameAdd => 3,
            _ => unreachable!(),
        };
        pass.set_pipeline(&self.passes[i]);
        pass.set_bind_group(2, &self.binding, &[]);
    }
}
