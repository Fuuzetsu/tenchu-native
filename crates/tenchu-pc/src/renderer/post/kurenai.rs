//! Convert the completed PS2 effect pass to one linear, forward-Z camera.
use super::{FORMAT, Graphics, Post, attachment, buffer, target, texture_entry, uniform_entry};
use crate::settings;
use glam::{Mat4, Vec4};
use wgpu as w;

#[derive(Clone, Copy, Default)]
pub(crate) struct Flames<'a> {
    pub lights: &'a [crate::lighting::Light],
    pub eye: glam::Vec3,
    pub time: f32,
    pub strength: u16,
}

pub(crate) struct Effects {
    post: Post,
    graphics: Graphics,
    conversion: w::RenderPipeline,
    depth: w::TextureView,
    viewport: w::Buffer,
    size: [u32; 2],
    samples: u32,
}

impl Effects {
    pub(crate) fn matches(
        &self,
        size: [u32; 2],
        samples: u32,
        settings: &settings::Post,
        strength: u16,
    ) -> bool {
        self.size == size
            && self.samples == samples
            && self.post.heat.is_some() == (strength != 0)
            && (self.graphics.post.occlusion > 0) == (settings.occlusion > 0)
    }

    pub(crate) fn new(
        device: &w::Device,
        size: [u32; 2],
        samples: u32,
        settings: settings::Post,
        strength: u16,
        gl: bool,
    ) -> Self {
        let mut graphics = Graphics {
            post: settings,
            ..Default::default()
        };
        graphics.lighting.enabled = strength != 0;
        graphics.lighting.count = 1;
        graphics.lighting.heat_shimmer = strength;
        let depth = target(device, size, w::TextureFormat::R32Float);
        let post = Post::new(
            device,
            w::TextureFormat::Rgba8Unorm,
            size,
            1,
            &depth,
            &graphics,
            gl,
        );
        let depth_type = if samples == 1 {
            "texture_2d<f32>"
        } else {
            "texture_multisampled_2d<f32>"
        };
        let shader = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Kurenai linear color and reversed depth"),
            source: w::ShaderSource::Wgsl(
                include_str!("kurenai.wgsl")
                    .replace("DEPTH_TYPE", depth_type)
                    .replace("COUNT", &samples.to_string())
                    .into(),
            ),
        });
        let source = device.create_bind_group_layout(&w::BindGroupLayoutDescriptor {
            label: Some("Kurenai image and scene depth"),
            entries: &[
                texture_entry(0, false, false),
                texture_entry(1, true, samples > 1),
                uniform_entry(2),
            ],
        });
        let layout = device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
            label: Some("Kurenai image effects"),
            bind_group_layouts: &[&source],
            push_constant_ranges: &[],
        });
        let conversion = device.create_render_pipeline(&w::RenderPipelineDescriptor {
            label: Some("Kurenai linear color and reversed depth"),
            layout: Some(&layout),
            vertex: w::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(w::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(FORMAT.into()), Some(w::TextureFormat::R32Float.into())],
            }),
            depth_stencil: None,
            primitive: Default::default(),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        Self {
            post,
            graphics,
            conversion,
            depth,
            viewport: buffer(device, 16),
            size,
            samples,
        }
    }

    pub(crate) fn prepare(
        &mut self,
        queue: &w::Queue,
        rect: [f32; 4],
        clip: Mat4,
        settings: settings::Post,
        exposure: f32,
        flames: Flames<'_>,
    ) {
        self.graphics.post = settings;
        self.graphics.lighting.heat_shimmer = flames.strength;
        if let Some(pass) = &mut self.post.heat {
            pass.origin = flames.eye;
        }
        self.graphics.exposure = (100. * exposure).round() as u16;
        queue.write_buffer(&self.viewport, 0, bytemuck::cast_slice(&rect));
        self.post.prepare(
            queue,
            forward(clip),
            None,
            &self.graphics,
            flames.lights,
            flames.time,
        );
    }

    pub(crate) fn draw(
        &self,
        device: &w::Device,
        encoder: &mut w::CommandEncoder,
        scene: &w::TextureView,
        depth: &w::TextureView,
        output: &w::TextureView,
    ) {
        let input = device.create_bind_group(&w::BindGroupDescriptor {
            label: Some("Kurenai camera input"),
            layout: &self.conversion.get_bind_group_layout(0),
            entries: &[
                w::BindGroupEntry {
                    binding: 0,
                    resource: w::BindingResource::TextureView(scene),
                },
                w::BindGroupEntry {
                    binding: 1,
                    resource: w::BindingResource::TextureView(depth),
                },
                w::BindGroupEntry {
                    binding: 2,
                    resource: self.viewport.as_entire_binding(),
                },
            ],
        });
        let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
            label: Some("Kurenai camera conversion"),
            color_attachments: &[
                Some(attachment(&self.post.scene)),
                Some(attachment(&self.depth)),
            ],
            ..Default::default()
        });
        pass.set_pipeline(&self.conversion);
        pass.set_bind_group(0, &input, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        self.post
            .draw(encoder, output, self.graphics.post.bloom > 0);
    }
}

fn forward(mut clip: Mat4) -> Mat4 {
    // AO uses camera-relative millimetres. Drop the large translation
    // before inversion. Kurenai's 0.5 cm near plane maps to Z = 1.
    for axis in [&mut clip.x_axis, &mut clip.y_axis, &mut clip.z_axis] {
        axis.z = axis.w - axis.z;
        *axis *= 0.1;
    }
    clip.w_axis = -0.5 * Vec4::Z;
    clip
}
