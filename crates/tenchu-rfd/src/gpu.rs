//! Direct3D 8 draw queue presentation. No gameplay callbacks or clock.
mod data;
mod display;
mod pipeline;
mod resources;

use crate::{Command, Draw, Game};
use data::{Batch, Uniforms};
use display::Display;
use pipeline::Key;
use resources::{Buffers, Image};
use std::collections::{HashMap, hash_map::Entry};
use tenchu_assets::{ReadAt, Result};

const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;
const WHITE: u32 = u32::MAX;

pub struct Renderer {
    size: [u32; 2],
    shader: wgpu::ShaderModule,
    uniforms: wgpu::BindGroupLayout,
    textures: wgpu::BindGroupLayout,
    layout: wgpu::PipelineLayout,
    pipelines: HashMap<Key, wgpu::RenderPipeline>,
    images: HashMap<u32, Image>,
    batch: Batch,
    buffers: Option<Buffers>,
    display: Display,
    drawn: Option<u32>,
}

impl Renderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        size: [u32; 2],
    ) -> Self {
        let uniforms = resources::uniform_layout(device);
        let textures = resources::texture_layout(device);
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("RFD render"),
            bind_group_layouts: &[&uniforms, &textures, &textures],
            push_constant_ranges: &[],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("RFD"),
            source: wgpu::ShaderSource::Wgsl(
                concat!(
                    include_str!("gpu/draw.wgsl"),
                    "\n",
                    include_str!(concat!(env!("TENCHU_RFD_KIT"), "/shaders.wgsl"))
                )
                .into(),
            ),
        });
        let display = Display::new(device, format, &textures);
        let white = Image::create(device, [1, 1], false, [1.; 2]);
        white.upload(queue, &[255; 4]);
        let back = Image::create(device, size, true, [1.; 2]);
        Self {
            size,
            uniforms,
            textures,
            layout,
            shader,
            display,
            drawn: None,
            pipelines: HashMap::new(),
            images: HashMap::from([(0, back), (WHITE, white)]),
            batch: Batch::default(),
            buffers: None,
        }
    }

    pub fn resize(&mut self, device: &wgpu::Device, size: [u32; 2]) {
        if self.size != size {
            self.size = size;
            self.drawn = None;
            self.images.retain(|_, t| t.depth.is_none());
            self.images
                .insert(0, Image::create(device, size, true, [1.; 2]));
        }
    }

    fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        game: &Game<impl ReadAt>,
    ) -> Result<()> {
        let resources = &game.host.graphics.textures;
        self.images
            .retain(|k, _| *k == WHITE || *k == 0 || resources.contains_key(k));
        for (&id, t) in resources {
            let image = self.images.entry(id).or_insert_with(|| {
                let target = t.format == 0x12;
                let size = if target {
                    self.size
                } else {
                    [t.width, t.height]
                };
                let scale = if target || t.format == 0x24 {
                    [1. / t.width as f32, 1. / t.height as f32]
                } else {
                    [1.; 2]
                };
                Image::create(device, size, target, scale)
            });
            if image.revision != t.revision {
                if let Some(pixels) = &t.pixels {
                    image.upload(queue, pixels);
                }
                image.revision = t.revision;
            }
        }
        self.batch.clear();
        let alignment = device.limits().min_uniform_buffer_offset_alignment as usize;
        for cmd in &game.frame().commands {
            let Command::Draw(draw) = cmd else { continue };
            let key = Key::from_draw(draw)?;
            if let Entry::Vacant(slot) = self.pipelines.entry(key) {
                slot.insert(key.create(device, &self.layout, &self.shader)?);
            }
            let state = &draw.device;
            let mut scale = [1.; 4];
            let mut bindings = [(WHITE, 0); 2];
            for (i, binding) in bindings.iter_mut().enumerate() {
                let s = state.stage[i];
                let id = state.textures[i];
                let id = if id == 0
                    || s[12] == 1
                    || (s[12] == 3 && s[16] == 3)
                    || matches!(state.shader, 0x42 | 0x44 | 0x1002)
                    || id == state.target
                {
                    WHITE
                } else {
                    id
                };
                let image = self.images.get_mut(&id).ok_or_else(|| {
                    format!(
                        "Unknown RFD sampler {id} shader {:x} stage {:?}",
                        state.shader,
                        &s[12..22]
                    )
                })?;
                let sampler = u8::from(s[0] == 3)
                    | (u8::from(s[1] == 3) << 1)
                    | (u8::from(s[3] == 2 || s[4] == 2) << 2);
                image.bind(device, &self.textures, sampler);
                *binding = (id, sampler);
                scale[i * 2..i * 2 + 2].copy_from_slice(&image.scale);
            }
            self.batch
                .add(draw, key, bindings, &Uniforms::new(state, scale), alignment);
        }
        Buffers::upload(
            &mut self.buffers,
            device,
            queue,
            &self.uniforms,
            &mut self.batch,
        );
        Ok(())
    }

    fn scene(&self, encoder: &mut wgpu::CommandEncoder, commands: &[Command]) -> Result<()> {
        let mut records = self.batch.records.iter();
        let mut remaining = commands;
        while let Some(first) = remaining.first() {
            let (id, flags, color, z) = match *first {
                Command::Copy { source, target } => {
                    let src = &self.images[&source].texture;
                    let dst = &self.images[&target].texture;
                    encoder.copy_texture_to_texture(
                        src.as_image_copy(),
                        dst.as_image_copy(),
                        dst.size(),
                    );
                    remaining = &remaining[1..];
                    continue;
                }
                Command::Clear {
                    target,
                    flags,
                    color,
                    depth,
                } => {
                    remaining = &remaining[1..];
                    (target, flags, color, depth)
                }
                Command::Draw(ref d) => (d.device.target, 0, 0, 1.),
            };
            let target = self.images.get(&id).ok_or("RFD missing render target")?;
            let depth = target.depth.as_ref().ok_or("RFD missing depth surface")?;
            let [r, g, b, a] = data::color(color).map(f64::from);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("RFD scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.view,
                    resolve_target: None,
                    ops: operations(flags & 0xf0 != 0, wgpu::Color { r, g, b, a }),
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(operations(flags & 1 != 0, z)),
                    stencil_ops: Some(operations(flags & 2 != 0, 0)),
                }),
                ..Default::default()
            });
            while let Some(Command::Draw(d)) = remaining.first() {
                if d.device.target != id {
                    break;
                }
                let record = records.next().unwrap();
                remaining = &remaining[1..];
                if record.indices.is_empty() {
                    continue;
                }
                let buffers = self.buffers.as_ref().unwrap();
                pass.set_pipeline(&self.pipelines[&record.pipeline]);
                pass.set_bind_group(0, &buffers.bindings, &[record.uniform]);
                for (i, (id, sampler)) in record.bindings.iter().enumerate() {
                    pass.set_bind_group(1 + i as u32, &self.images[id].bindings[sampler], &[]);
                }
                for (i, range) in record.streams.iter().enumerate() {
                    if !range.is_empty() {
                        pass.set_vertex_buffer(i as u32, buffers.vertices.slice(range.clone()));
                    }
                }
                let [x, y, w, h] = record.viewport.map(|v| v as f32);
                let sx = self.size[0] as f32 / 640.;
                let sy = self.size[1] as f32 / 480.;
                pass.set_viewport(
                    x * sx,
                    y * sy,
                    w * sx,
                    h * sy,
                    record.depth[0],
                    record.depth[1],
                );
                pass.set_index_buffer(buffers.indices.slice(..), wgpu::IndexFormat::Uint16);
                pass.draw_indexed(record.indices.clone(), 0, 0..1);
            }
        }
        Ok(())
    }

    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        game: &Game<impl ReadAt>,
        encoder: &mut wgpu::CommandEncoder,
        dest: &wgpu::TextureView,
        viewport: [f32; 4],
    ) -> Result<()> {
        if self.drawn != Some(game.state().total) {
            self.prepare(device, queue, game)?;
            self.scene(encoder, &game.frame().commands)?;
            self.drawn = Some(game.state().total);
        }
        let back = self
            .images
            .get_mut(&0)
            .unwrap()
            .bind(device, &self.textures, 7);
        self.display.apply(
            queue,
            encoder,
            back,
            dest,
            game.frame().gamma.as_deref(),
            viewport,
        );
        Ok(())
    }
}

fn operations<T>(clear: bool, value: T) -> wgpu::Operations<T> {
    wgpu::Operations {
        load: if clear {
            wgpu::LoadOp::Clear(value)
        } else {
            wgpu::LoadOp::Load
        },
        store: wgpu::StoreOp::Store,
    }
}
