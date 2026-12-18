use super::*;

pub(super) struct Display {
    pipeline: wgpu::RenderPipeline,
    ramp: Image,
    ramp_binding: wgpu::BindGroup,
    current: Option<Box<[u8; 768]>>,
}

impl Display {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let ramp = Image::create(device, [256, 1], false, [1.; 2]);
        let source = format!(
            "const srgb: bool = {};\n{}",
            format.is_srgb(),
            include_str!("display.wgsl")
        );
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("RFD display"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("RFD display"),
            bind_group_layouts: &[layout, layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("RFD display"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("display"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("finish"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let mut ramp = ramp;
        let ramp_binding = ramp.bind(device, layout, 3).clone();
        Self {
            pipeline,
            ramp,
            ramp_binding,
            current: None,
        }
    }

    pub fn apply(
        &mut self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::BindGroup,
        dest: &wgpu::TextureView,
        gamma: Option<&[u8; 768]>,
        viewport: [f32; 4],
    ) {
        if self.current.is_none() || self.current.as_deref() != gamma {
            let mut ramp = [[0u8; 4]; 256];
            for (i, p) in ramp.iter_mut().enumerate() {
                *p = gamma.map_or([i as u8; 4], |g| [g[i], g[256 + i], g[512 + i], 255]);
            }
            self.ramp.upload(queue, bytemuck::cast_slice(&ramp));
            self.current = gamma.copied().map(Box::new);
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("RFD display"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: dest,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, source, &[]);
        pass.set_bind_group(1, &self.ramp_binding, &[]);
        let [x, y, w, h] = viewport;
        pass.set_viewport(x, y, w, h, 0., 1.);
        pass.draw(0..3, 0..1);
    }
}
