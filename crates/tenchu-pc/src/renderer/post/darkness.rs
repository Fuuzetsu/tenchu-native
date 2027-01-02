use super::{FORMAT, Graphics, Post, attachment, target};
use crate::renderer::darkness::Scene as Frame;
use tenchu_rfd::gpu::Scene;

pub(crate) struct Effects {
    size: [u32; 2],
    samples: u32,
    occlusion: bool,
    conversion: wgpu::RenderPipeline,
    depth: wgpu::TextureView,
    post: Post,
}

impl Effects {
    fn new(device: &wgpu::Device, scene: &Scene<'_>, graphics: &Graphics, gl: bool) -> Self {
        let size = scene.size;
        let samples = scene.samples;
        let depth = target(device, size, wgpu::TextureFormat::R32Float);
        let post = Post::new::<false>(
            device,
            wgpu::TextureFormat::Rgba8Unorm,
            size,
            1,
            &depth,
            graphics,
            gl,
        );
        let depth_type = if samples > 1 {
            "texture_depth_multisampled_2d"
        } else {
            "texture_depth_2d"
        };
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("RFD linear color and depth"),
            source: wgpu::ShaderSource::Wgsl(
                include_str!("darkness.wgsl")
                    .replace("DEPTH_TYPE", depth_type)
                    .replace("COUNT", &samples.to_string())
                    .into(),
            ),
        });
        let conversion = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("RFD linear color and depth"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[
                    Some(FORMAT.into()),
                    Some(wgpu::TextureFormat::R32Float.into()),
                ],
            }),
            depth_stencil: None,
            primitive: Default::default(),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        Self {
            size,
            samples,
            occlusion: graphics.post.occlusion > 0,
            conversion,
            depth,
            post,
        }
    }

    pub(crate) fn apply(
        slot: &mut Option<Self>,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        scene: Scene<'_>,
        frame: &Frame<'_>,
        gl: bool,
    ) {
        let graphics = frame.graphics;
        if slot.as_ref().is_none_or(|s| {
            s.size != scene.size
                || s.samples != scene.samples
                || s.occlusion != (graphics.post.occlusion > 0)
                || s.post.heat.is_some() != super::heat_enabled(graphics)
        }) {
            *slot = Some(Self::new(device, &scene, graphics, gl));
        }
        let effects = slot.as_mut().unwrap();
        let input = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("RFD framebuffer"),
            layout: &effects.conversion.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(scene.color),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(scene.depth),
                },
            ],
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("RFD linear color and depth"),
                color_attachments: &[
                    Some(attachment(&effects.post.scene)),
                    Some(attachment(&effects.depth)),
                ],
                ..Default::default()
            });
            pass.set_pipeline(&effects.conversion);
            pass.set_bind_group(0, &input, &[]);
            pass.draw(0..3, 0..1);
        }
        effects.post.prepare(
            queue,
            Frame::projection(scene.camera),
            frame.second.map(Frame::projection),
            graphics,
            frame.lights,
            frame.time(),
        );
        effects
            .post
            .draw(encoder, scene.target, graphics.post.bloom > 0);
    }
}
