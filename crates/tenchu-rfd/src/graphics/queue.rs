//! Ordered 2D draws for menus, gauges, subtitles and the movie plane.
//! Texture dimensions are sampled at selection. The texture itself is
//! resolved when the queue is flushed, after any uploads that tick.
mod flush;
use super::{
    Graphics,
    packet::{BLEND, SMOOTH},
};
use crate::{
    effects::screen::{ColorVertex, Tile},
    host::{Memory, op},
};
use tenchu_assets::Result;

const CAPACITY: usize = 1024;

#[derive(Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Blend {
    Opaque,
    #[default]
    Translucent,
    Additive,
    Subtractive,
    Clamped,
    Movie,
}

impl Blend {
    fn decode(selector: u32) -> Self {
        match selector as u8 {
            0 => Self::Movie,
            0x48 => Self::Additive,
            0x42 | 0x46 => Self::Subtractive,
            0xaa => Self::Clamped,
            _ => Self::Translucent,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum Geometry {
    Solid([ColorVertex; 4]),
    Textured([Tile; 4]),
    Triangle([Tile; 3]),
    Glyph([Tile; 4]),
}

impl Geometry {
    fn depth(&self) -> f32 {
        match self {
            Self::Solid(v) => v[0].position[2],
            Self::Textured(v) | Self::Glyph(v) => v[0].position[2],
            Self::Triangle(v) => v[0].position[2],
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Item {
    geometry: Geometry,
    slot: i32,
    blend: Blend,
    smooth: bool,
    layer: super::EffectLayer,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Slot {
    id: u32,
    size: [u32; 2],
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Queue {
    #[serde(with = "serde_big_array::BigArray")]
    slots: [Slot; 266],
    items: Vec<Item>,
    pub(super) fan: Vec<Tile>,
    pub(super) size: [u32; 2],
    selected: i32,
    pub(crate) blend: Blend,
    pub(crate) layer: super::EffectLayer,
}

impl Default for Queue {
    fn default() -> Self {
        Self {
            slots: [Slot {
                id: 0,
                size: [256; 2],
            }; 266],
            items: Vec::new(),
            fan: Vec::new(),
            size: [0; 2],
            selected: -1,
            blend: Blend::default(),
            layer: Default::default(),
        }
    }
}

impl Queue {
    pub(super) fn full(&self) -> bool {
        self.items.len() >= CAPACITY
    }

    pub(super) fn push(&mut self, geometry: Geometry, flags: u32) -> bool {
        if self.full() {
            return false;
        }
        let slot = if matches!(geometry, Geometry::Solid(_)) {
            -1
        } else {
            self.selected
        };
        let blend = if flags & BLEND != 0 {
            self.blend
        } else {
            Blend::Opaque
        };
        let depth = geometry.depth();
        // Only a strictly greater depth breaks a tie, including when
        // a screen-space caller supplies an unordered depth.
        let at = self
            .items
            .iter()
            .position(|item| item.geometry.depth() > depth)
            .unwrap_or(self.items.len());
        self.items.insert(
            at,
            Item {
                geometry,
                slot,
                blend,
                smooth: flags & SMOOTH != 0,
                layer: self.layer,
            },
        );
        true
    }

    pub(crate) fn texture(&self, slot: usize) -> u32 {
        self.slots[slot].id
    }

    fn slot(&self, slot: u32) -> Result<Slot> {
        self.slots
            .get(slot as usize)
            .copied()
            .ok_or_else(|| format!("Invalid RFD texture slot {slot}"))
    }

    pub(crate) fn register(&mut self, slot: u32, id: u32, size: [u32; 2]) -> Result<()> {
        let item = self
            .slots
            .get_mut(slot as usize)
            .ok_or_else(|| format!("Invalid RFD texture slot {slot}"))?;
        *item = Slot { id, size };
        Ok(())
    }

    pub(crate) fn select(&mut self, slot: u32) -> Result<()> {
        self.size = self.slot(slot)?.size;
        self.selected = slot as i32;
        Ok(())
    }

    pub(super) fn lookup(&self, slot: u32) -> Result<u32> {
        Ok(self.slot(slot)?.id)
    }

    fn movie(&mut self, full: bool) {
        self.blend = Blend::Movie;
        let z = if full { 0x04ffffff } else { 0xffffff };
        let position = super::packet::screen(0, 0, z);
        self.push(
            Geometry::Solid([ColorVertex { position, color: 0 }; 4]),
            BLEND,
        );
    }
}

impl Graphics {
    pub(super) fn queue_request(
        &mut self,
        ram: &mut Memory<'_>,
        service: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<()> {
        match service {
            op::PacketRegister => self.queue.register(a, b, [c, d])?,
            op::PacketBind => {
                let base = std::mem::offset_of!(super::Device, textures) as u32;
                ram.write(b + base + 4 * c, bytemuck::bytes_of(&self.queue.lookup(a)?))?;
            }
            op::PacketBlend => self.queue.blend = Blend::decode(a),
            op::PacketSelect => self.queue.select(a)?,
            op::PacketClear => self.queue.selected = -1,
            op::PacketBeginFan => self.queue.begin_fan(),
            op::PacketMovie => {
                if a as i32 > 0 {
                    self.queue.movie(b != 0);
                }
            }
            op::PacketFlush => self.queue.flush(ram, &mut self.frame, a, b)?,
            _ => self.queue.packet(ram, service, a)?,
        }
        Ok(())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::graphics::{Command, Device, Frame, packet::Sprite};
    use bytemuck::{Zeroable, bytes_of, pod_read_unaligned};

    #[test]
    fn menu_text_carries_fractional_width_and_wraps_at_the_separator() -> Result<()> {
        use crate::graphics::text::Text;
        use tenchu_assets::darkness::hud::Font;
        let mut font = Font {
            widths: [[16; 192]; 2],
            rows: [[0; 2]; 8],
        };
        font.widths[0][33] = 15;
        font.widths[0][0] = 12;
        let mut ram = Memory(&mut [0; 512]);
        ram.write(32, b"AAAA|A\0")?;
        ram.write(256, bytes_of(&[10i32, 14, 4, 0]))?;
        for (draw, fourth) in [(op::DrawText, 38.), (op::PixelText, 37.)] {
            let mut queue = Queue::default();
            Text::default().request(&mut queue, &font, &ram, draw, [32, 256, 0, 0])?;
            let positions: Vec<_> = queue
                .items
                .iter()
                .map(|item| {
                    let Geometry::Glyph(glyph) = &item.geometry else {
                        panic!("Expected glyph")
                    };
                    let [x, y, _, _] = glyph[0].position;
                    [x, y]
                })
                .collect();
            assert_eq!(
                positions,
                [
                    [10., 44.],
                    [19., 44.],
                    [28., 44.],
                    [fourth, 44.],
                    [0., 64.],
                    [7., 64.]
                ]
            );
        }
        Ok(())
    }

    #[test]
    fn sprite_uses_original_dimensions_even_if_the_texture_is_replaced_before_flush() -> Result<()>
    {
        let mut ram = Memory(&mut [0; 8192]);
        let mut device = Device::zeroed();
        device.render[67] = 1;
        device.render[66] = 0x1d01;
        ram.write(256, bytes_of(&device))?;
        let mut queue = Queue::default();
        let mut frame = Frame::default();
        queue.register(8, 77, [64, 32])?;
        queue.select(8)?;
        queue.register(8, 99, [256, 256])?;
        queue.sprite(&Sprite {
            corners: [[0x6bff, 0x790f, 0, 0], [0x6d00, 0x7a00, 1024, 0]],
            uv: [[31, 47], [1024, 512]],
            rgba: 0xaabbccdd,
            ..Sprite::zeroed()
        });
        queue.flush(&mut ram, &mut frame, 256, 0)?;
        let [Command::Draw(draw)] = &frame.commands[..] else {
            panic!("Missing sprite")
        };
        let v: [Tile; 4] = pod_read_unaligned(&draw.streams[0]);
        assert_eq!(v[0].position, [-1., 16., 0., 1.]);
        assert_eq!(v[3].position, [16., 48., 0., 1.]);
        assert_eq!(v[0].uv, [1. / 64., 2. / 32.]);
        assert_eq!(v[3].uv, [63. / 64., 31. / 32.]);
        assert_eq!(v[0].color, 0xaaddccbb);
        assert_eq!(draw.device.textures[0], 99);
        assert_eq!(draw.device.render[66], 0x1d01);
        assert_eq!(draw.queue_slot, Some(8));
        Ok(())
    }

    #[test]
    fn movie_draw_keeps_equal_depth_order_and_restores_blend_state() -> Result<()> {
        let mut ram = Memory(&mut [0; 8192]);
        let mut state = Device::zeroed();
        state.render[67] = 1;
        state.render[160] = 17;
        state.stage[0][14] = 5;
        ram.write(256, bytes_of(&state))?;
        ram.write(7000, bytes_of(&[2f32, 4., 482., 244.]))?;
        ram.write(7016, bytes_of(&[480u32, 240, 73]))?;
        let mut frame = Frame::default();
        let mut queue = Queue::default();
        let tile = |z| {
            Geometry::Textured(
                [Tile {
                    position: [0., 0., z, 1.],
                    ..Tile::zeroed()
                }; 4],
            )
        };
        queue.blend = Blend::Clamped;
        queue.push(tile(1.), BLEND);
        queue.blend = Blend::decode(0x146);
        queue.push(tile(0xffffff as f32 / 150994944.), BLEND);
        queue.movie(false);
        queue.flush(&mut ram, &mut frame, 256, 7000)?;
        let [Command::Draw(a), Command::Draw(b), Command::Draw(c)] = &frame.commands[..] else {
            panic!("Lost a layer")
        };
        assert_eq!(a.device.render[74], 0x800b);
        assert_eq!(b.device.render[59], 0);
        assert_eq!(b.device.render[160], 1);
        assert_eq!(b.device.textures[0], 73);
        assert_eq!(b.queue_slot, None);
        let v: [Tile; 4] = pod_read_unaligned(&b.streams[0]);
        assert_eq!(v[3].uv, [480., 240.]);
        assert_eq!(c.device.render[74], 0x8006);
        assert_eq!(c.device.render[160], 17);
        assert_eq!(c.device.stage[0][..2], [3, 3]);
        let after: Device = ram.read(256)?;
        assert_eq!(after.stage[0][..2], [1, 1]);
        assert_eq!(after.stage[0][14], 5);
        assert!(queue.items.is_empty());
        Ok(())
    }
}
