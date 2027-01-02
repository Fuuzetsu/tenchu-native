//! Optional lighting on the opaque stage pass and mounted blade materials.
//! Allocate no pipelines or depth maps on the original path.
use super::{
    Gpu, Mode, Vertex,
    coating::{Coating, Coatings},
    w,
};
use crate::{renderer::shelter, settings::Weather, visuals::weather::SurfaceWeather};
use glam::Mat4;

pub(in crate::window::kurenai::graphics) struct WeatherSurface {
    shelter: shelter::Shelter,
    coats: Coatings,
    pipelines: Pipelines,
    samples: u32,
    dry: bool,
}

struct Pipelines {
    wet: [w::RenderPipeline; 2],
    dry: [w::RenderPipeline; 2],
    blade: w::RenderPipeline,
    mist: w::RenderPipeline,
}

impl WeatherSurface {
    pub(in crate::window::kurenai::graphics) fn new(gpu: &Gpu, vertices: &[[f32; 3]]) -> Self {
        let gl = gpu.gl;
        let shelter = shelter::Shelter::new(&gpu.device, gl, vertices);
        let coats = Coatings::new(gpu);
        let pipelines = Self::pipelines(gpu, &shelter, &coats);
        Self {
            shelter,
            coats,
            pipelines,
            samples: gpu.samples(),
            dry: false,
        }
    }

    fn pipelines(gpu: &Gpu, cover: &shelter::Shelter, coats: &Coatings) -> Pipelines {
        let gl = gpu.gl;
        let source = shelter::shader(gl, false, "", include_str!("weather_surface.wgsl"));
        let msaa = gpu.samples() > 1;
        let (edges, mist_ms) = if msaa {
            (
                include_str!("edges.wgsl"),
                r#"
@fragment fn mist_ms(in: Output) -> Covered {
    let sample = u32(in.cutoff);
    let depth = textureLoad(scene_z, vec2i(in.clip.xy), i32(sample)).r;
    return Covered(weather_mist(in.uv, depth), 1u << sample);
}"#,
            )
        } else {
            ("", "")
        };
        let shader = gpu.device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Kurenai surface weather"),
            source: w::ShaderSource::Wgsl(
                [
                    tenchu_rfd::gpu::MAGNIFY,
                    tenchu_rfd::gpu::RELIEF,
                    tenchu_assets::BLOOD_SHADER,
                    &super::stage_shader(gpu.gl),
                    &source,
                    edges,
                    mist_ms,
                ]
                .concat()
                .into(),
            ),
        });
        let globals = gpu.pipelines[Mode::Opaque as usize].get_bind_group_layout(0);
        let layout = gpu
            .device
            .create_pipeline_layout(&w::PipelineLayoutDescriptor {
                label: Some("Weather receiver"),
                bind_group_layouts: &[&globals, &gpu.images, &gpu.images, cover.layout()],
                push_constant_ranges: &[],
            });
        let blades = gpu
            .device
            .create_pipeline_layout(&w::PipelineLayoutDescriptor {
                label: Some("Weather and blood on weapons"),
                bind_group_layouts: &[&globals, &gpu.images, &coats.layout, cover.layout()],
                push_constant_ranges: &[],
            });
        let material = |name: &str| {
            let blade = name == "blade";
            gpu.device.create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some(name),
                layout: Some(if blade {&blades} else {&layout}),
                vertex: w::VertexState {
                    module: &shader,
                    entry_point: Some("surface_vertex"),
                    buffers: &[w::VertexBufferLayout {
                        array_stride: size_of::<Vertex>() as u64,
                        step_mode: w::VertexStepMode::Vertex,
                        attributes: &w::vertex_attr_array![0=>Float32x4,1=>Float32x2,2=>Float32x4,3=>Float32],
                    }],
                    compilation_options: Default::default(),
                },
                fragment: Some(w::FragmentState {
                    module: &shader,
                    entry_point: Some(name),
                    targets: &[Some(w::ColorTargetState {
                        format: gpu.format,
                        blend: if blade { Mode::Weapon.blend() } else { None },
                        write_mask: w::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: w::PrimitiveState {
                    cull_mode: blade.then_some(w::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(w::DepthStencilState {
                    format: w::TextureFormat::Depth32Float, depth_write_enabled: true,
                    depth_compare: w::CompareFunction::Greater,
                    stencil: Default::default(), bias: Default::default(),
                }),
                multisample: w::MultisampleState { count: gpu.samples(), ..Default::default() },
                multiview: None,
                cache: None,
            })
        };
        let scene_z = gpu.scene_pipelines()[Mode::Fog as usize].get_bind_group_layout(1);
        // Reuse the shelter at group 3. The depth haze has no relief
        // texture, so group 2 aliases the read-only depth binding.
        let layout = gpu
            .device
            .create_pipeline_layout(&w::PipelineLayoutDescriptor {
                label: Some("Weather haze"),
                bind_group_layouts: &[&globals, &scene_z, &scene_z, cover.layout()],
                push_constant_ranges: &[],
            });
        let mist = gpu
            .device
            .create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some("Weather haze"),
                layout: Some(&layout),
                vertex: w::VertexState {
                    module: &shader,
                    entry_point: Some(if msaa { "fog_plane" } else { "full_screen" }),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(w::FragmentState {
                    module: &shader,
                    entry_point: Some(if msaa { "mist_ms" } else { "mist" }),
                    targets: &[Some(w::ColorTargetState {
                        format: gpu.format,
                        blend: Mode::Fog.blend(),
                        write_mask: w::ColorWrites::COLOR,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: w::MultisampleState {
                    count: gpu.samples(),
                    ..Default::default()
                },
                multiview: None,
                cache: None,
            });
        Pipelines {
            wet: ["weather_plain", "weather_detail"].map(material),
            dry: ["dry_plain", "dry_detail"].map(material),
            blade: material("blade"),
            mist,
        }
    }

    pub(super) fn haze(&self, pass: &mut w::RenderPass<'_>, depth: &w::BindGroup) {
        pass.set_pipeline(&self.pipelines.mist);
        pass.set_bind_group(2, depth, &[]);
        pass.set_bind_group(3, self.shelter.binding(), &[]);
        pass.draw(0..3, 0..self.samples);
    }

    pub(in crate::window::kurenai::graphics) fn prepare(
        &mut self,
        gpu: &Gpu,
        first: Mat4,
        second: Option<Mat4>,
        sample: SurfaceWeather,
        settings: &Weather,
        points: Option<shelter::Points<'_>>,
    ) -> Vec<shelter::PointFace> {
        if self.samples != gpu.samples() {
            self.pipelines = Self::pipelines(gpu, &self.shelter, &self.coats);
            self.samples = gpu.samples();
        }
        self.dry = sample.wet + sample.snow + sample.puddles == 0.;
        self.shelter.prepare(
            &gpu.device,
            &gpu.queue,
            (first, second),
            sample,
            settings,
            points,
        )
    }

    pub(in crate::window::kurenai::graphics) fn upload_coats(
        &mut self,
        gpu: &Gpu,
        data: &[Coating],
    ) {
        self.coats.upload(gpu, data);
    }

    pub(super) fn bind_blade(&self, pass: &mut w::RenderPass<'_>, index: u32) {
        self.coats.bind(pass, index);
        pass.set_bind_group(3, self.shelter.binding(), &[]);
        pass.set_pipeline(&self.pipelines.blade);
    }

    pub(super) fn bind(&self, pass: &mut w::RenderPass<'_>, detail: bool) {
        pass.set_bind_group(3, self.shelter.binding(), &[]);
        let materials = if self.dry {
            &self.pipelines.dry
        } else {
            &self.pipelines.wet
        };
        pass.set_pipeline(&materials[usize::from(detail)]);
    }
}
