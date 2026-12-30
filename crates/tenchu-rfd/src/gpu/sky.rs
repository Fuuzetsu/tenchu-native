//! The optional sky replaces the game's background pass in place. Screen
//! overlays, frame copies and stencil volumes retain their original order.
use super::{COLOR, DEPTH, Image, Renderer};
use bytemuck::{Pod, Zeroable, bytes_of};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct Sky {
    pub rays: [[[f32; 4]; 4]; 2],
    pub horizon: [f32; 4],
    pub options: [f32; 4],
    pub backdrop: [f32; 4],
    pub sun: [f32; 4],
    pub color: [f32; 4],
    pub weather: [f32; 4],
    pub star_animation: [f32; 4],
}

pub struct Panorama<'a> {
    pub id: &'a str,
    pub size: [u32; 2],
    pub pixels: &'a [u8],
}

#[derive(Clone, Copy, PartialEq)]
pub struct SkyTarget {
    pub color: wgpu::TextureFormat,
    pub depth: wgpu::TextureFormat,
    pub samples: u32,
}

pub struct Drawing {
    target: SkyTarget,
    pipeline: wgpu::RenderPipeline,
    current: Sky,
    buffer: wgpu::Buffer,
    uniforms: wgpu::BindGroup,
    image: Option<String>,
    texture: wgpu::BindGroup,
}

impl Drawing {
    fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: SkyTarget,
        sky: Sky,
        image: Option<Panorama<'_>>,
        atmosphere: &str,
    ) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("RFD sky"),
            source: wgpu::ShaderSource::Wgsl(
                format!("{}\n{atmosphere}", include_str!("sky.wgsl")).into(),
            ),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("RFD sky"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("pixel"),
                compilation_options: Default::default(),
                targets: &[Some(target.color.into())],
            }),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: target.depth,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Always,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: target.samples,
                ..Default::default()
            },
            primitive: Default::default(),
            multiview: None,
            cache: None,
        });
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("RFD sky"),
            contents: bytes_of(&sky),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let uniforms = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("RFD sky"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        let mut texture = Image::create(
            device,
            image.as_ref().map_or([1, 1], |i| i.size),
            false,
            [1.; 2],
        );
        texture.upload(queue, image.as_ref().map_or(&[0u8; 4][..], |i| i.pixels));
        let texture = texture.panorama(device, &pipeline.get_bind_group_layout(1));
        Self {
            pipeline,
            target,
            buffer,
            uniforms,
            current: sky,
            image: image.map(|i| i.id.to_owned()),
            texture,
        }
    }

    /// Prepare a scene background and report whether its contents changed.
    pub fn prepare(
        current: &mut Option<Self>,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: SkyTarget,
        sky: Sky,
        image: Option<Panorama<'_>>,
        atmosphere: &str,
    ) -> bool {
        if let Some(drawing) = current
            && drawing.target == target
            && drawing.image.as_deref() == image.as_ref().map(|i| i.id)
        {
            if drawing.current == sky {
                return false;
            }
            queue.write_buffer(&drawing.buffer, 0, bytes_of(&sky));
            drawing.current = sky;
        } else {
            *current = Some(Self::new(device, queue, target, sky, image, atmosphere));
        }
        true
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.uniforms, &[]);
        pass.set_bind_group(1, &self.texture, &[]);
        pass.draw(0..6, 0..if self.current.backdrop[3] != 0. { 2 } else { 1 });
    }
}

impl Renderer {
    pub fn set_sky(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        sky: Sky,
        image: Option<Panorama<'_>>,
        atmosphere: &str,
    ) {
        let target = SkyTarget {
            color: COLOR,
            depth: DEPTH,
            samples: self.options.samples,
        };
        if Drawing::prepare(&mut self.sky, device, queue, target, sky, image, atmosphere) {
            self.drawn = None;
        }
    }

    pub fn clear_sky(&mut self) {
        if self.sky.take().is_some() {
            self.drawn = None;
        }
    }
}
