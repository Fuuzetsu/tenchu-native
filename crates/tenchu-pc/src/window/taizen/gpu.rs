//! Native PSP presentation. The command reader supplies the same clipped
//! geometry as the reference renderer. Keep the result on the UI device.
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
};
use tenchu_assets::pixels::Image;
use tenchu_taizen::render::batches::{Batches, Pipeline, Primitive};
use wgpu as w;
mod composite;
use composite::Composite;
pub(super) use composite::{Environment, Grade, Uniforms};

const COLOR: w::TextureFormat = w::TextureFormat::Rgba8Unorm;
const DEPTH: w::TextureFormat = w::TextureFormat::Depth24PlusStencil8;

fn compare(test: u32) -> w::CompareFunction {
    use w::CompareFunction::*;
    [
        Never,
        Always,
        Equal,
        NotEqual,
        Less,
        LessEqual,
        Greater,
        GreaterEqual,
    ][test as usize & 7]
}

fn blend((mode, src, dst): (u32, u32, u32)) -> w::BlendState {
    use w::BlendFactor::*;
    let factor = |code, other, fixed| match code {
        0 => other,
        1 if other == Dst => OneMinusDst,
        1 => OneMinusSrc,
        2 => SrcAlpha,
        3 => OneMinusSrcAlpha,
        10 if fixed == 0 => Zero,
        10 if fixed != 0xffffff => Constant,
        _ => One,
    };
    w::BlendState {
        color: w::BlendComponent {
            operation: match mode >> 8 & 7 {
                1 => w::BlendOperation::Subtract,
                2 => w::BlendOperation::ReverseSubtract,
                _ => w::BlendOperation::Add,
            },
            src_factor: factor(mode & 15, Dst, src),
            dst_factor: factor(mode >> 4 & 15, Src, dst),
        },
        alpha: w::BlendComponent::REPLACE,
    }
}
fn color(value: u32) -> w::Color {
    let [r, g, b, _] = value.to_le_bytes().map(|v| f64::from(v) / 255.);
    w::Color { r, g, b, a: 1. }
}
fn pipeline(
    device: &w::Device,
    layout: &w::PipelineLayout,
    module: &w::ShaderModule,
    key: Pipeline,
) -> w::RenderPipeline {
    let stencil = key.stencil.map_or_else(Default::default, |(test, pass)| {
        use w::StencilOperation::*;
        let face = w::StencilFaceState {
            compare: compare(test),
            pass_op: match pass {
                1 => Zero,
                2 => Replace,
                3 => Invert,
                4 => IncrementClamp,
                5 => DecrementClamp,
                _ => Keep,
            },
            ..Default::default()
        };
        w::StencilState {
            front: face,
            back: face,
            read_mask: test >> 16,
            write_mask: 255,
        }
    });
    let attributes = w::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4];
    device.create_render_pipeline(&w::RenderPipelineDescriptor {
        label: Some("PSP scene"),
        layout: Some(layout),
        vertex: w::VertexState {
            module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[w::VertexBufferLayout {
                array_stride: std::mem::size_of::<[[f32; 4]; 6]>() as u64,
                step_mode: w::VertexStepMode::Vertex,
                attributes: &attributes,
            }],
        },
        fragment: Some(w::FragmentState {
            module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[
                Some(w::ColorTargetState {
                    format: COLOR,
                    blend: key.blend.map(blend),
                    write_mask: w::ColorWrites::COLOR,
                }),
                Some(w::ColorTargetState {
                    format: COLOR,
                    blend: None,
                    write_mask: if key.write_depth {
                        w::ColorWrites::ALL
                    } else {
                        w::ColorWrites::ALPHA
                    },
                }),
            ],
        }),
        primitive: w::PrimitiveState {
            topology: match key.primitive {
                Primitive::Points => w::PrimitiveTopology::PointList,
                Primitive::Lines => w::PrimitiveTopology::LineList,
                Primitive::Triangles => w::PrimitiveTopology::TriangleList,
            },
            ..Default::default()
        },
        depth_stencil: Some(w::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: key.write_depth,
            depth_compare: key.depth.map_or(w::CompareFunction::Always, compare),
            stencil,
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview: None,
        cache: None,
    })
}

fn descriptor(
    size: [u32; 2],
    format: w::TextureFormat,
    usage: w::TextureUsages,
) -> w::TextureDescriptor<'static> {
    w::TextureDescriptor {
        label: Some("PSP surface"),
        size: w::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: w::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    }
}
struct Material {
    source: Weak<[Image]>,
    group: w::BindGroup,
}
fn upload(
    d: &w::Device,
    q: &w::Queue,
    layout: &w::BindGroupLayout,
    levels: &Arc<[Image]>,
    sampling: u32,
) -> Material {
    let mut desc = descriptor(
        levels[0].size,
        COLOR,
        w::TextureUsages::TEXTURE_BINDING | w::TextureUsages::COPY_DST,
    );
    desc.mip_level_count = levels.len() as u32;
    let tex = d.create_texture(&desc);
    for (index, image) in levels.iter().enumerate() {
        q.write_texture(
            w::TexelCopyTextureInfo {
                mip_level: index as u32,
                ..tex.as_image_copy()
            },
            &image.rgba,
            w::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * image.size[0]),
                rows_per_image: None,
            },
            w::Extent3d {
                width: image.size[0],
                height: image.size[1],
                depth_or_array_layers: 1,
            },
        );
    }
    let view = tex.create_view(&Default::default());
    let wrap = |bit| {
        if sampling & bit != 0 {
            w::AddressMode::ClampToEdge
        } else {
            w::AddressMode::Repeat
        }
    };
    let filter = if sampling & 4 != 0 {
        w::FilterMode::Linear
    } else {
        w::FilterMode::Nearest
    };
    let sampler = d.create_sampler(&w::SamplerDescriptor {
        address_mode_u: wrap(1),
        address_mode_v: wrap(2),
        mag_filter: filter,
        min_filter: filter,
        mipmap_filter: if sampling >> 3 > 1 {
            w::FilterMode::Linear
        } else {
            w::FilterMode::Nearest
        },
        anisotropy_clamp: ((sampling >> 3) as u16).max(1),
        ..Default::default()
    });
    let group = d.create_bind_group(&w::BindGroupDescriptor {
        label: Some("PSP texture"),
        layout,
        entries: &[
            w::BindGroupEntry {
                binding: 0,
                resource: w::BindingResource::TextureView(&view),
            },
            w::BindGroupEntry {
                binding: 1,
                resource: w::BindingResource::Sampler(&sampler),
            },
        ],
    });
    Material {
        source: Arc::downgrade(levels),
        group,
    }
}

struct Target {
    color: w::Texture,
    depth: w::TextureView,
    screen: w::TextureView,
    scene: w::TextureView,
    mask: w::TextureView,
    smooth: bool,
}
impl Target {
    // Alternate between the two existing color targets so the last pass
    // always finishes on the screen before the PSP draws its HUD.
    fn environment_views(&self, env: &Environment) -> (&w::TextureView, &w::TextureView) {
        if env.uniforms.grade.enabled != 0 {
            (&self.screen, &self.scene)
        } else {
            (&self.scene, &self.screen)
        }
    }
}
pub(super) struct Renderer {
    target: Option<Target>,
    composite: Option<Composite>,
    id: Option<egui::TextureId>,
    module: w::ShaderModule,
    layout: w::BindGroupLayout,
    pipeline_layout: w::PipelineLayout,
    pipelines: HashMap<Pipeline, w::RenderPipeline>,
    textures: HashMap<(usize, u32), Material>,
    white: Arc<[Image]>,
    buffer: Option<w::Buffer>,
}
impl Renderer {
    pub fn supported(device: &w::Device, frame: &Batches) -> bool {
        let limits = device.limits();
        let bytes = std::mem::size_of_val(frame.vertices.as_slice()) as u64;
        bytes.next_power_of_two() <= limits.max_buffer_size
            && frame.draws.iter().all(|draw| {
                draw.texture.as_ref().is_none_or(|levels| {
                    levels[0]
                        .size
                        .iter()
                        .all(|&size| (1..=limits.max_texture_dimension_2d).contains(&size))
                })
            })
    }
    pub fn new(d: &w::Device) -> Self {
        let module = d.create_shader_module(w::include_wgsl!("scene.wgsl"));
        let layout = d.create_bind_group_layout(&w::BindGroupLayoutDescriptor {
            label: Some("PSP material"),
            entries: &[
                w::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: w::ShaderStages::FRAGMENT,
                    ty: w::BindingType::Texture {
                        sample_type: w::TextureSampleType::Float { filterable: true },
                        view_dimension: w::TextureViewDimension::D2,
                        multisampled: false,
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
        let pipeline_layout = d.create_pipeline_layout(&w::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        Self {
            target: None,
            composite: None,
            id: None,
            module,
            layout,
            pipeline_layout,
            pipelines: HashMap::new(),
            textures: HashMap::new(),
            white: Arc::from([Image {
                size: [1, 1],
                rgba: vec![255; 4],
            }]),
            buffer: None,
        }
    }
    pub fn image(&self) -> &w::Texture {
        &self.target.as_ref().unwrap().color
    }
    pub fn present(
        &mut self,
        gpu: &egui_wgpu::RenderState,
        frame: &Batches,
        size: [u32; 2],
        smooth: bool,
        environment: Option<&Environment>,
    ) -> egui::TextureId {
        let changed = self
            .target
            .as_ref()
            .is_none_or(|t| t.smooth != smooth || [t.color.width(), t.color.height()] != size);
        self.render(&gpu.device, &gpu.queue, frame, size, environment);
        if changed {
            let target = self.target.as_mut().unwrap();
            target.smooth = smooth;
            let mut ui = gpu.renderer.write();
            let filter = if smooth {
                w::FilterMode::Linear
            } else {
                w::FilterMode::Nearest
            };
            if let Some(id) = self.id {
                ui.update_egui_texture_from_wgpu_texture(&gpu.device, &target.screen, filter, id);
            } else {
                self.id = Some(ui.register_native_texture(&gpu.device, &target.screen, filter));
            }
        }
        self.id.unwrap()
    }
    pub(super) fn release(self, gpu: &egui_wgpu::RenderState) {
        if let Some(id) = self.id {
            gpu.renderer.write().free_texture(&id);
        }
    }
    pub(super) fn render(
        &mut self,
        d: &w::Device,
        q: &w::Queue,
        frame: &Batches,
        size: [u32; 2],
        environment: Option<&Environment>,
    ) {
        use w::TextureUsages as Usage;
        if self
            .target
            .as_ref()
            .is_none_or(|t| [t.color.width(), t.color.height()] != size)
        {
            let color = d.create_texture(&descriptor(
                size,
                COLOR,
                Usage::RENDER_ATTACHMENT | Usage::TEXTURE_BINDING | Usage::COPY_SRC,
            ));
            let screen = color.create_view(&Default::default());
            let depth = d
                .create_texture(&descriptor(size, DEPTH, Usage::RENDER_ATTACHMENT))
                .create_view(&Default::default());
            let attachment = || {
                d.create_texture(&descriptor(
                    size,
                    COLOR,
                    Usage::RENDER_ATTACHMENT | Usage::TEXTURE_BINDING,
                ))
                .create_view(&Default::default())
            };
            self.target = Some(Target {
                scene: attachment(),
                mask: attachment(),
                color,
                screen,
                depth,
                smooth: false,
            });
        }
        let target = self.target.as_ref().unwrap();
        self.textures
            .retain(|_, texture| texture.source.strong_count() > 0);
        let mut keys = Vec::with_capacity(frame.draws.len());
        for draw in &frame.draws {
            let levels = draw.texture.as_ref().unwrap_or(&self.white);
            let key = (levels.as_ptr() as usize, draw.sampling);
            self.textures
                .entry(key)
                .or_insert_with(|| upload(d, q, &self.layout, levels, draw.sampling));
            keys.push(key);
            self.pipelines
                .entry(draw.pipeline)
                .or_insert_with(|| pipeline(d, &self.pipeline_layout, &self.module, draw.pipeline));
        }
        let bytes = bytemuck::cast_slice(&frame.vertices);
        let needed = bytes.len().max(64) as u64;
        if self.buffer.as_ref().is_none_or(|v| v.size() < needed) {
            self.buffer = Some(d.create_buffer(&w::BufferDescriptor {
                label: Some("PSP vertices"),
                size: needed.next_power_of_two(),
                usage: w::BufferUsages::VERTEX | w::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        let buffer = self.buffer.as_ref().unwrap();
        q.write_buffer(buffer, 0, bytes);
        let mut encoder = d.create_command_encoder(&Default::default());
        let split = if environment.is_some() {
            frame.overlay.unwrap_or(frame.draws.len())
        } else {
            frame.draws.len()
        };
        for overlay in [false, true] {
            if overlay {
                let Some(env) = environment else {
                    break;
                };
                self.composite
                    .get_or_insert_with(|| Composite::new(d))
                    .draw(d, q, &mut encoder, target, env);
                if split == frame.draws.len() {
                    break;
                }
            }
            let range = if overlay {
                split..frame.draws.len()
            } else {
                0..split
            };
            let store = if !overlay && split < frame.draws.len() {
                w::StoreOp::Store
            } else {
                w::StoreOp::Discard
            };
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                label: Some("PSP display lists"),
                color_attachments: &[
                    Some(w::RenderPassColorAttachment {
                        view: if !overlay && let Some(env) = environment {
                            target.environment_views(env).0
                        } else {
                            &target.screen
                        },
                        resolve_target: None,
                        ops: w::Operations {
                            load: if overlay {
                                w::LoadOp::Load
                            } else {
                                w::LoadOp::Clear(color(frame.clear))
                            },
                            store: w::StoreOp::Store,
                        },
                    }),
                    Some(w::RenderPassColorAttachment {
                        view: &target.mask,
                        resolve_target: None,
                        ops: w::Operations {
                            load: w::LoadOp::Clear(w::Color {
                                r: 1.,
                                g: 1.,
                                b: 1.,
                                a: 0.,
                            }),
                            store: if !overlay && environment.is_some() {
                                w::StoreOp::Store
                            } else {
                                w::StoreOp::Discard
                            },
                        },
                    }),
                ],
                depth_stencil_attachment: Some(w::RenderPassDepthStencilAttachment {
                    view: &target.depth,
                    depth_ops: Some(w::Operations {
                        load: if overlay {
                            w::LoadOp::Load
                        } else {
                            w::LoadOp::Clear(1.)
                        },
                        store,
                    }),
                    stencil_ops: Some(w::Operations {
                        load: if overlay {
                            w::LoadOp::Load
                        } else {
                            w::LoadOp::Clear(0)
                        },
                        store,
                    }),
                }),
                ..Default::default()
            });
            pass.set_vertex_buffer(0, buffer.slice(..));
            let mut active = None;
            for (draw, key) in frame.draws[range.clone()].iter().zip(&keys[range]) {
                let state = draw.pipeline;
                if active != Some(state) {
                    pass.set_pipeline(&self.pipelines[&state]);
                    if let Some((test, _)) = state.stencil {
                        pass.set_stencil_reference(test >> 8 & 255);
                    }
                    if let Some((mode, src, dst)) = state.blend {
                        pass.set_blend_constant(color(
                            if mode & 15 == 10 && src != 0 && src != 0xffffff {
                                src
                            } else {
                                dst
                            },
                        ));
                    }
                    active = Some(state);
                }
                pass.set_bind_group(0, &self.textures[key].group, &[]);
                pass.draw(draw.vertices.clone(), 0..1);
            }
        }
        q.submit([encoder.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window::taizen::*;
    #[test]
    #[ignore = "needs TENCHU_TAIZEN_DISC and a graphics adapter"]
    fn hardware_frames_match_the_portable_rasterizer() -> Result<()> {
        let instance = w::Instance::default();
        let gpu = pollster::block_on(egui_wgpu::RenderState::create(
            &Default::default(),
            &instance,
            None,
            None,
            1,
            false,
        ))
        .map_err(|e| e.to_string())?;
        eprintln!("adapter {:?}", gpu.adapter.get_info());
        let path = Destination::Taizen.connected()?.ok_or("Missing disc")?;
        let launch = Launch::parse(&[
            "--mission".into(),
            "16".into(),
            "--character".into(),
            "2".into(),
        ])?;
        let assets = Assets::open(source::open_disc(&path)?)?;
        let mut s = Application::new(assets, launch)?.session;
        s.settings = Settings::default();
        s.settings.retro = false;
        s.settings.graphics = Default::default();
        for _ in 0..600 {
            let game = &mut s.game;
            game.tick(Input {
                buttons: if game.briefing_ready()
                    || game.in_scene() && game.frame().is_multiple_of(12)
                {
                    8
                } else {
                    0
                },
                ..Default::default()
            })?;
            game.take_movie();
            if !game.menu_controls() {
                break;
            }
        }
        assert!(!s.game.menu_controls());
        for _ in 0..25 {
            s.game.tick(Input::default())?;
        }
        for (scene, scale, fog) in [
            ("mission", 2, true),
            ("mission", 3, true),
            ("mission", 3, false),
            ("mission", 2, false),
            ("nearest-post", 3, false),
            ("high", 2, true),
            ("ultra", 3, false),
            ("first-run", 1, false),
            ("first-run", 3, false),
            ("interpolated", 1, true),
            ("rain", 0, true),
            ("snow", 2, true),
            ("import", 0, true),
            ("retro", 3, true),
            ("title", 3, true),
        ] {
            use settings::presets::{MODERN_HIGH, MODERN_LOW, MODERN_ULTRA};
            if let Some(preset) = match scene {
                "nearest-post" | "ultra" => Some(MODERN_ULTRA),
                "high" => Some(MODERN_HIGH),
                "first-run" => Some(MODERN_LOW),
                _ => None,
            } {
                s.settings.set_visual_preset(preset);
                if scene == "nearest-post" {
                    let g = &mut s.settings.graphics;
                    g.set_filtering(0);
                    g.post.gamma = 130;
                    g.lighting.flame_motion = 0;
                }
                if scene == "high" {
                    let post = &mut s.settings.graphics.post;
                    post.filmic = false;
                    post.bloom_threshold = 35;
                    post.vignette = 50;
                    post.temperature = -15;
                    post.saturation = 125;
                    post.haze = 20;
                }
                s.world.tick(&s.game, &s.settings.graphics);
            }
            if scene == "interpolated" {
                for _ in 0..45 {
                    s.game.tick(Input {
                        y: 0,
                        ..Default::default()
                    })?;
                    s.world.tick(&s.game, &s.settings.graphics);
                }
                assert!(s.world.animation.poses.ready(&s.game));
                s.world.animation.phase = Some(0.5);
            }
            if matches!(scene, "rain" | "snow") {
                let g = &mut s.settings.graphics;
                g.weather.mode = if scene == "rain" {
                    settings::WeatherMode::Rainstorm
                } else {
                    settings::WeatherMode::Snow
                };
                g.sky.stars = 80;
                g.sky.backdrop = 2;
                s.world.tick(&s.game, g);
                s.world.preview(180, &s.game, g);
            }
            if scene == "import" {
                s.settings.graphics = Default::default();
                s.world = Default::default();
                s.game.set_imported_character(Some(s.game.character(2)?));
            }
            s.settings.retro = scene == "retro";
            if scene == "title" {
                s.game = boot(
                    s.game.assets().clone(),
                    Language::Japanese,
                    Saves::default(),
                    None,
                    None,
                    true,
                )?;
            }
            s.settings.taizen.resolution = scale;
            s.settings.graphics.fog = fog;
            s.fit_window(
                egui::vec2(853., 600.),
                gpu.device.limits().max_texture_dimension_2d,
            );
            let mut times = Vec::new();
            for _ in 0..10 {
                s.update = true;
                let now = Instant::now();
                s.prepare_surface(&gpu);
                assert!(s.surface.is_some(), "hardware path disabled");
                gpu.device.poll(w::Maintain::Wait);
                times.push(now.elapsed().as_micros());
            }
            times.sort();
            let (gpu_size, hardware) = s.gpu_pixels(&gpu)?;
            let now = Instant::now();
            let (size, reference) = s.pixels();
            let us = now.elapsed().as_micros();
            assert_eq!(gpu_size, size);
            assert_eq!(hardware.len(), reference.len());
            let delta = hardware
                .iter()
                .zip(&reference)
                .map(|(x, y)| u64::from(x.abs_diff(*y)))
                .sum::<u64>() as f64
                / reference.len() as f64;
            eprintln!(
                "{scene} {size:?} fog {fog}, GPU {} us median, CPU {us} us, mean channel error {delta:.4}",
                times[5]
            );
            if let Some(dir) = std::env::var_os("TAIZEN_VISUALS") {
                for (name, pixels) in [("gpu", &hardware), ("cpu", &reference)] {
                    let file = std::fs::File::create(
                        Path::new(&dir).join(format!("{scene}-{name}-{scale}-{fog}.png")),
                    )
                    .map_err(|e| e.to_string())?;
                    command::encode(file, size.map(|x| x as u32), pixels)?;
                }
            }
            let tolerance = if matches!(scene, "rain" | "snow") {
                4.
            } else {
                2.
            };
            assert!(delta < tolerance, "{scene} mean channel error {delta}");
        }
        let limit = gpu.device.limits().max_texture_dimension_2d;
        s.settings.taizen.resolution = 0;
        s.fit_window(egui::vec2(1920., 1080.), limit);
        assert!(s.update);
        s.prepare_surface(&gpu);
        assert_eq!(s.gpu_pixels(&gpu)?.0, [1906, 1080]);
        assert!(!s.update);
        s.peer = Some(boot(
            s.game.assets().clone(),
            Language::Japanese,
            Saves::default(),
            None,
            None,
            true,
        )?);
        s.update = true;
        s.prepare_surface(&gpu);
        assert!(s.surface.is_some() && s.gpu[1].is_some());
        assert_eq!(s.gpu_pixels(&gpu)?.0, [1920, 544]);
        s.peer = None;
        s.settings.taizen.resolution = 8;
        s.update = true;
        s.prepare_surface(&gpu);
        assert!(s.gpu[1].is_none());
        assert_eq!(s.gpu_pixels(&gpu)?.0, [3840, 2176]);
        Ok(())
    }
}
