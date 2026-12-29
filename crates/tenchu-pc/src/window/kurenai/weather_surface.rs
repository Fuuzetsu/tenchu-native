//! Optional wet and snow-covered variants of the opaque stage pass.
//! Allocate no pipelines or depth maps on the original path.
use super::{Gpu, Mode, Vertex, w};
use crate::{renderer::shelter, settings::Weather, visuals::weather::SurfaceWeather};
use glam::Mat4;

pub(in crate::window::kurenai::graphics) struct WeatherSurface {
    shelter: shelter::Shelter,
    pipelines: [w::RenderPipeline; 2],
    samples: u32,
}

impl WeatherSurface {
    pub(in crate::window::kurenai::graphics) fn new(gpu: &Gpu, vertices: &[[f32; 3]]) -> Self {
        let gl = gpu.gl;
        let shelter = shelter::Shelter::new(&gpu.device, gl, vertices);
        let pipelines = Self::pipelines(gpu, &shelter);
        Self {
            shelter,
            pipelines,
            samples: gpu.samples(),
        }
    }

    fn pipelines(gpu: &Gpu, cover: &shelter::Shelter) -> [w::RenderPipeline; 2] {
        let gl = gpu.gl;
        let source = shelter::shader(gl, false, "", include_str!("weather_surface.wgsl"));
        let shader = gpu.device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Kurenai surface weather"),
            source: w::ShaderSource::Wgsl(
                [
                    tenchu_rfd::gpu::MAGNIFY,
                    tenchu_rfd::gpu::RELIEF,
                    include_str!("stage.wgsl"),
                    &source,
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
        ["weather_plain", "weather_detail"].map(|name| {
            gpu.device.create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some(name),
                layout: Some(&layout),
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
                        format: gpu.format, blend: None, write_mask: w::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: Some(w::DepthStencilState {
                    format: w::TextureFormat::Depth32Float, depth_write_enabled: true,
                    depth_compare: w::CompareFunction::Greater,
                    stencil: Default::default(), bias: Default::default(),
                }),
                multisample: w::MultisampleState { count: gpu.samples(), ..Default::default() },
                multiview: None,
                cache: None,
            })
        })
    }

    pub(in crate::window::kurenai::graphics) fn prepare(
        &mut self,
        gpu: &Gpu,
        first: Mat4,
        second: Option<Mat4>,
        sample: SurfaceWeather,
        settings: &Weather,
    ) {
        if self.samples != gpu.samples() {
            self.pipelines = Self::pipelines(gpu, &self.shelter);
            self.samples = gpu.samples();
        }
        self.shelter
            .prepare(&gpu.device, &gpu.queue, first, second, sample, settings);
    }

    pub(super) fn bind(&self, pass: &mut w::RenderPass<'_>, detail: bool) {
        pass.set_bind_group(3, self.shelter.binding(), &[]);
        pass.set_pipeline(&self.pipelines[usize::from(detail)]);
    }
}
