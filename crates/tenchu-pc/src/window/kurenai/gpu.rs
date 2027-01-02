#[path = "edges.rs"]
mod edges;
use edges::Plane;
#[path = "paint.rs"]
mod paint;
#[path = "water.rs"]
mod water;
pub(super) use water::{water_material, water_time};
#[path = "occlusion.rs"]
mod occlusion;
pub(super) use occlusion::Casters;
#[path = "coating.rs"]
mod coating;
pub(super) use coating::{Coating, coats};
#[path = "weather_surface.rs"]
mod weather_surface;
use super::geometry::{Mesh, Vertex};
use crate::renderer::post::{self, kurenai::Effects};
use std::ops::Range;
use tenchu_assets::{Result, pixels::Image};
pub(super) use weather_surface::WeatherSurface;
use wgpu::{self as w, util::DeviceExt};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Opaque,
    Surface,
    Alpha,
    Add,
    Brighten,
    Subtract,
    Weapon,
    RigidOpaque,
    RigidRgb,
    SkinAlpha,
    SkinOpaque,
    Fringe,
    FrameAlpha,
    FrameAdd,
    FrameBrighten,
    FrameSubtract,
    RgbOpaque,
    RgbAlpha,
    RgbAdd,
    WaterMask,
    CamouflageMask,
    Weather,
    Sparks,
    Wound,
    Effect,
    EffectAdd,
    EffectSubtract,
    EffectAlphaRange,
    EffectExtrapolate,
    EffectExcess,
    VolumeAdd,
    VolumeSubtract,
    Line,
    LineAlpha,
    LineAdd,
    LineSubtract,
    LineAlphaRange,
    LineExtrapolate,
    LineExcess,
    Overlay,
    Flat,
    DepthOverlay,
    Glow,
    Darken,
    Mask,
    Masked,
    ResultMask,
    ResultText,
    TextureCopy,
    TextureAdd,
    WeaponCopy,
    WeaponBrighten,
    Clouds,
    Ripples,
    Shadow,
    Fog,
    Present,
    WaterComposite,
    Camouflage,
    ScreenEffect,
    Copy,
    Reduce,
    Capture,
    NearFocus,
    FarFocus,
    FarDefocus,
    NearDefocus,
}

impl Mode {
    fn blend(self) -> Option<w::BlendState> {
        use w::{BlendComponent as C, BlendFactor as F, BlendOperation as Op};
        let (src_factor, dst_factor, operation) = match self {
            Self::Opaque
            | Self::Surface
            | Self::SkinOpaque
            | Self::RigidOpaque
            | Self::RigidRgb
            | Self::RgbOpaque
            | Self::WaterMask
            | Self::CamouflageMask
            | Self::Camouflage
            | Self::Ripples
            | Self::WaterComposite
            | Self::TextureCopy
            | Self::WeaponCopy
            | Self::Clouds
            | Self::Flat
            | Self::Mask
            | Self::Present
            | Self::ResultMask
            | Self::Line
            | Self::ScreenEffect
            | Self::Copy
            | Self::Reduce
            | Self::Capture
            | Self::NearFocus
            | Self::FarFocus => {
                return None;
            }
            Self::Sparks => (F::SrcAlpha, F::One, Op::Add),
            Self::Masked => (F::DstAlpha, F::OneMinusDstAlpha, Op::Add),
            Self::EffectExtrapolate | Self::LineExtrapolate => (F::One, F::SrcAlpha, Op::Subtract),
            Self::EffectExcess
            | Self::LineExcess
            | Self::VolumeAdd
            | Self::TextureAdd
            | Self::Add
            | Self::FrameAdd
            | Self::RgbAdd
            | Self::Glow
            | Self::EffectAdd
            | Self::LineAdd => (F::One, F::One, Op::Add),
            Self::Brighten | Self::FrameBrighten | Self::WeaponBrighten => {
                (F::Dst, F::SrcAlpha, Op::Add)
            }
            Self::VolumeSubtract
            | Self::Subtract
            | Self::FrameSubtract
            | Self::Darken
            | Self::EffectSubtract
            | Self::LineSubtract => (F::One, F::One, Op::ReverseSubtract),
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

#[derive(Clone, Copy, Default)]
pub(super) struct ScreenEffect<'a> {
    pub flames: post::kurenai::Flames<'a>,
    pub post: Option<(crate::settings::Post, f32)>,
    pub time: Option<FrameTime>,
    pub blur: [u8; 4],
    pub effects: u8,
    pub negate: bool,
    pub zoom_alpha: u8,
    pub focus: [Option<Focus>; 2],
    pub defocus: [f32; 4],
}

#[derive(Clone, Copy)]
pub(super) struct Focus {
    pub depth: f32,
    pub level: usize,
}

// Keep the host clip matrix first. Ordinary SMP strips additionally use
// the four raw GS projection columns before conversion to viewport space.
pub(super) type Uniforms = [[f32; 4]; 18];

pub(super) const SCREEN: Uniforms = {
    let mut view = [[0.; 4]; 18];
    view[6][0] = 1.;
    view
};

pub(super) struct Surface {
    pub batches: Range<usize>,
    pub lines: Range<u32>,
}

#[derive(Clone, Copy)]
pub(super) enum Capture {
    Framebuffer,
    Distortion,
    Camouflage,
}

impl Capture {
    pub fn size(self) -> [u32; 2] {
        match self {
            Self::Framebuffer => [512, 224],
            Self::Distortion => [256, 224],
            Self::Camouflage => [256, 256],
        }
    }
}

pub(super) struct DrawLists<'a> {
    pub mesh: &'a Mesh,
    pub actors: Range<usize>,
    pub camouflage: &'a [Range<usize>],
    pub sprites: Range<usize>,
    pub captures: &'a [(usize, Capture)],
    pub mist: Option<&'a WeatherSurface>,
    pub blades: Option<&'a WeatherSurface>,
}

pub(super) struct Water<'a> {
    pub mesh: &'a Mesh,
    pub rows: &'a Mesh,
    pub surfaces: &'a [Surface],
    pub size: [u32; 2],
}

impl Water<'_> {
    pub const STAGE: [u32; 2] = [128, 112];
    pub const MONZEN: [u32; 2] = [256, 224];
}

pub(super) struct Frame<'a> {
    pub lists: Option<DrawLists<'a>>,
    pub water: Option<Water<'a>>,
    pub materials: Option<&'a super::materials::Materials>,
    pub effect: ScreenEffect<'a>,
    pub target: &'a w::Texture,
    pub view: &'a Uniforms,
    pub rect: [f32; 4],
    pub clear: bool,
}

pub(super) struct ImageTarget {
    pub(super) texture: w::Texture,
    view: w::TextureView,
    image: w::BindGroup,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FrameLayout {
    Single(usize),
    Split(crate::settings::KurenaiSplit),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct FrameTime {
    pub aspect: super::Aspect,
    pub episode: i16,
    pub layout: FrameLayout,
    pub tick: u32,
}

struct History {
    images: [ImageTarget; 2],
    time: Option<FrameTime>,
    continuous: bool,
}

impl History {
    fn advance(&mut self, time: Option<FrameTime>) {
        if self.time != time {
            self.continuous = self.time.is_some_and(|last| {
                Some(FrameTime {
                    tick: last.tick.wrapping_add(1),
                    ..last
                }) == time
            });
            self.images.swap(0, 1);
            self.time = time;
        }
    }
}

struct Targets {
    grade: Option<(Effects, ImageTarget)>,
    edges: Option<edges::Buffers>,
    history: Option<History>,
    size: w::Extent3d,
    depth: w::TextureView,
    read_z: w::BindGroup,
    accumulation: w::TextureView,
    mask: w::BindGroup,
    screen: Option<ImageTarget>,
    water: Option<ImageTarget>,
    captures: [Option<ImageTarget>; 3],
    scratch: Option<ImageTarget>,
    reduced: [Option<ImageTarget>; 3],
}

pub(crate) struct Profile {
    pub timer: Option<crate::renderer::timing::Timer>,
    pub submit_ms: f32,
    pub split: bool,
}

impl Profile {
    fn new(gpu: &Gpu, timestamps: bool) -> Self {
        Self {
            timer: timestamps
                .then(|| crate::renderer::timing::Timer::whole_frame(&gpu.device, &gpu.queue))
                .flatten(),
            submit_ms: 0.,
            split: false,
        }
    }
}

#[derive(Clone)]
struct Material {
    binding: w::BindGroup,
    height: Option<w::BindGroup>,
    mipped: bool,
}

type Pipelines = [w::RenderPipeline; Mode::NearDefocus as usize + 1];

pub(crate) struct Gpu {
    pub profile: Option<Profile>,
    pub device: w::Device,
    pub queue: w::Queue,
    pub format: w::TextureFormat,
    pub(in crate::window::kurenai) post_backend: Option<w::Backend>,
    gl: bool,
    camera: w::Buffer,
    global: w::BindGroup,
    clamped: w::BindGroup,
    images: w::BindGroupLayout,
    textures: Vec<Material>,
    pub(super) font: Option<usize>,
    paint: Option<paint::Cache>,
    // Each row has repeat and clamp bindings. Trilinear, then 2x..16x.
    filters: [[w::BindGroup; 2]; 5],
    pub(super) filtering: u16,
    pub(super) mipmaps: bool,
    pub(super) relief_maps: bool,
    pub(super) use_relief: bool,
    waves: Option<water::Waves>,
    use_water: bool,
    pipelines: Pipelines,
    edges: edges::Selection,
    targets: Option<Targets>,
}

// Some GLES drivers produce zero instead of the screen-linear color
// along the clipped edge of a triangle. Use the ordinary perspective
// varying and cancel its W correction on these backends.
fn stage_shader(gl: bool) -> String {
    let src = include_str!("stage.wgsl");
    let stage = if gl {
        src.replace("@interpolate(linear) color:", "color:")
    } else {
        src.to_owned()
    };
    format!("const WEIGHT_COLOR = {gl};\n{stage}")
}

impl Gpu {
    pub async fn new(adapter: &w::Adapter, format: w::TextureFormat) -> Result<Self> {
        let (device, queue) = adapter
            .request_device(
                &w::DeviceDescriptor {
                    label: Some("Kurenai"),
                    required_features: adapter.features()
                        & (crate::renderer::timing::FEATURES
                            | w::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES),
                    // Use the shared GL limits so array_layers pads groups
                    // of six faces, which wgpu otherwise treats as cubes.
                    required_limits: if adapter.get_info().backend == w::Backend::Gl {
                        crate::renderer::device_limits(adapter)
                    } else {
                        w::Limits::downlevel_defaults().using_resolution(adapter.limits())
                    },
                    ..Default::default()
                },
                None,
            )
            .await
            .map_err(|e| e.to_string())?;
        let camera = device.create_buffer(&w::BufferDescriptor {
            label: Some("Kurenai camera"),
            size: size_of::<Uniforms>() as u64 + 5 * 16,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let anisotropy = adapter
            .get_downlevel_capabilities()
            .flags
            .contains(w::DownlevelFlags::ANISOTROPIC_FILTERING);
        let sampler = |address, level: u16| {
            device.create_sampler(&w::SamplerDescriptor {
                address_mode_u: address,
                address_mode_v: address,
                mag_filter: w::FilterMode::Linear,
                min_filter: w::FilterMode::Linear,
                mipmap_filter: if level >= 2 {
                    w::FilterMode::Linear
                } else {
                    w::FilterMode::Nearest
                },
                lod_max_clamp: if level >= 2 { 32. } else { 0. },
                anisotropy_clamp: if anisotropy {
                    1 << level.saturating_sub(2)
                } else {
                    1
                },
                ..Default::default()
            })
        };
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
        let camera_binding = |sampler: w::Sampler| {
            device.create_bind_group(&w::BindGroupDescriptor {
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
            })
        };
        let bindings = |level| {
            [w::AddressMode::Repeat, w::AddressMode::ClampToEdge]
                .map(|mode| camera_binding(sampler(mode, level)))
        };
        let [global, clamped] = bindings(0);
        let filters = std::array::from_fn(|i| bindings(i as u16 + 2));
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
        let gl = adapter.get_info().backend == w::Backend::Gl;
        let pipelines = Self::pipelines(&device, format, &globals, &images, gl, None);
        let edges = edges::Selection::new(adapter, device.features(), format, globals);
        let mut gpu = Self {
            profile: None,
            post_backend: post::supported(adapter).then(|| adapter.get_info().backend),
            gl,
            device,
            queue,
            format,
            camera,
            global,
            clamped,
            filters,
            filtering: 0,
            mipmaps: false,
            relief_maps: false,
            use_relief: false,
            waves: None,
            use_water: false,
            paint: None,
            images,
            textures: Vec::new(),
            font: None,
            pipelines,
            edges,
            targets: None,
        };
        gpu.upload(&[Image {
            size: [1, 1],
            rgba: vec![255; 4],
        }]);
        Ok(gpu)
    }

    fn pipelines(
        device: &w::Device,
        format: w::TextureFormat,
        globals: &w::BindGroupLayout,
        images: &w::BindGroupLayout,
        gl: bool,
        sampled: Option<(u32, &Pipelines, &w::BindGroupLayout)>,
    ) -> Pipelines {
        let samples = sampled.map_or(1, |(n, _, _)| n);
        let shader = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Kurenai stage"),
            source: w::ShaderSource::Wgsl(
                [
                    tenchu_rfd::gpu::MAGNIFY,
                    tenchu_rfd::gpu::RELIEF,
                    &stage_shader(gl),
                    tenchu_assets::BLOOD_SHADER,
                    include_str!("model_blood.wgsl"),
                    if sampled.is_some() {
                        include_str!("edges.wgsl")
                    } else {
                        ""
                    },
                ]
                .concat()
                .into(),
            ),
        });
        let layout = device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
            label: Some("Kurenai pipeline layout"),
            bind_group_layouts: &[globals, images],
            push_constant_ranges: &[],
        });
        let feedback = device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
            label: Some("Kurenai screen feedback"),
            bind_group_layouts: &[globals, images, images],
            push_constant_ranges: &[],
        });
        let coverage = sampled.map(|(_, _, mask)| {
            device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
                label: Some("Kurenai multisampled mask composite"),
                bind_group_layouts: &[globals, images, mask],
                push_constant_ranges: &[],
            })
        });
        // Depth32Float also accepts non-filtering float loads. This allows
        // texelFetch on GL without relying on depth sampler comparisons.
        let z_layout = device.create_bind_group_layout(&w::BindGroupLayoutDescriptor {
            label: Some("Kurenai depth read"),
            entries: &[w::BindGroupLayoutEntry {
                binding: u32::from(sampled.is_some()),
                visibility: w::ShaderStages::FRAGMENT,
                count: None,
                ty: w::BindingType::Texture {
                    sample_type: w::TextureSampleType::Float { filterable: false },
                    view_dimension: w::TextureViewDimension::D2,
                    multisampled: sampled.is_some(),
                },
            }],
        });
        let fog = device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
            label: Some("Kurenai scene depth fog"),
            bind_group_layouts: &[globals, &z_layout],
            push_constant_ranges: &[],
        });
        let modes = [
            Mode::Opaque,
            Mode::Surface,
            Mode::Alpha,
            Mode::Add,
            Mode::Brighten,
            Mode::Subtract,
            Mode::Weapon,
            Mode::RigidOpaque,
            Mode::RigidRgb,
            Mode::SkinAlpha,
            Mode::SkinOpaque,
            Mode::Fringe,
            Mode::FrameAlpha,
            Mode::FrameAdd,
            Mode::FrameBrighten,
            Mode::FrameSubtract,
            Mode::RgbOpaque,
            Mode::RgbAlpha,
            Mode::RgbAdd,
            Mode::WaterMask,
            Mode::CamouflageMask,
            Mode::Weather,
            Mode::Sparks,
            Mode::Wound,
            Mode::Effect,
            Mode::EffectAdd,
            Mode::EffectSubtract,
            Mode::EffectAlphaRange,
            Mode::EffectExtrapolate,
            Mode::EffectExcess,
            Mode::VolumeAdd,
            Mode::VolumeSubtract,
            Mode::Line,
            Mode::LineAlpha,
            Mode::LineAdd,
            Mode::LineSubtract,
            Mode::LineAlphaRange,
            Mode::LineExtrapolate,
            Mode::LineExcess,
            Mode::Overlay,
            Mode::Flat,
            Mode::DepthOverlay,
            Mode::Glow,
            Mode::Darken,
            Mode::Mask,
            Mode::Masked,
            Mode::ResultMask,
            Mode::ResultText,
            Mode::TextureCopy,
            Mode::TextureAdd,
            Mode::WeaponCopy,
            Mode::WeaponBrighten,
            Mode::Clouds,
            Mode::Ripples,
            Mode::Shadow,
            Mode::Fog,
            Mode::Present,
            Mode::WaterComposite,
            Mode::Camouflage,
            Mode::ScreenEffect,
            Mode::Copy,
            Mode::Reduce,
            Mode::Capture,
            Mode::NearFocus,
            Mode::FarFocus,
            Mode::FarDefocus,
            Mode::NearDefocus,
        ];
        modes.map(|mode| {
            let overlay = mode as usize >= Mode::Overlay as usize;
            let projected = !overlay && mode as usize >= Mode::Effect as usize;
            let rgb = matches!(
                mode,
                Mode::RgbOpaque | Mode::RgbAlpha | Mode::RgbAdd | Mode::RigidRgb
            );
            let skin = matches!(
                mode,
                Mode::SkinOpaque | Mode::SkinAlpha | Mode::Fringe | Mode::CamouflageMask
            );
            let framebuffer = matches!(
                mode,
                Mode::FrameAlpha | Mode::FrameAdd | Mode::FrameBrighten | Mode::FrameSubtract
            );
            let volume = matches!(mode, Mode::VolumeAdd | Mode::VolumeSubtract);
            let texture = matches!(
                mode,
                Mode::TextureCopy
                    | Mode::TextureAdd
                    | Mode::WeaponCopy
                    | Mode::WeaponBrighten
                    | Mode::Clouds
            );
            let offscreen = texture || matches!(mode, Mode::Reduce | Mode::Ripples | Mode::Capture);
            // Reduced captures, atlas updates, frame history and final
            // presentation never use the multisampled scene attachments.
            if let Some((_, base, _)) = sampled
                && (offscreen || matches!(mode, Mode::ScreenEffect | Mode::Present | Mode::Copy))
            {
                return base[mode as usize].clone();
            }
            let covered = sampled.is_some()
                && matches!(mode, Mode::WaterComposite | Mode::Camouflage | Mode::Shadow);
            let feedback_texture = matches!(
                mode,
                Mode::Surface
                    | Mode::ScreenEffect
                    | Mode::WaterComposite
                    | Mode::Ripples
                    | Mode::Camouflage
            );
            let full = mode as usize >= Mode::Shadow as usize;
            let vertex = if mode == Mode::Surface {
                "surface_vertex"
            } else if matches!(mode, Mode::FarDefocus | Mode::NearDefocus) {
                "defocus_band"
            } else if mode == Mode::NearFocus {
                "near_focus"
            } else if mode == Mode::FarFocus {
                "far_focus"
            } else if mode == Mode::Capture {
                "capture_plane"
            } else if mode == Mode::Fog && sampled.is_some() {
                "fog_plane"
            } else if full {
                "full_screen"
            } else if texture || mode == Mode::Ripples {
                "material_sprite"
            } else if mode == Mode::DepthOverlay {
                "depth_overlay"
            } else if mode == Mode::Wound {
                "wound_vertex"
            } else if mode == Mode::ResultMask {
                "result_mask"
            } else if overlay {
                "screen"
            } else if projected {
                "projected"
            } else {
                "world"
            };
            let fragment = match mode {
                Mode::Surface => "surface_detail",
                Mode::TextureCopy => "material_copy",
                Mode::TextureAdd => "material_add",
                Mode::WeaponCopy => "main",
                Mode::Clouds => "compose_clouds",
                Mode::WaterMask => "water_mask",
                Mode::CamouflageMask => "camouflage_mask",
                Mode::Camouflage if covered => "camouflage_ms",
                Mode::WaterComposite if covered => "water_composite_ms",
                Mode::Shadow if covered => "shadow_ms",
                Mode::Camouflage => "camouflage",
                Mode::Ripples => "ripples",
                Mode::WaterComposite => "water_composite",
                Mode::Shadow => "shadow",
                Mode::Fog if sampled.is_some() => "fog_ms",
                Mode::Fog => "fog",
                Mode::Present => "opaque_output",
                Mode::Weather | Mode::Sparks => "weather",
                Mode::Wound => "wound",
                Mode::ScreenEffect => "screen_effect",
                Mode::Copy => "copy_frame",
                Mode::Reduce => "reduce_frame",
                Mode::Capture => "capture_frame",
                Mode::NearFocus | Mode::FarFocus => "apply_focus",
                Mode::FarDefocus | Mode::NearDefocus => "defocus_shift",
                Mode::Fringe => "fringe",
                Mode::Add | Mode::FrameAdd | Mode::EffectAdd | Mode::LineAdd => "add",
                Mode::Subtract
                | Mode::FrameSubtract
                | Mode::EffectSubtract
                | Mode::LineSubtract => "subtract",
                Mode::RgbAdd => "rgb_add",
                Mode::EffectAlphaRange | Mode::LineAlphaRange => "alpha_range",
                Mode::EffectExtrapolate | Mode::LineExtrapolate => "extrapolate",
                Mode::EffectExcess | Mode::LineExcess => "excess",
                Mode::Glow => "ui_add",
                Mode::Darken => "ui_subtract",
                Mode::Brighten | Mode::FrameBrighten | Mode::WeaponBrighten => "brighten",
                _ if rgb => "rgb_only",
                _ if overlay => "ui",
                _ => "main",
            };
            // FBA=1 leaves the high alpha bit set after each passing
            // score draw. The remaining overlay never reads its low bits.
            let mask = if mode == Mode::ResultMask {
                w::ColorWrites::empty()
            } else if matches!(mode, Mode::Mask | Mode::Present) {
                w::ColorWrites::ALPHA
            } else if rgb
                || matches!(
                    mode,
                    Mode::TextureAdd | Mode::ResultText | Mode::Fringe | Mode::Fog | Mode::Wound
                )
            {
                w::ColorWrites::COLOR
            } else {
                w::ColorWrites::ALL
            };
            let attributes =
                w::vertex_attr_array![0=>Float32x4,1=>Float32x2,2=>Float32x4,3=>Float32];
            let buffers = [w::VertexBufferLayout {
                array_stride: size_of::<Vertex>() as u64,
                step_mode: w::VertexStepMode::Vertex,
                attributes: &attributes,
            }];
            device.create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some("Kurenai textured triangles"),
                layout: match mode {
                    Mode::Present => None,
                    Mode::Fog => Some(&fog),
                    _ if covered => coverage.as_ref(),
                    _ if feedback_texture => Some(&feedback),
                    _ => Some(&layout),
                },
                vertex: w::VertexState {
                    module: &shader,
                    entry_point: Some(vertex),
                    buffers: if full { &[] } else { &buffers },
                    compilation_options: Default::default(),
                },
                fragment: Some(w::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    targets: &[Some(w::ColorTargetState {
                        format: if volume || matches!(mode, Mode::WaterMask | Mode::CamouflageMask)
                        {
                            w::TextureFormat::R8Unorm
                        } else if texture {
                            w::TextureFormat::Rgba8Unorm
                        } else {
                            format
                        },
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
                    cull_mode: matches!(mode, Mode::Weapon | Mode::RigidOpaque | Mode::RigidRgb)
                        .then_some(w::Face::Back),
                    ..Default::default()
                },
                depth_stencil: (!offscreen && mode != Mode::Fog).then_some(w::DepthStencilState {
                    format: w::TextureFormat::Depth32Float,
                    // The score overlay follows the last 3D preview. Reuse
                    // depth for the single bit tested by DATE=DATM=1.
                    depth_write_enabled: matches!(mode, Mode::ResultMask | Mode::DepthOverlay)
                        || !overlay
                            && !projected
                            && !matches!(
                                mode,
                                Mode::Fringe
                                    | Mode::WaterMask
                                    | Mode::Weather
                                    | Mode::Sparks
                                    | Mode::Wound
                            )
                            && !framebuffer
                            && !rgb,
                    depth_compare: if matches!(mode, Mode::ResultText | Mode::Wound) {
                        w::CompareFunction::Equal
                    } else if matches!(mode, Mode::NearFocus | Mode::NearDefocus) {
                        w::CompareFunction::Less
                    } else if matches!(mode, Mode::FarFocus | Mode::FarDefocus | Mode::DepthOverlay)
                    {
                        w::CompareFunction::GreaterEqual
                    } else if overlay {
                        w::CompareFunction::Always
                    } else if volume || skin {
                        w::CompareFunction::GreaterEqual
                    } else {
                        w::CompareFunction::Greater
                    },
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: w::MultisampleState {
                    count: samples,
                    ..Default::default()
                },
                multiview: None,
                cache: None,
            })
        })
    }

    pub fn measure_frame(&mut self, enabled: bool) {
        let timestamps = enabled
            && self
                .device
                .features()
                .contains(crate::renderer::timing::FEATURES);
        if self
            .profile
            .as_ref()
            .is_none_or(|p| p.timer.is_some() != timestamps)
        {
            self.profile = Some(Profile::new(self, timestamps));
        }
        self.profile.as_mut().unwrap().submit_ms = 0.;
    }

    /// Reuse the compiled pipelines and their camera binding. Each draw
    /// writes its own uniforms before submitting, and the two scenes never
    /// draw concurrently. Scene textures and frame history stay independent.
    pub(super) fn benchmark(&self) -> Self {
        Self {
            profile: Some(Profile::new(self, true)),
            device: self.device.clone(),
            queue: self.queue.clone(),
            format: self.format,
            post_backend: self.post_backend,
            gl: self.gl,
            camera: self.camera.clone(),
            global: self.global.clone(),
            clamped: self.clamped.clone(),
            filters: self.filters.clone(),
            filtering: 0,
            mipmaps: false,
            relief_maps: false,
            use_relief: false,
            waves: None,
            use_water: false,
            paint: None,
            images: self.images.clone(),
            textures: vec![self.textures[0].clone()],
            font: None,
            pipelines: self.pipelines.clone(),
            edges: self.edges.clone(),
            targets: None,
        }
    }

    pub fn release_textures(&mut self) {
        self.textures.truncate(1);
        self.font = None;
        self.paint = None;
        self.filtering = 0;
        self.mipmaps = false;
        self.relief_maps = false;
        self.use_relief = false;
    }

    pub fn release_scene(&mut self) {
        self.release_textures();
        if let Some(targets) = &mut self.targets {
            targets.history = None;
        }
    }

    pub fn upload(&mut self, images: &[Image]) -> usize {
        self.upload_pages(images, false, &[], &[])
    }

    pub fn upload_world(&mut self, images: &[Image], rgb_only: &[bool]) -> usize {
        self.upload_stage(images, rgb_only, &[])
    }

    pub(super) fn upload_stage(
        &mut self,
        images: &[Image],
        rgb_only: &[bool],
        relief: &[bool],
    ) -> usize {
        let base = self.upload_pages(images, self.mipmaps, rgb_only, relief);
        self.paint_world(base, images, rgb_only);
        base
    }

    fn upload_pages(
        &mut self,
        images: &[Image],
        mipmaps: bool,
        rgb_only: &[bool],
        relief: &[bool],
    ) -> usize {
        let base = self.textures.len();
        for (i, image) in images.iter().enumerate() {
            let [width, height] = image.size;
            if width == 0 || height == 0 {
                self.textures.push(self.textures[0].clone());
                continue;
            }
            let (material, _) = self.create_material(
                image,
                mipmaps,
                !rgb_only.get(i).copied().unwrap_or(false),
                relief.get(i).copied().unwrap_or(false),
            );
            self.textures.push(material);
        }
        base
    }

    pub fn upload_material(&mut self, image: &Image) -> (usize, w::Texture) {
        let id = self.textures.len();
        let (material, texture) = self.create_material(image, false, false, false);
        self.textures.push(material);
        (id, texture)
    }

    fn create_material(
        &self,
        image: &Image,
        mipmaps: bool,
        alpha_weighted: bool,
        relief: bool,
    ) -> (Material, w::Texture) {
        let mut data = std::borrow::Cow::Borrowed(image.rgba.as_slice());
        let mut size = image.size;
        let mut levels = 1;
        while mipmaps && size != [1, 1] {
            let start = data.len() - (size[0] * size[1] * 4) as usize;
            let next = tenchu_assets::pixels::reduce_mip(&data[start..], size, alpha_weighted);
            data.to_mut().extend(next);
            size = size.map(|n| (n / 2).max(1));
            levels += 1;
        }
        let (binding, texture) = self.texture_binding(image.size, levels, &data);
        let height = if relief {
            let sizes: Vec<_> = (0..=image.size[0].max(image.size[1]).ilog2())
                .map(|l| image.size.map(|d| (d >> l).max(1)))
                .collect();
            let maps = tenchu_assets::relief::mips(image.size, &image.rgba, None, &sizes);
            (!maps.is_empty()).then(|| {
                self.texture_binding(image.size, sizes.len() as u32, &maps.concat())
                    .0
            })
        } else {
            None
        };
        (
            Material {
                binding,
                height,
                mipped: levels > 1,
            },
            texture,
        )
    }

    fn texture_binding(
        &self,
        [width, height]: [u32; 2],
        levels: u32,
        data: &[u8],
    ) -> (w::BindGroup, w::Texture) {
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
                mip_level_count: levels,
                sample_count: 1,
                format: w::TextureFormat::Rgba8Unorm,
                usage: w::TextureUsages::TEXTURE_BINDING | w::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            w::util::TextureDataOrder::LayerMajor,
            data,
        );
        let view = texture.create_view(&Default::default());
        let binding = self.device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Kurenai material"),
            layout: &self.images,
            entries: &[w::BindGroupEntry {
                binding: 0,
                resource: w::BindingResource::TextureView(&view),
            }],
        });
        (binding, texture)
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
        view: &Uniforms,
        rect: [f32; 4],
        clear: bool,
        draw: impl FnOnce(&Self, &mut w::RenderPass<'_>),
    ) {
        self.layers(
            Frame {
                materials: None,
                lists: None,
                water: None,
                effect: ScreenEffect::default(),
                target,
                view,
                rect,
                clear,
            },
            None,
            draw,
            |_, _, _, _| {},
            |_, _| {},
        );
    }

    fn depth_binding(
        device: &w::Device,
        pipelines: &Pipelines,
        depth: &w::TextureView,
        sampled: bool,
    ) -> w::BindGroup {
        device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Kurenai completed scene depth"),
            layout: &pipelines[Mode::Fog as usize].get_bind_group_layout(1),
            entries: &[w::BindGroupEntry {
                binding: u32::from(sampled),
                resource: w::BindingResource::TextureView(depth),
            }],
        })
    }

    fn targets(&self, size: w::Extent3d) -> Targets {
        let image = |label, format, usage| {
            self.device
                .create_texture(&w::TextureDescriptor {
                    label: Some(label),
                    size,
                    format,
                    dimension: w::TextureDimension::D2,
                    mip_level_count: 1,
                    sample_count: 1,
                    usage: w::TextureUsages::RENDER_ATTACHMENT | usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let depth = image(
            "Kurenai Z",
            w::TextureFormat::Depth32Float,
            w::TextureUsages::TEXTURE_BINDING,
        );
        let accumulation = image(
            "Kurenai shadow count",
            w::TextureFormat::R8Unorm,
            w::TextureUsages::TEXTURE_BINDING,
        );
        let mask = self.device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Kurenai shadow mask"),
            layout: &self.images,
            entries: &[w::BindGroupEntry {
                binding: 0,
                resource: w::BindingResource::TextureView(&accumulation),
            }],
        });
        Targets {
            grade: None,
            edges: None,
            size,
            read_z: Self::depth_binding(&self.device, &self.pipelines, &depth, false),
            depth,
            accumulation,
            mask,
            history: None,
            screen: None,
            water: None,
            captures: Default::default(),
            scratch: None,
            reduced: Default::default(),
        }
    }

    fn screen_target(&self, size: w::Extent3d) -> ImageTarget {
        self.image_target(size, self.format)
    }

    pub(super) fn material_target(&mut self, [width, height]: [u32; 2]) -> (usize, ImageTarget) {
        let image = self.image_target(
            w::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            w::TextureFormat::Rgba8Unorm,
        );
        let id = self.textures.len();
        self.textures.push(Material {
            binding: image.image.clone(),
            height: None,
            mipped: false,
        });
        (id, image)
    }

    fn image_target(&self, size: w::Extent3d, format: w::TextureFormat) -> ImageTarget {
        let texture = self.device.create_texture(&w::TextureDescriptor {
            label: Some("Kurenai screen effects"),
            size,
            dimension: w::TextureDimension::D2,
            mip_level_count: 1,
            sample_count: 1,
            format,
            usage: w::TextureUsages::RENDER_ATTACHMENT
                | w::TextureUsages::TEXTURE_BINDING
                | w::TextureUsages::COPY_SRC
                | w::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let bind = self.device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Kurenai screen effects"),
            layout: &self.images,
            entries: &[w::BindGroupEntry {
                binding: 0,
                resource: w::BindingResource::TextureView(&view),
            }],
        });
        ImageTarget {
            texture,
            view,
            image: bind,
        }
    }

    pub(super) fn color_pass<'a>(
        &self,
        encoder: &'a mut w::CommandEncoder,
        image: &ImageTarget,
    ) -> w::RenderPass<'a> {
        let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
            label: Some("Kurenai accumulation"),
            color_attachments: &[Some(w::RenderPassColorAttachment {
                view: &image.view,
                resolve_target: None,
                ops: w::Operations {
                    load: w::LoadOp::Clear(w::Color::BLACK),
                    store: w::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_bind_group(0, &self.global, &[]);
        pass
    }

    fn pass<'a>(
        &self,
        encoder: &'a mut w::CommandEncoder,
        frame: &Frame,
        plane: Plane<'_>,
        color_load: w::LoadOp<w::Color>,
        depth_ops: impl Into<Option<w::Operations<f32>>>,
    ) -> w::RenderPass<'a> {
        let (view, resolve_target, depth) = self.targets.as_ref().unwrap().planes(plane);
        let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
            label: Some("Kurenai"),
            color_attachments: &[Some(w::RenderPassColorAttachment {
                view,
                resolve_target,
                ops: w::Operations {
                    load: color_load,
                    store: w::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: depth_ops.into().map(|depth_ops| {
                w::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(depth_ops),
                    stencil_ops: None,
                }
            }),
            ..Default::default()
        });
        let [x, y, width, height] = frame.rect;
        pass.set_viewport(x, y, width, height, 0., 1.);
        pass.set_scissor_rect(
            x as u32,
            y as u32,
            (x + width).ceil().min(frame.target.width() as f32) as u32 - x as u32,
            (y + height).ceil().min(frame.target.height() as f32) as u32 - y as u32,
        );
        pass.set_bind_group(0, &self.global, &[]);
        pass
    }

    fn fog<'a>(
        &self,
        encoder: &'a mut w::CommandEncoder,
        frame: &Frame,
        color: &w::TextureView,
        preserve: bool,
    ) -> w::RenderPass<'a> {
        let targets = self.targets.as_ref().unwrap();
        // scFogSet is the first packet in priority 0. Use the winning
        // Z for all color contributions including shadows and water.
        let mut haze = self.pass(encoder, frame, Plane::Scene(color), w::LoadOp::Load, None);
        let z = targets
            .edges
            .as_ref()
            .map_or(&targets.read_z, |ms| &ms.read_z);
        haze.set_bind_group(1, z, &[]);
        if frame.view[4][3] > 0. {
            haze.set_pipeline(&self.scene_pipelines()[Mode::Fog as usize]);
            haze.draw(0..3, 0..self.samples());
        }
        if let Some(mist) = frame.lists.as_ref().and_then(|lists| lists.mist) {
            mist.haze(&mut haze, z);
        }
        drop(haze);
        self.pass(
            encoder,
            frame,
            Plane::Scene(color),
            w::LoadOp::Load,
            w::Operations {
                load: w::LoadOp::Load,
                store: if preserve {
                    w::StoreOp::Store
                } else {
                    w::StoreOp::Discard
                },
            },
        )
    }

    fn copy_capture(&self, encoder: &mut w::CommandEncoder, capture: Capture) -> &ImageTarget {
        let targets = self.targets.as_ref().unwrap();
        let screen = targets.screen.as_ref().unwrap();
        let image = targets.captures[capture as usize].as_ref().unwrap();
        let mut copy = self.color_pass(encoder, image);
        copy.set_pipeline(&self.pipelines[Mode::Capture as usize]);
        copy.set_bind_group(1, &screen.image, &[]);
        let i = capture as u32;
        copy.draw(0..3, i..i + 1);
        image
    }

    // Pause the scene pass at the first visible primitive of each
    // framebuffer task. All cells of its distortion grid share one image.
    fn frame_capture<'a>(
        &self,
        encoder: &'a mut w::CommandEncoder,
        frame: &Frame,
        mesh: &Mesh,
        batch: usize,
        capture: Capture,
    ) -> w::RenderPass<'a> {
        let screen = self.targets.as_ref().unwrap().screen.as_ref().unwrap();
        let image = self.copy_capture(encoder, capture);
        let mut pass = self.pass(
            encoder,
            frame,
            Plane::Scene(&screen.view),
            w::LoadOp::Load,
            w::Operations {
                load: w::LoadOp::Load,
                store: w::StoreOp::Store,
            },
        );
        let batch = &mesh.batches[batch];
        mesh.bind(&mut pass);
        pass.set_bind_group(0, &self.clamped, &[]);
        pass.set_bind_group(1, &image.image, &[]);
        Self::primitive(&mut pass, self.scene_pipelines(), batch);
        pass.set_bind_group(0, &self.global, &[]);
        pass
    }

    // The shadow-count plane is free before and after shadow rendering.
    // Keep the GS destination alpha separately for both masked passes.
    fn frame_mask(
        &self,
        encoder: &mut w::CommandEncoder,
        frame: &Frame,
        mesh: &Mesh,
        range: Range<usize>,
        mode: Mode,
    ) {
        let depth = w::Operations {
            load: w::LoadOp::Load,
            store: w::StoreOp::Store,
        };
        let mut mask = self.pass(
            encoder,
            frame,
            Plane::Mask,
            w::LoadOp::Clear(w::Color::TRANSPARENT),
            depth,
        );
        mesh.bind(&mut mask);
        mask.set_pipeline(&self.scene_pipelines()[mode as usize]);
        for batch in &mesh.batches[range] {
            mask.set_bind_group(
                0,
                if batch.clamp {
                    &self.clamped
                } else {
                    &self.global
                },
                &[],
            );
            mask.set_bind_group(1, &self.material(batch.image).binding, &[]);
            mask.draw_indexed(batch.indices.clone(), 0, 0..1);
        }
    }

    fn camouflage<'a>(
        &self,
        encoder: &'a mut w::CommandEncoder,
        frame: &Frame,
        mesh: &Mesh,
        range: Range<usize>,
    ) -> w::RenderPass<'a> {
        let targets = self.targets.as_ref().unwrap();
        let screen = targets.screen.as_ref().unwrap();
        self.frame_mask(encoder, frame, mesh, range, Mode::CamouflageMask);
        let image = self.copy_capture(encoder, Capture::Camouflage);
        let mut pass = self.pass(
            encoder,
            frame,
            Plane::Scene(&screen.view),
            w::LoadOp::Load,
            w::Operations {
                load: w::LoadOp::Load,
                store: w::StoreOp::Store,
            },
        );
        pass.set_pipeline(&self.scene_pipelines()[Mode::Camouflage as usize]);
        pass.set_bind_group(1, &image.image, &[]);
        pass.set_bind_group(2, targets.coverage(), &[]);
        pass.draw(0..3, 0..1);
        mesh.bind(&mut pass);
        pass
    }

    fn frame_water<'a>(
        &self,
        encoder: &'a mut w::CommandEncoder,
        frame: &Frame,
        water: &Water,
        surface: &Surface,
    ) -> w::RenderPass<'a> {
        let targets = self.targets.as_ref().unwrap();
        let screen = targets.screen.as_ref().unwrap();
        let ripples = targets.water.as_ref().unwrap();
        let depth = w::Operations {
            load: w::LoadOp::Load,
            store: w::StoreOp::Store,
        };
        self.frame_mask(
            encoder,
            frame,
            water.mesh,
            surface.batches.clone(),
            Mode::WaterMask,
        );
        let mut model = self.pass(
            encoder,
            frame,
            Plane::Scene(&screen.view),
            w::LoadOp::Load,
            depth,
        );
        water.mesh.bind(&mut model);
        self.batch(&mut model, water.mesh, surface.batches.clone());
        drop(model);

        // Both the initial downsample and its jittered line replacement
        // use TEST AREF=128 against the framebuffer texture.
        let mut lines = self.color_pass(encoder, ripples);
        water.rows.bind(&mut lines);
        lines.set_pipeline(&self.scene_pipelines()[Mode::Ripples as usize]);
        lines.set_bind_group(1, &screen.image, &[]);
        lines.set_bind_group(2, &targets.mask, &[]);
        lines.draw_indexed(surface.lines.clone(), 0, 0..1);
        drop(lines);
        let mut composite = self.pass(
            encoder,
            frame,
            Plane::Scene(&screen.view),
            w::LoadOp::Load,
            depth,
        );
        composite.set_pipeline(&self.scene_pipelines()[Mode::WaterComposite as usize]);
        composite.set_bind_group(1, &ripples.image, &[]);
        composite.set_bind_group(2, targets.coverage(), &[]);
        composite.draw(0..3, 0..1);
        composite
    }

    fn defocus(
        &self,
        encoder: &mut w::CommandEncoder,
        frame: &Frame,
        screen: &ImageTarget,
        scratch: &ImageTarget,
    ) {
        let [x, y, width, height] = frame.rect;
        let origin = w::Origin3d {
            x: x as u32,
            y: y as u32,
            z: 0,
        };
        let size = w::Extent3d {
            width: (x + width).ceil().min(screen.texture.width() as f32) as u32 - origin.x,
            height: (y + height).ceil().min(screen.texture.height() as f32) as u32 - origin.y,
            depth_or_array_layers: 1,
        };
        for (band, z) in frame.effect.defocus.iter().enumerate() {
            if *z == 0. {
                continue;
            }
            let mode = if band == 3 {
                Mode::NearDefocus
            } else {
                Mode::FarDefocus
            };
            for shift in 0..2 {
                // Each sprite samples the result of the preceding one.
                let mut from = screen.texture.as_image_copy();
                let mut to = scratch.texture.as_image_copy();
                from.origin = origin;
                to.origin = origin;
                encoder.copy_texture_to_texture(from, to, size);
                let mut pass = self.pass(
                    encoder,
                    frame,
                    Plane::Scene(&screen.view),
                    w::LoadOp::Load,
                    w::Operations {
                        load: w::LoadOp::Load,
                        store: w::StoreOp::Store,
                    },
                );
                pass.set_pipeline(&self.scene_pipelines()[mode as usize]);
                pass.set_bind_group(1, &scratch.image, &[]);
                let i = 2 * band as u32 + shift;
                pass.draw(0..3, i..i + 1);
            }
        }
    }

    fn prepare_post(&mut self, frame: &Frame) -> bool {
        let (Some((settings, exposure)), Some(backend)) = (frame.effect.post, self.post_backend)
        else {
            return false;
        };
        let flames = frame.effect.flames;
        let [_, _, width, height] = frame.rect;
        let size = [width, height].map(|n| n.round().max(1.) as u32);
        let samples = self.samples();
        if self
            .targets
            .as_ref()
            .unwrap()
            .grade
            .as_ref()
            .is_none_or(|(fx, _)| !fx.matches(size, samples, &settings, flames.strength))
        {
            let format = match self.format {
                w::TextureFormat::Bgra8Unorm => self.format,
                _ => w::TextureFormat::Rgba8Unorm,
            };
            let effects = Effects::new(
                &self.device,
                format,
                size,
                samples,
                settings,
                flames.strength,
                backend == w::Backend::Gl,
            );
            let image = self.image_target(
                w::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                format,
            );
            self.targets.as_mut().unwrap().grade = Some((effects, image));
        }
        let (fx, _) = self.targets.as_mut().unwrap().grade.as_mut().unwrap();
        let clip = glam::Mat4::from_cols_array_2d(frame.view.first_chunk().unwrap());
        fx.prepare(&self.queue, frame.rect, clip, settings, exposure, flames);
        true
    }

    pub(super) fn layers<T>(
        &mut self,
        frame: Frame,
        volumes: Option<&Mesh>,
        scene: impl FnOnce(&Self, &mut w::RenderPass<'_>) -> T,
        mut foreground: impl FnMut(&Self, &mut w::RenderPass<'_>, &mut T, usize),
        overlay: impl FnOnce(&Self, &mut w::RenderPass<'_>),
    ) {
        let start = self.profile.as_ref().map(|_| std::time::Instant::now());
        let size = frame.target.size();
        if self
            .targets
            .as_ref()
            .is_none_or(|targets| targets.size != size)
        {
            self.targets = Some(self.targets(size));
        }
        self.prepare_samples();
        let grade = self.prepare_post(&frame);
        let effect = frame.effect;
        let defocus = effect.defocus.iter().any(|&z| z > 0.);
        let focus = defocus || effect.focus.iter().any(Option::is_some);
        let captures = frame
            .lists
            .as_ref()
            .is_some_and(|lists| !lists.captures.is_empty() || !lists.camouflage.is_empty());
        let preserve = frame.water.is_some() || captures || focus || grade;
        let fog = frame.view[4][3] > 0.
            || frame
                .lists
                .as_ref()
                .is_some_and(|lists| lists.mist.is_some());
        let save_z = preserve || fog;
        // Resolve each camera independently before copying to the shared
        // window. Clearing the second scene must preserve the first view.
        let feedback = effect.negate || effect.zoom_alpha != 0 || effect.effects & 1 != 0;
        let filtered = self.samples() > 1 || preserve || effect.time.is_some() || feedback;
        // A single camera without GS feedback can grade the scene straight
        // into the output. Split views need the separate per-camera image.
        let direct = grade
            && !feedback
            && frame.clear
            && frame.rect == [0., 0., size.width as f32, size.height as f32]
            && matches!(
                self.format,
                w::TextureFormat::Rgba8Unorm | w::TextureFormat::Bgra8Unorm
            );
        if effect.time.is_some() && self.targets.as_ref().unwrap().history.is_none() {
            let images = std::array::from_fn(|_| self.screen_target(size));
            self.targets.as_mut().unwrap().history = Some(History {
                images,
                time: None,
                continuous: false,
            });
        }
        if frame.clear
            && let Some(history) = &mut self.targets.as_mut().unwrap().history
        {
            history.advance(effect.time);
        }
        let continuous = self
            .targets
            .as_ref()
            .unwrap()
            .history
            .as_ref()
            .is_some_and(|h| h.continuous);
        if let Some(water) = &frame.water {
            let [width, height] = water.size;
            let size = w::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            };
            if self
                .targets
                .as_ref()
                .unwrap()
                .water
                .as_ref()
                .is_none_or(|image| image.texture.size() != size)
            {
                self.targets.as_mut().unwrap().water = Some(self.screen_target(size));
            }
        }
        if let Some(lists) = &frame.lists {
            let optical = (!lists.camouflage.is_empty()).then_some(Capture::Camouflage);
            for source in lists
                .captures
                .iter()
                .map(|&(_, source)| source)
                .chain(optical)
            {
                if self.targets.as_ref().unwrap().captures[source as usize].is_none() {
                    let [width, height] = source.size();
                    let image = self.screen_target(w::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    });
                    self.targets.as_mut().unwrap().captures[source as usize] = Some(image);
                }
            }
        }
        if filtered {
            if self.targets.as_ref().unwrap().screen.is_none() {
                let screen = self.screen_target(size);
                self.targets.as_mut().unwrap().screen = Some(screen);
            }
            if (defocus || grade && !direct && effect.time.is_none())
                && self.targets.as_ref().unwrap().scratch.is_none()
            {
                let scratch = self.screen_target(size);
                self.targets.as_mut().unwrap().scratch = Some(scratch);
            }
            for plane in effect.focus.iter().flatten() {
                if self.targets.as_ref().unwrap().reduced[plane.level].is_none() {
                    let target = self.screen_target(w::Extent3d {
                        width: 256 >> plane.level,
                        height: 112 >> plane.level,
                        depth_or_array_layers: 1,
                    });
                    self.targets.as_mut().unwrap().reduced[plane.level] = Some(target);
                }
            }
            let parameters = [
                frame.rect,
                [
                    f32::from(effect.zoom_alpha) / 128.,
                    f32::from(effect.negate),
                    effect.focus[0].map_or(0., |p| p.depth),
                    effect.focus[1].map_or(0., |p| p.depth),
                ],
                effect.defocus,
                effect.blur.map(|channel| f32::from(channel) / 128.),
                [
                    f32::from(effect.effects & 1 != 0),
                    f32::from(effect.effects & 2 != 0 || !continuous),
                    f32::from(effect.effects & 4 != 0),
                    f32::from(continuous),
                ],
            ];
            self.queue.write_buffer(
                &self.camera,
                size_of::<Uniforms>() as u64,
                bytemuck::cast_slice(&parameters),
            );
        }
        let targets = self.targets.as_ref().unwrap();
        let mut uniforms = *frame.view;
        // Negative selects the full-size ungraded history in copy_frame.
        uniforms[6][3] = effect
            .post
            .filter(|_| grade)
            .map_or(-1., |(post, _)| f32::from(post.haze) / 100.);
        self.queue
            .write_buffer(&self.camera, 0, bytemuck::cast_slice(&uniforms));
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let split = self.profile.as_ref().is_some_and(|p| p.split);
        let last = !split || !frame.clear;
        if let Some(timer) = self.profile.as_mut().and_then(|p| p.timer.as_mut()) {
            if split && !frame.clear {
                timer.mark(&mut encoder, 2);
            } else {
                timer.begin(&self.device, &mut encoder);
            }
        }
        if let Some(materials) = frame.materials {
            materials.encode(self, &mut encoder);
        }
        let output = frame.target.create_view(&Default::default());
        let screen = targets.screen.as_ref().filter(|_| filtered);
        let color = screen.map_or(&output, |s| &s.view);
        let load = if frame.clear {
            w::LoadOp::Clear(w::Color::BLACK)
        } else {
            w::LoadOp::Load
        };
        let volumes = volumes.filter(|mesh| !mesh.batches.is_empty());
        let mut pass = self.pass(
            &mut encoder,
            &frame,
            Plane::Scene(color),
            if filtered {
                w::LoadOp::Clear(w::Color::BLACK)
            } else {
                load
            },
            w::Operations {
                load: w::LoadOp::Clear(0.),
                store: if volumes.is_some() || save_z {
                    w::StoreOp::Store
                } else {
                    w::StoreOp::Discard
                },
            },
        );
        let mut remaining = scene(self, &mut pass);
        if let Some(mesh) = volumes {
            drop(pass);
            let mut accumulation = self.pass(
                &mut encoder,
                &frame,
                Plane::Mask,
                w::LoadOp::Clear(w::Color::TRANSPARENT),
                w::Operations {
                    load: w::LoadOp::Load,
                    store: w::StoreOp::Store,
                },
            );
            mesh.bind(&mut accumulation);
            self.batch(&mut accumulation, mesh, 0..mesh.batches.len());
            drop(accumulation);
            pass = self.pass(
                &mut encoder,
                &frame,
                Plane::Scene(color),
                w::LoadOp::Load,
                w::Operations {
                    load: w::LoadOp::Load,
                    store: if save_z {
                        w::StoreOp::Store
                    } else {
                        w::StoreOp::Discard
                    },
                },
            );
            pass.set_pipeline(&self.scene_pipelines()[Mode::Shadow as usize]);
            pass.set_bind_group(1, &targets.mask, &[]);
            if targets.edges.is_some() {
                pass.set_bind_group(2, targets.coverage(), &[]);
            }
            pass.draw(0..3, 0..1);
        }
        if let Some(lists) = &frame.lists {
            let mesh = lists.mesh;
            mesh.bind(&mut pass);
            let mut next = lists.actors.start;
            for actor in lists.camouflage {
                self.actor_batch(&mut pass, mesh, next..actor.start, lists.blades);
                drop(pass);
                pass = self.camouflage(&mut encoder, &frame, mesh, actor.clone());
                next = actor.end;
            }
            self.actor_batch(&mut pass, mesh, next..lists.actors.end, lists.blades);
        }
        // Submit each wet model at its own position in the display list,
        // with the geometry on either side kept in its original order.
        let mut part = 0;
        if let Some(water) = &frame.water {
            for surface in water.surfaces {
                foreground(self, &mut pass, &mut remaining, part);
                drop(pass);
                pass = self.frame_water(&mut encoder, &frame, water, surface);
                part += 1;
            }
        }
        foreground(self, &mut pass, &mut remaining, part);
        // The DMA1 tail enables path 3. Complete every VIF model, including
        // the late backgrounds and their water copies, before GIF sprites
        // can read or change the framebuffer.
        if fog {
            drop(pass);
            pass = self.fog(&mut encoder, &frame, color, preserve);
        }
        if let Some(lists) = &frame.lists {
            let mesh = lists.mesh;
            mesh.bind(&mut pass);
            let mut next = lists.sprites.start;
            for &(batch, source) in lists.captures {
                self.batch(&mut pass, mesh, next..batch);
                drop(pass);
                pass = self.frame_capture(&mut encoder, &frame, mesh, batch, source);
                next = batch + 1;
            }
            self.batch(&mut pass, mesh, next..lists.sprites.end);
        }
        if let Some(screen) = screen {
            drop(pass);
            if defocus {
                self.defocus(
                    &mut encoder,
                    &frame,
                    screen,
                    targets.scratch.as_ref().unwrap(),
                );
            }
            let (view, image) = (&screen.view, &screen.image);
            for (plane, mode) in effect
                .focus
                .into_iter()
                .zip([Mode::NearFocus, Mode::FarFocus])
            {
                let Some(plane) = plane else { continue };
                let reduced = targets.reduced[plane.level].as_ref().unwrap();
                let mut down = self.color_pass(&mut encoder, reduced);
                down.set_pipeline(&self.scene_pipelines()[Mode::Reduce as usize]);
                down.set_bind_group(1, image, &[]);
                down.draw(0..3, 0..1);
                drop(down);
                let mut composite = self.pass(
                    &mut encoder,
                    &frame,
                    Plane::Scene(view),
                    w::LoadOp::Load,
                    w::Operations {
                        load: w::LoadOp::Load,
                        store: w::StoreOp::Store,
                    },
                );
                composite.set_pipeline(&self.scene_pipelines()[mode as usize]);
                composite.set_bind_group(1, &reduced.image, &[]);
                composite.draw(0..3, 0..1);
            }
            if direct {
                let (fx, _) = targets.grade.as_ref().unwrap();
                let (_, _, depth) = targets.planes(Plane::Scene(view));
                fx.draw(&self.device, &mut encoder, view, depth, &output);
                pass = self.pass(
                    &mut encoder,
                    &frame,
                    Plane::Output(&output),
                    w::LoadOp::Load,
                    w::Operations {
                        load: w::LoadOp::Clear(0.),
                        store: w::StoreOp::Discard,
                    },
                );
            } else {
                let history = targets.history.as_ref().filter(|_| effect.time.is_some());
                // Retain the ungraded frame for temporal effects. A paused
                // camera can reuse the scratch image after the last focus pass.
                let captured = history
                    .map(|h| &h.images[0])
                    .or_else(|| targets.scratch.as_ref().filter(|_| grade));
                let keep_z = grade && self.samples() == 1;
                pass = self.pass(
                    &mut encoder,
                    &frame,
                    Plane::Output(captured.map_or(&output, |s| &s.view)),
                    load,
                    w::Operations {
                        load: if keep_z {
                            w::LoadOp::Load
                        } else {
                            w::LoadOp::Clear(0.)
                        },
                        store: if keep_z {
                            w::StoreOp::Store
                        } else {
                            w::StoreOp::Discard
                        },
                    },
                );
                pass.set_pipeline(&self.pipelines[Mode::ScreenEffect as usize]);
                pass.set_bind_group(1, image, &[]);
                pass.set_bind_group(
                    2,
                    history
                        .filter(|h| h.continuous)
                        .map_or(image, |h| &h.images[1].image),
                    &[],
                );
                pass.draw(0..3, 0..1);
                if let Some(input) = captured {
                    drop(pass);
                    let image = if grade {
                        let (fx, graded) = targets.grade.as_ref().unwrap();
                        let (_, _, depth) = targets.planes(Plane::Scene(view));
                        fx.draw(&self.device, &mut encoder, &input.view, depth, &graded.view);
                        graded
                    } else {
                        input
                    };
                    pass = self.pass(
                        &mut encoder,
                        &frame,
                        Plane::Output(&output),
                        load,
                        w::Operations {
                            load: w::LoadOp::Clear(0.),
                            store: w::StoreOp::Discard,
                        },
                    );
                    pass.set_pipeline(&self.pipelines[Mode::Copy as usize]);
                    pass.set_bind_group(1, &image.image, &[]);
                    pass.draw(0..3, 0..1);
                }
            }
        }
        overlay(self, &mut pass);
        // The GS alpha channel is working storage, including the title
        // curtain and ability mist. The display and F9 need opaque RGB
        // only after the last overlay, outside any feedback or history.
        pass.set_pipeline(&self.pipelines[Mode::Present as usize]);
        pass.draw(0..3, 0..1);
        drop(pass);
        if let Some(timer) = self.profile.as_ref().and_then(|p| p.timer.as_ref()) {
            if !last {
                timer.mark(&mut encoder, 1);
            } else {
                if !split {
                    timer.mark(&mut encoder, 1);
                    timer.mark(&mut encoder, 2);
                }
                timer.resolve(&mut encoder);
            }
        }
        self.queue.submit([encoder.finish()]);
        if direct && effect.time.is_some() {
            // Keep the exact ungraded scene for the next GS feedback frame.
            let targets = self.targets.as_mut().unwrap();
            std::mem::swap(
                targets.screen.as_mut().unwrap(),
                &mut targets.history.as_mut().unwrap().images[0],
            );
        }
        if let (Some(profile), Some(start)) = (&mut self.profile, start) {
            if last && let Some(timer) = &mut profile.timer {
                timer.submitted();
            }
            if frame.clear {
                profile.submit_ms = 0.;
            }
            profile.submit_ms += start.elapsed().as_secs_f32() * 1000.;
            if last {
                profile.split = false;
            }
        }
    }

    pub(super) fn draw_sky(&self, pass: &mut w::RenderPass<'_>, sky: &tenchu_rfd::gpu::SkyDrawing) {
        sky.draw(pass);
        pass.set_bind_group(0, &self.global, &[]);
    }

    pub(super) fn batch(&self, pass: &mut w::RenderPass<'_>, mesh: &Mesh, range: Range<usize>) {
        self.draw_batches(pass, mesh, range, self.scene_pipelines(), None, None);
    }

    pub(super) fn actor_batch(
        &self,
        pass: &mut w::RenderPass<'_>,
        mesh: &Mesh,
        range: Range<usize>,
        blades: Option<&WeatherSurface>,
    ) {
        self.draw_batches(pass, mesh, range, self.scene_pipelines(), None, blades);
    }

    pub(super) fn stage_batch(
        &self,
        pass: &mut w::RenderPass<'_>,
        mesh: &Mesh,
        range: Range<usize>,
        weather: Option<&WeatherSurface>,
    ) {
        self.draw_batches(pass, mesh, range, self.scene_pipelines(), weather, None);
    }

    pub(super) fn overlay(&self, pass: &mut w::RenderPass<'_>, mesh: &Mesh, range: Range<usize>) {
        self.draw_batches(pass, mesh, range, &self.pipelines, None, None);
    }

    fn primitive(
        pass: &mut w::RenderPass<'_>,
        pipelines: &Pipelines,
        batch: &super::geometry::Batch,
    ) {
        if !batch.full_alpha {
            pass.set_pipeline(&pipelines[batch.mode as usize]);
            pass.draw_indexed(batch.indices.clone(), 0, 0..1);
            return;
        }
        // A line or triangle can change the destination for the next one.
        // Finish all three passes before starting an overlapping primitive.
        let (step, modes) = if batch.mode == Mode::LineAlpha {
            (
                2,
                [
                    Mode::LineAlphaRange,
                    Mode::LineExtrapolate,
                    Mode::LineExcess,
                ],
            )
        } else {
            debug_assert_eq!(batch.mode, Mode::Effect);
            (
                3,
                [
                    Mode::EffectAlphaRange,
                    Mode::EffectExtrapolate,
                    Mode::EffectExcess,
                ],
            )
        };
        for start in batch.indices.clone().step_by(step as usize) {
            for mode in modes {
                pass.set_pipeline(&pipelines[mode as usize]);
                pass.draw_indexed(start..start + step, 0, 0..1);
            }
        }
    }

    fn draw_batches(
        &self,
        pass: &mut w::RenderPass<'_>,
        mesh: &Mesh,
        range: Range<usize>,
        pipelines: &Pipelines,
        weather: Option<&WeatherSurface>,
        blades: Option<&WeatherSurface>,
    ) {
        let mut bound = (false, false);
        for batch in &mesh.batches[range] {
            let texture = self.material(batch.image);
            let filtered = self.filtering >= 2
                && texture.mipped
                && (batch.mode as usize) < Mode::WaterMask as usize;
            let key = (filtered, batch.clamp);
            if bound != key {
                let binding = if filtered {
                    &self.filters[usize::from(self.filtering - 2)][usize::from(batch.clamp)]
                } else if batch.clamp {
                    &self.clamped
                } else {
                    &self.global
                };
                bound = key;
                pass.set_bind_group(0, binding, &[]);
            }
            pass.set_bind_group(1, &texture.binding, &[]);
            let height = texture.height.as_ref().filter(|_| self.use_relief);
            use super::geometry::Finish;
            if let Some(blades) = blades.filter(|_| batch.finish != Finish::Plain) {
                debug_assert!(batch.mode == Mode::Weapon);
                let index = match batch.finish {
                    Finish::Coated(i) => i,
                    _ => 0,
                };
                blades.bind_blade(pass, index);
                pass.draw_indexed(batch.indices.clone(), 0, 0..1);
            } else if let Some(weather) = weather.filter(|_| batch.mode == Mode::Opaque) {
                pass.set_bind_group(2, height.unwrap_or(&texture.binding), &[]);
                weather.bind(pass, height.is_some());
                pass.draw_indexed(batch.indices.clone(), 0, 0..1);
            } else if self.use_water
                && batch.water != crate::visuals::water::Kind::Off
                && let Some(waves) = &self.waves
            {
                waves.bind(pass, batch.mode);
                pass.draw_indexed(batch.indices.clone(), 0, 0..1);
            } else if batch.mode == Mode::Opaque
                && let Some(height) = height
            {
                pass.set_bind_group(2, height, &[]);
                pass.set_pipeline(&pipelines[Mode::Surface as usize]);
                pass.draw_indexed(batch.indices.clone(), 0, 0..1);
            } else {
                Self::primitive(pass, pipelines, batch);
            }
            if batch.fringe {
                let fringe = if batch.mode == Mode::RigidOpaque {
                    Mode::RigidRgb
                } else {
                    Mode::Fringe
                };
                pass.set_pipeline(&pipelines[fringe as usize]);
                pass.draw_indexed(batch.indices.clone(), 0, 0..1);
            }
        }
        if bound != (false, false) {
            pass.set_bind_group(0, &self.global, &[]);
        }
    }
}
