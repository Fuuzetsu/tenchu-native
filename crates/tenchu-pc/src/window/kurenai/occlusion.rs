//! Project from the light before GS clipping can discard off-camera casters.
use super::{Gpu, Mesh, Mode, Vertex, w};
use crate::renderer::{
    Frustum,
    shelter::{Layer, PointFace},
};
use glam::{Mat4, Vec3};
use std::ops::Range;

pub(in crate::window::kurenai::graphics) struct Casters {
    pipeline: w::RenderPipeline,
    layers: Vec<Option<Layer>>,
    rooms: Vec<usize>,
    painted: bool,
    batches: Vec<Vec<Draw>>,
    pub models: Mesh,
    #[cfg(test)]
    pub updates: usize,
}

struct Draw {
    batch: usize,
    bounds: [Vec3; 2],
}

impl Casters {
    pub fn new(
        gpu: &Gpu,
        mesh: &Mesh,
        chunks: &[Range<usize>],
        animated: impl Fn(usize) -> bool,
    ) -> Self {
        let batches = chunks
            .iter()
            .enumerate()
            .map(|(chunk, range)| {
                // The source of a texture-copy animation can be different
                // for each eye. A cached static depth cannot track that.
                if animated(chunk) {
                    return Vec::new();
                }
                range
                    .clone()
                    .filter_map(|batch| {
                        let b = &mesh.batches[batch];
                        (b.mode == Mode::Opaque).then(|| Draw {
                            batch,
                            bounds: mesh.batch_bounds(b.indices.clone()),
                        })
                    })
                    .collect()
            })
            .collect();
        let device = &gpu.device;
        let shader = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Kurenai shadow casters"),
            source: w::ShaderSource::Wgsl(include_str!("occlusion.wgsl").into()),
        });
        let matrices = device.create_bind_group_layout(&w::BindGroupLayoutDescriptor {
            label: Some("Kurenai shadow projection"),
            entries: &[w::BindGroupLayoutEntry {
                binding: 0,
                visibility: w::ShaderStages::VERTEX,
                ty: w::BindingType::Buffer {
                    ty: w::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let globals = gpu.pipelines[Mode::Opaque as usize].get_bind_group_layout(0);
        let layout = device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
            label: Some("Kurenai static shadow"),
            bind_group_layouts: &[&globals, &gpu.images, &matrices],
            push_constant_ranges: &[],
        });
        let readable = [Some(w::ColorTargetState {
            format: w::TextureFormat::Rgba8Unorm,
            blend: None,
            write_mask: w::ColorWrites::ALL,
        })];
        let pipeline = device.create_render_pipeline(&w::RenderPipelineDescriptor {
            label: Some("Kurenai static shadow"),
            layout: Some(&layout),
            vertex: w::VertexState {
                module: &shader,
                entry_point: Some("project"),
                buffers: &[w::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: w::VertexStepMode::Vertex,
                    attributes: &w::vertex_attr_array![0=>Float32x4,1=>Float32x2,2=>Float32x4,3=>Float32],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(w::FragmentState {
                module: &shader,
                entry_point: Some(if gpu.gl { "readable" } else { "occlude" }),
                targets: if gpu.gl { &readable } else { &[] },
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
        Self {
            pipeline,
            layers: Vec::new(),
            rooms: Vec::new(),
            painted: false,
            batches,
            models: Mesh::default(),
            #[cfg(test)]
            updates: 0,
        }
    }

    pub fn draw(&mut self, gpu: &Gpu, mesh: &Mesh, rooms: Vec<usize>, faces: &[PointFace]) {
        let painted = gpu.paint.as_ref().is_some_and(|p| p.enabled);
        if self.rooms != rooms || self.painted != painted {
            self.rooms = rooms;
            self.painted = painted;
            for layer in self.layers.iter_mut().flatten() {
                layer.invalidate();
            }
        }
        let models = &self.models;
        let bounds: Vec<_> = models
            .batches
            .iter()
            .map(|batch| models.batch_bounds(batch.indices.clone()))
            .collect();
        let mut encoder = None;
        for face in faces {
            // The sun occupies the final slot even on a stage with no
            // active lamps. Allocate a uniform only for submitted faces.
            if self.layers.len() <= face.index {
                self.layers.resize_with(face.index + 1, || None);
            }
            let layer = self.layers[face.index].get_or_insert_with(|| {
                Layer::new(&gpu.device, &self.pipeline.get_bind_group_layout(2))
            });
            let clip = face.matrix * Mat4::from_scale(Vec3::splat(super::super::weather::UNITS));
            let frustum = Frustum::new(clip);
            // Only the movable light uses live models. The remaining
            // point lights and the sun can keep their static maps.
            let moving = face.index < 6 && bounds.iter().any(|&b| frustum.contains(b, 0.));
            if !layer.update(&gpu.queue, clip, face.size, face.generation) && !moving {
                continue;
            }
            if moving {
                // Clear the old silhouette even if every actor leaves
                // this face before its next submission.
                layer.invalidate();
            }
            #[cfg(test)]
            {
                self.updates += 1;
            }
            let encoder = encoder
                .get_or_insert_with(|| gpu.device.create_command_encoder(&Default::default()));
            let readable = face
                .readable
                .as_ref()
                .map(|view| w::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: w::Operations {
                        load: w::LoadOp::Clear(w::Color::WHITE),
                        store: w::StoreOp::Store,
                    },
                });
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                label: Some("Kurenai point shadow face"),
                color_attachments: if gpu.gl {
                    std::slice::from_ref(&readable)
                } else {
                    &[]
                },
                depth_stencil_attachment: Some(w::RenderPassDepthStencilAttachment {
                    view: &face.depth,
                    depth_ops: Some(w::Operations {
                        load: w::LoadOp::Clear(1.),
                        store: w::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            let size = face.size as f32;
            pass.set_viewport(0., 0., size, size, 0., 1.);
            pass.set_pipeline(&self.pipeline);
            mesh.bind(&mut pass);
            pass.set_bind_group(2, &layer.binding, &[]);
            for &room in &self.rooms {
                for draw in &self.batches[room] {
                    if !frustum.contains(draw.bounds, 0.) {
                        continue;
                    }
                    let batch = &mesh.batches[draw.batch];
                    pass.set_bind_group(
                        0,
                        if batch.clamp {
                            &gpu.clamped
                        } else {
                            &gpu.global
                        },
                        &[],
                    );
                    pass.set_bind_group(1, &gpu.material(batch.image).binding, &[]);
                    pass.draw_indexed(batch.indices.clone(), 0, 0..1);
                }
            }
            if moving {
                models.bind(&mut pass);
                pass.set_bind_group(0, &gpu.global, &[]);
                for (batch, &bounds) in models.batches.iter().zip(&bounds) {
                    if frustum.contains(bounds, 0.) {
                        pass.set_bind_group(1, &gpu.material(batch.image).binding, &[]);
                        pass.draw_indexed(batch.indices.clone(), 0, 0..1);
                    }
                }
            }
        }
        if let Some(encoder) = encoder {
            gpu.queue.submit([encoder.finish()]);
        }
    }
}
