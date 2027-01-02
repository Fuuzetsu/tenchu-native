//! Device-independent triangles after skinning, near clipping and projection.
//! A host can rasterize these in draw order instead of uploading a CPU bitmap.
use super::{Game, Levels, Options, Raster, Replacements, Vertex, rgba};
use glam::{Vec2, Vec4};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Primitive {
    Points,
    Lines,
    Triangles,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pipeline {
    pub primitive: Primitive,
    pub depth: Option<u32>,
    pub write_depth: bool,
    pub stencil: Option<(u32, u32)>,
    pub blend: Option<(u32, u32, u32)>,
}

pub struct Draw {
    pub pipeline: Pipeline,
    pub sampling: u32,
    pub texture: Option<Levels>,
    pub vertices: std::ops::Range<u32>,
}

#[derive(Default)]
pub struct Batches {
    pub clear: u32,
    pub draws: Vec<Draw>,
    pub vertices: Vec<[[f32; 4]; 6]>,
    pub overlay: Option<usize>,
    pub(super) unsupported: bool,
}

impl Game {
    /// Returns None for commands that need the software renderer.
    pub fn render_batches(&self, artwork: &dyn Replacements, options: Options) -> Option<Batches> {
        let memory = self.memory.borrow();
        let mut raster = Raster::new(self, &memory, options, true);
        if !artwork.is_empty() {
            raster.replacements = Some(artwork);
        }
        raster.draw(&mut |_| {});
        let batches = raster.batches?;
        (!batches.unsupported).then_some(batches)
    }
}

impl Raster<'_> {
    pub(super) fn batch(&mut self, vertices: &[Vertex]) {
        let relief = self.relief();
        let batches = self.batches.as_mut().unwrap();
        let r = &self.reg;
        let imported = self.material.is_some();
        let screen = !imported && r[0x12] & 0x800000 != 0;
        let textured = screen || self.options.textures;
        let texture = if !textured {
            None
        } else if imported {
            self.material
        } else if r[0x1e] != 0 && self.tex.base != 0 {
            let Some(levels) = &self.active_levels else {
                batches.unsupported = true;
                return;
            };
            Some(levels)
        } else {
            None
        };
        let pipeline = Pipeline {
            primitive: match vertices.len() {
                1 => Primitive::Points,
                2 => Primitive::Lines,
                _ => Primitive::Triangles,
            },
            depth: (r[0x23] != 0).then_some(r[0xde]),
            write_depth: r[0x23] != 0 && r[0xe7] == 0,
            stencil: (r[0x24] != 0).then_some((r[0xdc], r[0xdd] >> 16 & 7)),
            blend: (r[0x21] != 0).then_some((r[0xdf], r[0xe0], r[0xe1])),
        };
        let flags = if imported {
            0
        } else {
            (self.tex.clamp & 1)
                | ((self.tex.clamp >> 7) & 2)
                | (u32::from(!screen && self.options.bilinear) << 2)
                | if !screen && self.options.bilinear && self.options.mipmaps {
                    u32::from(self.options.anisotropy.clamp(1, 16)) << 3
                } else {
                    0
                }
        };
        let start = batches.vertices.len() as u32;
        let end = start + vertices.len() as u32;
        if Some(batches.draws.len()) != batches.overlay
            && let Some(draw) = batches.draws.last_mut()
            && draw.pipeline == pipeline
            && draw.sampling == flags
            && match (&draw.texture, texture) {
                (None, None) => true,
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                _ => false,
            }
        {
            draw.vertices.end = end;
        } else {
            batches.draws.push(Draw {
                pipeline,
                sampling: flags,
                texture: texture.cloned(),
                vertices: start..end,
            });
        }
        let scale = Vec2::new(2. / self.width as f32, -2. / self.height as f32);
        let size = if imported {
            Vec2::ONE
        } else {
            Vec2::new(self.tex.width as f32, self.tex.height as f32).max(Vec2::ONE)
        };
        let fog = rgba(r[0xcf]).truncate();
        let test = if r[0x22] != 0 { r[0xdb] } else { 1 };
        let mut material = Vec4::ZERO;
        let mut dye = Vec4::ZERO;
        if self.blood
            && let Some(tint) = self.options.blood_color
        {
            dye = tint.extend(1.);
        } else if let Some(part) = self.part.filter(|_| !screen) {
            let m = part.model;
            if part.weapon {
                material = Vec4::new(
                    m.reflect,
                    m.coat.clamp(0., 1.),
                    f32::from(m.metal_only),
                    self.game.frame() as f32 * 0.05,
                );
                dye = m.color.extend(2.);
            } else if let Some(center) = m.wound {
                material = center.extend(0.);
                dye = m.color.extend(3.);
            }
        } else if !screen && !imported && texture.is_some() && relief {
            // The height gradient and parallax displacement are in original
            // texture coordinates, even when the material has an HD page.
            let strength = self.options.relief_strength;
            let light = self.options.light.map_or(self.light, |l| l.0);
            material = Vec4::from((size.recip(), light.truncate() * strength));
            dye = Vec4::new(
                1. / self.width as f32,
                1. / self.height as f32,
                if self.options.relief > 1 {
                    3. * strength
                } else {
                    0.
                },
                4.,
            );
        }
        let mag = if screen || imported || !self.options.bilinear {
            0
        } else {
            self.options.magnification
        };
        let scenery =
            self.part.is_none() && !screen && pipeline.write_depth && pipeline.blend.is_none();
        let mode = f32::from(
            mag | (u16::from(self.surface) << 2)
                | (u16::from(imported && textured) << 3)
                | (u16::from(scenery) << 4),
        );
        batches.vertices.extend(vertices.iter().map(|v| {
            let pos = v.position;
            let p = pos.truncate().truncate() * scale + Vec2::new(-1., 1.);
            let z = if pipeline.depth.is_some() {
                (pos.z + 1.) * 0.5
            } else {
                0.
            };
            let uv = v.uv / size;
            let color = if textured {
                v.color
            } else {
                v.color.with_w(1.)
            };
            [
                [p.x, p.y, z, pos.w],
                color.to_array(),
                [uv.x, uv.y, v.fog, mode],
                fog.extend(test as f32).to_array(),
                material.to_array(),
                dye.to_array(),
            ]
        }));
    }

    pub(super) fn batch_sprite(&mut self, mut a: Vertex, b: Vertex) {
        a.color = b.color;
        a.position.z = b.position.z;
        let tr = Vertex {
            position: Vec4::new(b.position.x, a.position.y, b.position.z, 1.),
            uv: Vec2::new(b.uv.x, a.uv.y),
            ..a
        };
        let bl = Vertex {
            position: Vec4::new(a.position.x, b.position.y, b.position.z, 1.),
            uv: Vec2::new(a.uv.x, b.uv.y),
            ..a
        };
        self.batch(&[a, tr, b, a, b, bl]);
    }
}
