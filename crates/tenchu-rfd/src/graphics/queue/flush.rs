use super::{Blend, Geometry, Item, Queue};
use crate::{
    effects::screen::Tile,
    graphics::{Device, Frame, Layer},
    host::Memory,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const FLAT: u32 = 0x1d00;
const GOURAUD: u32 = 0x1d01;
const COLOR: u32 = 0x44;
const TEXTURE: u32 = 0x144;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Movie {
    bounds: [f32; 4],
    size: [u32; 2],
    texture: u32,
}

impl Movie {
    fn draw(self, frame: &mut Frame, device: &mut Device) {
        let [l, t, r, b] = self.bounds;
        let [w, h] = self.size.map(|v| v as f32);
        let vertices: [Tile; 4] = std::array::from_fn(|i| Tile {
            position: [[l, r][i % 2], [t, b][i / 2], 0., 1.],
            color: 0xffffffff,
            uv: [[0., w][i % 2], [0., h][i / 2]],
        });
        device.shader = TEXTURE;
        device.textures[0] = 0;
        let mut movie = *device;
        for (id, value) in [
            (102, 0),
            (139, 0x1b02),
            (147, 0x901),
            (143, 0),
            (59, 0),
            (160, 1),
        ] {
            movie.render[id] = value;
        }
        for (id, value) in [(0, 3), (1, 3), (12, 2), (14, 2)] {
            movie.stage[0][id] = value;
        }
        movie.textures[0] = self.texture;
        frame.inline(&movie, 6, &vertices, Layer::Movie);
    }
}

impl Geometry {
    fn letterbox(&self) -> bool {
        let Self::Solid(vertices) = self else {
            return false;
        };
        let top = vertices[0].position[1];
        let bottom = vertices[2].position[1];
        if !((top == 0. && bottom == 64.) || (top == 384. && bottom == 480.)) {
            return false;
        }
        vertices.iter().enumerate().all(|(i, v)| {
            v.position[0] == [0., 640.][i % 2]
                && v.position[1] == [top, bottom][i / 2]
                && v.position[2] == 0xfffffc as f32 / 150994944.
                && v.color == 0xff000000
        })
    }
}

impl Item {
    fn draw(&self, frame: &mut Frame, device: &mut Device) {
        let layer = if matches!(self.geometry, Geometry::Glyph(_))
            && self.layer == crate::EffectLayer::None
        {
            Layer::Glyph(self.slot)
        } else {
            Layer::Hud(self.slot, self.geometry.letterbox(), self.layer)
        };
        match self.blend {
            Blend::Opaque => device.render[59] = 0,
            Blend::Movie => unreachable!(),
            blend => {
                device.render[59] = 1;
                device.render[62] = 0x302;
                device.render[63] = if matches!(blend, Blend::Additive | Blend::Subtractive) {
                    1
                } else {
                    0x303
                };
                if blend == Blend::Subtractive {
                    device.render[74] = 0x800b;
                }
                if blend == Blend::Clamped {
                    device.stage[0][0..2].fill(3);
                }
            }
        }
        match &self.geometry {
            Geometry::Solid(vertices) => {
                device.stage[0][16] = 3;
                device.stage[0][12] = 3;
                device.shader = COLOR;
                frame.inline(device, 6, vertices, layer);
                device.stage[0][16] = 6;
                device.stage[0][12] = 4;
            }
            Geometry::Triangle(vertices) => {
                device.shader = TEXTURE;
                frame.inline(device, 5, vertices, layer);
            }
            Geometry::Textured(vertices) | Geometry::Glyph(vertices) => {
                device.shader = TEXTURE;
                frame.inline(device, 6, vertices, layer);
            }
        }
        match self.blend {
            Blend::Subtractive => device.render[74] = 0x8006,
            Blend::Clamped => device.stage[0][0..2].fill(1),
            _ => {}
        }
    }
}

impl Queue {
    pub(super) fn flush(
        &mut self,
        ram: &mut Memory<'_>,
        frame: &mut Frame,
        address: u32,
        picture: u32,
    ) -> Result<()> {
        let mut device: Device = ram.read(address)?;
        let saved = device.stage[0];
        for (id, value) in [(64, 0), (143, 0), (59, 1), (60, 1), (147, 0)] {
            device.render[id] = value;
        }
        for (id, value) in [(16, 6), (18, 2), (19, 0), (12, 4), (14, 2), (15, 0)] {
            device.stage[0][id] = value;
        }
        // The initial flat shade is a cache value only. The first
        // flat primitive inherits whatever the scene left on the device.
        let mut shade = FLAT;
        let mut last = -1;
        for item in self.items.drain(..) {
            if item.slot != last {
                device.textures[0] = if item.slot == -1 {
                    0
                } else {
                    self.slots[item.slot as usize].id
                };
                last = item.slot;
            }
            if item.blend == Blend::Movie {
                ram.read::<Movie>(picture)?.draw(frame, &mut device);
                continue;
            }
            let desired = if item.smooth { GOURAUD } else { FLAT };
            if shade != desired {
                shade = desired;
                device.render[66] = shade;
            }
            item.draw(frame, &mut device);
        }
        device.render[64] = 1;
        device.render[143] = 1;
        device.render[66] = GOURAUD;
        for id in [16, 18, 19, 12, 14, 15] {
            device.stage[0][id] = saved[id];
        }
        ram.write(address, bytes_of(&device))
    }
}
