//! Fixed-point HUD packets passed to the depth-sorted drawing queue.
use super::queue::{Geometry, Queue};
use crate::{
    effects::screen::{ColorVertex, Tile},
    host::{Memory, op},
};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::Result;

pub(crate) const SMOOTH: u32 = 8;
pub(super) const BLEND: u32 = 0x40;
pub(super) const FIXED: u32 = 0x100;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct TexturedPacket {
    pub position: [[i32; 4]; 4],
    color: [[u32; 2]; 4],
    st: [[f32; 2]; 4],
    pub uv: [[i16; 2]; 4],
    pub(crate) flags: u32,
    texture: u32,
    reserved: [u32; 2],
}

pub(crate) fn fixed(value: f32) -> i32 {
    (value * 16.) as i32
}

impl TexturedPacket {
    pub(crate) fn coordinates(&mut self, [s, t, right, bottom]: [f32; 4]) {
        self.flags &= !FIXED;
        self.st = [[s, t], [right, t], [s, bottom], [right, bottom]];
        for color in &mut self.color {
            color[1] = 1f32.to_bits();
        }
    }

    pub fn shade(&mut self, colors: [u32; 4]) {
        self.flags |= SMOOTH;
        self.color = colors.map(|rgba| [rgba, 0]);
    }

    pub fn rectangle(
        [left, top, right, bottom]: [i32; 4],
        [u, v, u2, v2]: [i16; 4],
        depth: i32,
        rgba: u32,
    ) -> Self {
        Self {
            position: [
                [left, top, depth, 0],
                [right, top, depth, 0],
                [left, bottom, depth, 0],
                [right, bottom, depth, 0],
            ],
            color: [[rgba, 0]; 4],
            uv: [[u, v], [u2, v], [u, v2], [u2, v2]],
            flags: FIXED | BLEND,
            ..Self::zeroed()
        }
    }
}

type Position = [i32; 4];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Solid {
    position: [Position; 4],
    color: [u32; 2],
    flags: u32,
}

#[derive(Clone, Copy, Default, Pod, Zeroable)]
#[repr(C)]
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Sprite {
    pub corners: [Position; 2],
    pub uv: [[i16; 2]; 2],
    pub rgba: u32,
    pub flags: u32,
    pub texture: i32,
    pub width: i32,
    pub height: i32,
    pub delay: i32,
}

impl Sprite {
    pub(crate) fn from_layout(layout: &tenchu_assets::darkness::hud::SpriteLayout) -> Self {
        let x = layout.x.wrapping_add(1728) << 4;
        let y = ((layout.y >> 1) + 1936) << 4;
        let width = i32::from(layout.width) << 4;
        let height = i32::from(layout.height >> 1) << 4;
        Self {
            corners: [
                [x, y, layout.depth, 0],
                [x.wrapping_add(width), y.wrapping_add(height), 0, 0],
            ],
            uv: [
                [layout.u << 4, layout.v << 4],
                [
                    layout.u.wrapping_add(layout.width) << 4,
                    layout.v.wrapping_add(layout.height) << 4,
                ],
            ],
            rgba: layout.rgba,
            flags: layout.flags,
            texture: layout.texture as i32,
            width,
            height,
            delay: 0,
        }
    }

    pub(crate) fn region(&mut self, [u, v, right, bottom]: [i16; 4]) {
        self.uv = [[u, v], [right, bottom]];
    }

    pub(crate) fn bounds(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.corners[0][0] = x << 4;
        self.corners[0][1] = y << 4;
        self.corners[1][0] = (x + width) << 4;
        self.corners[1][1] = (y + height) << 4;
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Rectangle {
    pub(crate) corners: [Position; 2],
    pub(crate) rgba: u32,
    pub(crate) flags: u32,
    reserved: [u32; 2],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct FanPoint {
    position: Position,
    rgba: u32,
    flags: u32,
    uv: [i16; 2],
    reserved: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct ScreenPoint {
    xyz: [f32; 3],
    color: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct TexturedPoint {
    point: ScreenPoint,
    uv: [f32; 2],
}

pub(crate) fn argb(rgba: u32) -> u32 {
    let [r, g, b, a] = rgba.to_le_bytes();
    u32::from_le_bytes([b, g, r, a])
}

pub(super) fn screen(x: i32, y: i32, z: i32) -> [f32; 4] {
    [
        (x >> 4) as f32 - 1728.,
        ((y >> 4) as f32 - 1936.) * 2. + 16.,
        z as f32 / 150994944.,
        1.,
    ]
}

fn texel(uv: [i16; 2], size: [u32; 2], last: [i32; 2]) -> [f32; 2] {
    std::array::from_fn(|i| ((i32::from(uv[i]) >> 4) - last[i]) as f32 / size[i] as f32)
}

fn bounds(points: [Position; 2]) -> [[f32; 4]; 4] {
    std::array::from_fn(|i| screen(points[i % 2][0], points[i / 2][1], points[0][2]))
}

impl ScreenPoint {
    fn vertex(self) -> ColorVertex {
        let [x, y, z] = self.xyz;
        ColorVertex {
            position: [x, y, z, 1.],
            color: self.color,
        }
    }
}

fn screen_tiles(
    [x0, y0, x1, y1]: [f32; 4],
    depth: f32,
    color: u32,
    [u0, v0, u1, v1]: [f32; 4],
) -> [Tile; 4] {
    std::array::from_fn(|i| Tile {
        position: [[x0, x1][i % 2], [y0, y1][i / 2], depth, 1.],
        color,
        uv: [[u0, u1][i % 2], [v0, v1][i / 2]],
    })
}

impl Queue {
    pub(crate) fn solid(&mut self, position: [Position; 4], color: u32, flags: u32) {
        let quad = position.map(|[x, y, _, _]| ColorVertex {
            position: screen(x, y, position[0][2]),
            color: argb(color),
        });
        self.push(Geometry::Solid(quad), flags);
    }
    pub(crate) fn rectangle(&mut self, corners: [Position; 2], rgba: u32, flags: u32) {
        let quad = bounds(corners).map(|position| ColorVertex {
            position,
            color: argb(rgba),
        });
        self.push(Geometry::Solid(quad), flags);
    }

    pub(crate) fn screen_rectangle(&mut self, [x0, y0, x1, y1]: [f32; 4], depth: f32, color: u32) {
        let quad = std::array::from_fn(|i| {
            ScreenPoint {
                xyz: [[x0, x1][i % 2], [y0, y1][i / 2], depth],
                color,
            }
            .vertex()
        });
        self.push(Geometry::Solid(quad), SMOOTH | BLEND);
    }

    pub(crate) fn screen_gradient(
        &mut self,
        bounds: [f32; 4],
        depth: f32,
        colors: [u32; 2],
        uv: [f32; 4],
    ) {
        let mut tiles = screen_tiles(bounds, depth, colors[0], uv);
        tiles[1].color = colors[1];
        tiles[3].color = colors[1];
        self.push(Geometry::Textured(tiles), SMOOTH | BLEND);
    }

    pub(crate) fn screen_sprite(&mut self, bounds: [f32; 4], depth: f32, color: u32, uv: [f32; 4]) {
        self.push(
            Geometry::Textured(screen_tiles(bounds, depth, color, uv)),
            SMOOTH | BLEND,
        );
    }

    pub(super) fn glyph(&mut self, bounds: [f32; 4], depth: f32, color: u32, uv: [f32; 4]) {
        self.push(
            Geometry::Glyph(screen_tiles(bounds, depth, color, uv)),
            SMOOTH | BLEND,
        );
    }

    pub(crate) fn screen_quad(
        &mut self,
        positions: [[f32; 2]; 4],
        depth: f32,
        color: u32,
        [u0, v0, u1, v1]: [f32; 4],
    ) {
        self.screen_tile(
            positions,
            depth,
            color,
            [[u0, v0], [u1, v0], [u0, v1], [u1, v1]],
        );
    }
    pub(crate) fn screen_tile(
        &mut self,
        positions: [[f32; 2]; 4],
        depth: f32,
        color: u32,
        uv: [[f32; 2]; 4],
    ) {
        let tiles = std::array::from_fn(|i| Tile {
            position: [positions[i][0], positions[i][1], depth, 1.],
            color,
            uv: uv[i],
        });
        self.push(Geometry::Textured(tiles), SMOOTH | BLEND);
    }

    pub(crate) fn textured(&mut self, packet: &TexturedPacket, shaded: bool) {
        let tiles = std::array::from_fn(|i| {
            let [x, y, _, _] = packet.position[i];
            let uv = if shaded && packet.flags & FIXED == 0 {
                let q = f32::from_bits(packet.color[i][1]);
                packet.st[i].map(|v| v / q)
            } else {
                texel(packet.uv[i], self.size, [0; 2])
            };
            Tile {
                position: screen(x, y, packet.position[0][2]),
                color: argb(packet.color[if shaded { i } else { 0 }][0]),
                uv,
            }
        });
        self.push(Geometry::Textured(tiles), packet.flags);
    }

    pub(crate) fn sprite(&mut self, packet: &Sprite) {
        self.push(Geometry::Textured(self.sprite_tiles(packet)), packet.flags);
    }

    pub(crate) fn digit(&mut self, packet: &Sprite) {
        self.push(Geometry::Glyph(self.sprite_tiles(packet)), packet.flags);
    }

    fn sprite_tiles(&self, packet: &Sprite) -> [Tile; 4] {
        let positions = bounds(packet.corners);
        let first = texel(packet.uv[0], self.size, [0; 2]);
        let last = texel(packet.uv[1], self.size, [1; 2]);
        std::array::from_fn(|i| Tile {
            position: positions[i],
            color: argb(packet.rgba),
            uv: [[first[0], last[0]][i % 2], [first[1], last[1]][i / 2]],
        })
    }

    pub(crate) fn begin_fan(&mut self) {
        self.fan.clear();
    }

    pub(crate) fn fan_vertex(&mut self, [x, y, z]: [i32; 3], uv: [i16; 2], rgba: u32) {
        self.fan_point(FanPoint {
            position: [x, y, z, 0],
            rgba,
            flags: FIXED | BLEND,
            uv,
            reserved: 0,
        });
    }

    fn fan_point(&mut self, point: FanPoint) {
        let [x, y, z, _] = point.position;
        let tile = Tile {
            position: screen(x, y, z),
            color: argb(point.rgba),
            uv: texel(point.uv, self.size, [0, 1]),
        };
        if self.fan.len() < 2 {
            self.fan.push(tile);
        } else if self.push(
            Geometry::Triangle([self.fan[0], self.fan[1], tile]),
            point.flags,
        ) {
            self.fan[1] = tile;
        }
    }

    pub(super) fn packet(&mut self, ram: &Memory<'_>, service: u32, at: u32) -> Result<()> {
        if self.full() && !(service == op::PacketFan && self.fan.len() < 2) {
            return Ok(());
        }
        match service {
            op::PacketTextured | op::PacketShaded => {
                self.textured(&ram.read(at)?, service == op::PacketShaded)
            }
            op::PacketSprite => self.sprite(&ram.read(at)?),
            op::PacketFan => self.fan_point(ram.read(at)?),
            op::PacketSolid => {
                let packet: Solid = ram.read(at)?;
                self.solid(packet.position, packet.color[0], packet.flags);
            }
            op::PacketRect => {
                let packet: Rectangle = ram.read(at)?;
                self.rectangle(packet.corners, packet.rgba, packet.flags);
            }
            op::PacketScreen => {
                let quad = ram.read::<[ScreenPoint; 4]>(at)?.map(ScreenPoint::vertex);
                self.push(Geometry::Solid(quad), SMOOTH | BLEND);
            }
            op::PacketScreenSprite => {
                let tiles = ram.read::<[TexturedPoint; 4]>(at)?.map(|p| Tile {
                    position: p.point.vertex().position,
                    color: p.point.color,
                    uv: p.uv,
                });
                self.push(Geometry::Textured(tiles), SMOOTH | BLEND);
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}
