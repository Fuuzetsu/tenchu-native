//! A two-scale directional depth map for a static stage. Match the
//! standard weather receiver and its readable depth copy on GLES.
use super::*;
use crate::visuals::weather::SurfaceWeather;
use wgpu::{self as w, util::DeviceExt};

pub(crate) struct Shelter {
    maps: Shadows,
    pipeline: w::RenderPipeline,
    vertices: w::Buffer,
    count: u32,
    faces: [Layer; 2],
}

pub(crate) struct Points<'a> {
    pub settings: &'a crate::settings::Lighting,
    pub lights: &'a [Light],
    pub time: f32,
}

struct Layer {
    matrix: w::Buffer,
    binding: w::BindGroup,
    cached: Option<(Mat4, u32)>,
}

impl Shelter {
    pub fn new(device: &w::Device, gl: bool, vertices: &[[f32; 3]]) -> Self {
        let shader = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Static precipitation cover"),
            source: w::ShaderSource::Wgsl(
                r#"
@group(0) @binding(0) var<uniform> projection: mat4x4f;

@vertex fn caster(@location(0) point: vec3f) -> @builtin(position) vec4f {
    return projection * vec4f(point, 1.);
}
// GLES can lack renderable float color attachments. A 24-bit copy
// fits the same four bytes per sample and is read with textureLoad.
@fragment fn readable(@builtin(position) p: vec4f) -> @location(0) vec4f {
    let depth = u32(clamp(p.z, 0., 1.) * 16777215.);
    let bytes = vec3u(depth >> 16u, depth >> 8u, depth) & vec3u(255u);
    return vec4f(vec3f(bytes) / 255., 1.);
}"#
                .into(),
            ),
        });
        let pipeline = device.create_render_pipeline(&w::RenderPipelineDescriptor {
            label: Some("Static weather casters"),
            layout: None,
            vertex: w::VertexState {
                module: &shader,
                entry_point: Some("caster"),
                buffers: &[w::VertexBufferLayout {
                    array_stride: 12,
                    step_mode: w::VertexStepMode::Vertex,
                    attributes: &w::vertex_attr_array![0=>Float32x3],
                }],
                compilation_options: Default::default(),
            },
            fragment: gl.then_some(w::FragmentState {
                module: &shader,
                entry_point: Some("readable"),
                targets: &[Some(w::ColorTargetState {
                    format: w::TextureFormat::Rgba8Unorm,
                    blend: None,
                    write_mask: w::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: Some(w::DepthStencilState {
                format: w::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: w::CompareFunction::Less,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let faces = std::array::from_fn(|_| {
            let matrix = device.create_buffer(&w::BufferDescriptor {
                label: Some("Shelter projection"),
                size: 64,
                usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let binding = device.create_bind_group(&w::BindGroupDescriptor {
                label: Some("Shelter projection"),
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[w::BindGroupEntry {
                    binding: 0,
                    resource: matrix.as_entire_binding(),
                }],
            });
            Layer {
                matrix,
                binding,
                cached: None,
            }
        });
        Self {
            maps: Shadows::create(device, None, gl, true),
            pipeline,
            faces,
            count: vertices.len() as u32,
            vertices: device.create_buffer_init(&w::util::BufferInitDescriptor {
                label: Some("Static weather cover"),
                usage: w::BufferUsages::VERTEX,
                contents: bytemuck::cast_slice(vertices),
            }),
        }
    }

    pub fn layout(&self) -> &w::BindGroupLayout {
        &self.maps.layout
    }

    pub fn binding(&self) -> &w::BindGroup {
        &self.maps.bindings
    }

    pub fn prepare(
        &mut self,
        device: &w::Device,
        queue: &w::Queue,
        (camera, second): (Mat4, Option<Mat4>),
        weather: SurfaceWeather,
        settings: &crate::settings::Weather,
        points: Option<Points<'_>>,
    ) {
        // This pass only has the two shelter layers. Point lights
        // share its grid without allocating any shadow faces.
        let lighting = crate::settings::Lighting {
            shadows: false,
            directional: Default::default(),
            sky_tint: 0,
            ..points
                .as_ref()
                .map(|p| p.settings.clone())
                .unwrap_or_default()
        };
        let mut frame =
            crate::renderer::sun::Frame::new(&lighting, None).with_weather(weather, settings);
        let lights = if let Some(points) = points {
            frame.visual_time = points.time;
            points.lights
        } else {
            &[]
        };
        let maps = &mut self.maps;
        maps.configure(device, &frame, 0, false);
        let (views, _) = maps.prepare(queue, &frame, camera, lights, &[], second);
        let mut encoder = None;
        for face in views {
            let index = face.index - FACES;
            let layer = &mut self.faces[index];
            let key = (face.matrix, maps.weather_resolution);
            if layer.cached == Some(key) {
                continue;
            }
            layer.cached = Some(key);
            queue.write_buffer(
                &layer.matrix,
                0,
                bytemuck::cast_slice(&face.matrix.to_cols_array()),
            );
            let encoder =
                encoder.get_or_insert_with(|| device.create_command_encoder(&Default::default()));
            let readable = maps.gl.then(|| w::RenderPassColorAttachment {
                view: maps.readable.face(face.index),
                resolve_target: None,
                ops: w::Operations {
                    load: w::LoadOp::Clear(w::Color::WHITE),
                    store: w::StoreOp::Store,
                },
            });
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                label: Some("Precipitation shelter"),
                color_attachments: if maps.gl {
                    std::slice::from_ref(&readable)
                } else {
                    &[]
                },
                depth_stencil_attachment: Some(w::RenderPassDepthStencilAttachment {
                    view: &maps.weather_layers[index],
                    depth_ops: Some(w::Operations {
                        load: w::LoadOp::Clear(1.),
                        store: w::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &layer.binding, &[]);
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            pass.draw(0..self.count, 0..1);
        }
        if let Some(encoder) = encoder {
            queue.submit([encoder.finish()]);
        }
    }
}

pub(crate) fn shader(gl: bool, point_shadows: bool, water: &str, receiver: &str) -> String {
    let depth = if gl && !point_shadows {
        include_str!("shelter_gl.wgsl")
    } else if gl {
        include_str!("../depth_gl.wgsl")
    } else {
        include_str!("../depth.wgsl")
    };
    let shared = include_str!("../lighting.wgsl");
    let mist = include_str!("../mist.wgsl");
    let weather = include_str!("../weather.wgsl");
    let gradient = include_str!("../sky_gradient.wgsl");
    let ray = include_str!("../rain_ray.wgsl");
    let bounds = include_str!("bounds_query.wgsl");
    format!(
        r#"
const LIGHTING_ENABLED = true;
const MAX_SCENE_LIGHTS = {MAX_SCENE_LIGHTS}u;
const MAX_LIGHTS = {MAX_LIGHTS}u;
const SHADOW_FACES = {FACES}u;
const SHADOW_FILTER_SAMPLES = {FILTER_SAMPLES}u;
const SHADOW_FILTER_TAPS = {ADAPTIVE_FILTER_SAMPLES}u;
const SHADOW_FILTER_GROUP = {FILTER_GROUP_SAMPLES}u;
const SHADOW_BOUND_TILE = {BOUNDS_TILE}u;
const SHADOW_NEAR:f32 = {NEAR};
const ADAPTIVE_SHADOWS = true;
const COARSE_SHADOWS = false;
const WEATHER_ENABLED = true;
const RAIN_ENABLED = true;
const FLAME_MOTION = true;
{shared}
{depth}
{bounds}
{water}
{ray}
{mist}
{weather}
{gradient}
{receiver}
"#
    )
    .replace("@group(1)", "@group(3)")
}
