//! Fixed-point HUD packets passed to the depth-sorted drawing queue.
use bytemuck::{Pod, Zeroable};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct TexturedPacket {
    position: [[i32; 4]; 4],
    color: [[u32; 2]; 4],
    st: [[f32; 2]; 4],
    uv: [[i16; 2]; 4],
    flags: u32,
    texture: u32,
    reserved: [u32; 2],
}

impl TexturedPacket {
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
            flags: 0x100 | 0x40,
            ..Self::zeroed()
        }
    }
}
