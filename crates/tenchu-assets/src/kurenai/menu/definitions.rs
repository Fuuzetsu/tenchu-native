use super::*;
use crate::kurenai::ui::{Blend, Quad};

#[derive(Debug, Clone, Copy, Default)]
pub struct Definition {
    pub x: i32,
    pub y: i32,
    pub z: u32,
    pub uv: [i16; 4],
    pub page: usize,
    pub color: [u8; 4],
    pub flags: u32,
}

impl Definition {
    pub fn quad(self, art: &Art) -> Quad {
        self.at(art, self.x, self.y)
    }

    pub fn at(self, art: &Art, x: i32, y: i32) -> Quad {
        self.uploaded(art.page(self.page), x, y)
    }

    pub fn uploaded(self, page: usize, x: i32, y: i32) -> Quad {
        let [u, v, r, b] = self.uv.map(i32::from);
        let h = (b - v + 1) >> 1;
        let xy = [x, y >> 1, x + r - u + 1, (y >> 1) + h].map(|i| i as f32);
        let uv = self.uv.map(|i| f32::from(i) + 0.5);
        Quad::rect(
            page,
            xy,
            uv,
            self.color,
            if self.flags & 0x40 != 0 {
                Blend::Alpha
            } else {
                Blend::Opaque
            },
        )
    }
}

pub struct OptionGraphics {
    pub backdrop: [Definition; 2],
    pub rows: [Definition; 10],
    pub selected: [Definition; 6],
    pub help: [Definition; 8],
    pub first: [Definition; 6],
    pub first_toggle: [Definition; 4],
    pub sound: [Definition; 9],
    pub sound_selected: [Definition; 4],
    pub sound_toggle: [Definition; 6],
    pub display: [Definition; 7],
    pub display_selected: [Definition; 4],
    pub display_toggle: [Definition; 12],
    pub brightness: Definition,
    pub controls: [Definition; 14],
    pub controls_toggle: [Definition; 18],
    pub memory: [Definition; 9],
    pub memory_selected: [Definition; 3],
    pub memory_toggle: [Definition; 4],
    pub card: [Definition; 41],
    pub save: [Definition; 3],
    pub tutorial: [Definition; 3],
    pub brackets: [[[i32; 2]; 2]; 3],
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn definitions<const N: usize>(&self, at: usize) -> Result<[Definition; N]> {
        let mut graphics = [Definition::default(); N];
        for (sprite, row) in graphics
            .iter_mut()
            .zip(self.table(at, 32 * N)?.chunks_exact(32))
        {
            *sprite = Definition {
                x: u32_le(row, 0)? as i32,
                y: u32_le(row, 4)? as i32,
                z: u32_le(row, 8)?,
                uv: [
                    i16_le(row, 12)?,
                    i16_le(row, 14)?,
                    i16_le(row, 16)?,
                    i16_le(row, 18)?,
                ],
                page: u32_le(row, 20)? as usize,
                color: u32_le(row, 24)?.to_le_bytes(),
                flags: u32_le(row, 28)?,
            };
        }
        Ok(graphics)
    }

    pub(super) fn option_graphics(&self) -> Result<OptionGraphics> {
        let mut brackets = [[[0; 2]; 2]; 3];
        let positions = self.table(0x36ce60, 48)?;
        for (i, x) in brackets.iter_mut().flatten().flatten().enumerate() {
            *x = u32_le(positions, i * 4)? as i32;
        }
        // SprPosSet stores a width and height here instead of the inclusive
        // bottom-right UV used by the rest of the option sprites.
        let mut card = self.definitions(0x2c1300)?;
        for row in &mut card {
            let [u, v, width, height] = row.uv;
            if row.page >= 9
                || u < 0
                || v < 0
                || width < 1
                || height < 1
                || i32::from(u) + i32::from(width) > 512
                || i32::from(v) + i32::from(height) > 480
            {
                return Err("Invalid Kurenai card message rectangle".into());
            }
            row.uv = [u, v, u + width - 1, v + height - 1];
        }
        Ok(OptionGraphics {
            card,
            backdrop: self.definitions(0x36bdc0)?,
            rows: self.definitions(0x36be00)?,
            selected: self.definitions(0x36bf40)?,
            help: self.definitions(0x36c000)?,
            first: self.definitions(0x36c100)?,
            first_toggle: self.definitions(0x36c1c0)?,
            sound: self.definitions(0x36c240)?,
            sound_selected: self.definitions(0x36c360)?,
            sound_toggle: self.definitions(0x36c3e0)?,
            display: self.definitions(0x36c4a0)?,
            display_selected: self.definitions(0x36c580)?,
            display_toggle: self.definitions(0x36c600)?,
            brightness: self.definitions::<1>(0x36c780)?[0],
            controls: self.definitions(0x36c7a0)?,
            controls_toggle: self.definitions(0x36c960)?,
            memory: self.definitions(0x36cba0)?,
            memory_selected: self.definitions(0x36ccc0)?,
            memory_toggle: self.definitions(0x36cd20)?,
            save: self.definitions(0x36cda0)?,
            tutorial: self.definitions(0x36ce00)?,
            brackets,
        })
    }
}

pub struct MissionGraphics {
    pub backdrop: [Definition; 4],
    pub panels: [Definition; 3],
    pub difficulty: [Definition; 6],
    pub level: [Definition; 3],
    pub point: [Definition; 18],
    pub arrow: [Definition; 6],
    pub wheel: [Definition; 6],
    pub player: [Definition; 2],
    pub face: [Definition; 6],
    pub warning: Definition,
    pub mission: [Definition; 36],
    pub layout: [Definition; 4],
    pub rank: [Definition; 12],
    pub preview: [Definition; 8],
    pub stage: [Definition; 9],
    pub first: Definition,
    pub wheel_offset: [[i32; 4]; 2],
    pub map_x: [f32; 2],
    pub mist: [Quad; 12],
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn mission_graphics(&self) -> Result<MissionGraphics> {
        let offsets = self.table(0x36bda0, 32)?;
        let mut wheel_offset = [[0; 4]; 2];
        for (i, n) in wheel_offset.iter_mut().flatten().enumerate() {
            *n = u32_le(offsets, i * 4)? as i32;
        }
        let x = self.table(0x4627a0, 8)?;
        let mut mist = [Quad::rect(30, [0.; 4], [0.; 4], [0; 4], Blend::Alpha); 12];
        for (i, (q, row)) in mist
            .iter_mut()
            .zip(self.table(0x36ba80, 32 * 12)?.chunks_exact(32))
            .enumerate()
        {
            let l = u32_le(row, 0)? as i32;
            let r = u32_le(row, 4)? as i32;
            let t = u32_le(row, 8)? as i32;
            let b = u32_le(row, 12)? as i32;
            let uv = [
                i16_le(row, 16)?,
                i16_le(row, 18)?,
                i16_le(row, 20)?,
                i16_le(row, 22)?,
            ];
            *q = Quad::rect(
                30,
                [l, t >> 1, r, b >> 1].map(|v| v as f32),
                uv.map(|v| f32::from(v) + 0.5),
                [128; 4],
                // The nearer six strips write Z before the second drift.
                Blend::DepthAlpha(if i < 6 { 0x59 } else { 0x57 }),
            );
            let a = u32_le(row, 24)?.to_le_bytes();
            let b = u32_le(row, 28)?.to_le_bytes();
            q.color = [a, b, a, b];
            if i % 2 == 1 {
                q.color[0][3] = 0;
                q.color[1][3] = 0;
            }
        }
        Ok(MissionGraphics {
            backdrop: self.definitions(0x36ab00)?,
            panels: self.definitions(0x36ab80)?,
            difficulty: self.definitions(0x36abe0)?,
            level: self.definitions(0x36aca0)?,
            point: self.definitions(0x36ad00)?,
            arrow: self.definitions(0x36af40)?,
            wheel: self.definitions(0x36b000)?,
            player: self.definitions(0x36b0c0)?,
            face: self.definitions(0x36b100)?,
            warning: self.definitions::<1>(0x36b1c0)?[0],
            mission: self.definitions(0x36b1e0)?,
            layout: self.definitions(0x36b660)?,
            rank: self.definitions(0x36b6e0)?,
            preview: self.definitions(0x36b860)?,
            stage: self.definitions(0x36b960)?,
            first: self.definitions::<1>(0x36bd80)?[0],
            wheel_offset,
            map_x: [float(x, 0)?, float(x, 4)?],
            mist,
        })
    }
}
