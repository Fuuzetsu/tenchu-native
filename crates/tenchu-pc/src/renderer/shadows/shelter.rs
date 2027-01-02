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
    generation: u64,
}

pub(crate) struct Points<'a> {
    pub settings: &'a crate::settings::Lighting,
    pub lights: &'a [Light],
    pub daylight: Option<crate::visuals::sky::Daylight>,
    pub shelter: bool,
    pub time: f32,
    pub clip: (Mat4, Option<Mat4>),
}

pub(crate) struct PointFace {
    pub index: usize,
    pub generation: u64,
    pub matrix: Mat4,
    pub size: u32,
    pub depth: w::TextureView,
    pub readable: Option<w::TextureView>,
}

pub(crate) struct Layer {
    matrix: w::Buffer,
    pub binding: w::BindGroup,
    cached: Option<(Mat4, u32, u64)>,
}

impl Layer {
    pub fn new(device: &w::Device, layout: &w::BindGroupLayout) -> Self {
        let matrix = device.create_buffer(&w::BufferDescriptor {
            label: Some("Static depth projection"),
            size: 64,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let binding = device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Static depth projection"),
            layout,
            entries: &[w::BindGroupEntry {
                binding: 0,
                resource: matrix.as_entire_binding(),
            }],
        });
        Self {
            matrix,
            binding,
            cached: None,
        }
    }

    pub fn invalidate(&mut self) {
        self.cached = None;
    }

    pub fn update(&mut self, queue: &w::Queue, matrix: Mat4, size: u32, generation: u64) -> bool {
        let key = (matrix, size, generation);
        if self.cached == Some(key) {
            return false;
        }
        self.cached = Some(key);
        queue.write_buffer(
            &self.matrix,
            0,
            bytemuck::cast_slice(&matrix.to_cols_array()),
        );
        true
    }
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
        let faces = std::array::from_fn(|_| Layer::new(device, &pipeline.get_bind_group_layout(0)));
        Self {
            maps: Shadows::create(device, None, gl, true),
            pipeline,
            faces,
            generation: 0,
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

    /// Projection and readable depth for receivers outside the shared lighting pipeline.
    pub fn packed_weather(&self, layer: usize) -> Option<(Mat4, &w::TextureView)> {
        let (matrix, _, _) = self.faces[layer].cached?;
        self.maps
            .gl
            .then(|| (matrix, self.maps.readable.face(FACES + layer)))
    }

    pub fn prepare(
        &mut self,
        device: &w::Device,
        queue: &w::Queue,
        (camera, second): (Mat4, Option<Mat4>),
        weather: SurfaceWeather,
        settings: &crate::settings::Weather,
        points: Option<Points<'_>>,
    ) -> Vec<PointFace> {
        let mut lighting = points
            .as_ref()
            .map(|p| p.settings.clone())
            .unwrap_or_default();
        let daylight = points.as_ref().and_then(|p| p.daylight);
        let point_shadows = lighting.enabled && lighting.shadow_count > 0 && lighting.intensity > 0;
        let sky_shadows =
            lighting.shadows && (daylight.is_some() || lighting.directional.intensity > 0);
        lighting.shadows = point_shadows || sky_shadows;
        if !point_shadows {
            lighting.shadow_count = 0;
        }
        lighting.resolution = lighting.kurenai_shadow_resolution(self.maps.gl);
        let mut frame =
            crate::renderer::sun::Frame::new(&lighting, daylight).with_weather(weather, settings);
        if !sky_shadows || frame.strength == 0. {
            frame.settings.directional.intensity = 0;
        }
        if points.as_ref().is_some_and(|p| p.shelter) {
            frame.shelter(&lighting);
        }
        let lights = if let Some(points) = points {
            frame.visual_time = points.time;
            frame.point_clip = Some(points.clip);
            frame.adaptive_shadows = true;
            frame.radius_scaled_shadows = true;
            points.lights
        } else {
            &[]
        };
        let maps = &mut self.maps;
        // Keep the allocation across transient lights. A change to
        // either array also recreates the other GLES readable copy.
        let capacity = if maps.resolution == lighting.resolution {
            maps.views.len() / 6
        } else {
            0
        };
        let shape = |m: &Shadows| {
            (
                m.views.len(),
                m.resolution,
                m.sun_resolution,
                m.weather_resolution,
            )
        };
        let old = shape(maps);
        maps.configure(device, &frame, lights.len().max(capacity), false);
        if shape(maps) != old {
            self.generation += 1;
        }
        // Seek and rewind must choose the same face sizes as a fresh draw.
        maps.point_sizes.fill(1);
        let (views, _) = maps.prepare(queue, &frame, camera, lights, &[], second);
        let mut encoder = None;
        let mut points = Vec::new();
        for face in views {
            if face.index < FACES {
                let (size, depth) = if face.index == FACES - 1 {
                    (maps.sun_resolution, &maps.sun)
                } else {
                    (maps.point_sizes[face.index / 6], &maps.views[face.index])
                };
                points.push(PointFace {
                    index: face.index,
                    generation: self.generation,
                    matrix: face.matrix,
                    size,
                    depth: depth.clone(),
                    readable: maps.gl.then(|| maps.readable.face(face.index).clone()),
                });
                continue;
            }
            let index = face.index - FACES;
            let layer = &mut self.faces[index];
            if !layer.update(queue, face.matrix, maps.weather_resolution, self.generation) {
                continue;
            }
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
        points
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
    let exposure = include_str!("exposure.wgsl");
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
{exposure}
{gradient}
{receiver}
"#
    )
    .replace("@group(1)", "@group(3)")
}
