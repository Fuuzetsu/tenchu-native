//! Map layouts, shared cursor triangles and GTEX upload slots from SLPS-25384.
use super::Assets;
use crate::{ReadAt, Result, darkness::float, u16_le, u32_le};

pub struct Piece {
    pub slot: usize,
    pub uv: [f32; 4],
    pub size: [f32; 2],
    pub offset: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Transform {
    pub offset: [f32; 2],
    pub origin: [f32; 2],
    pub scale: [f32; 2],
}

impl Transform {
    pub fn project(&self, [x, z]: [f32; 2]) -> [f32; 2] {
        [
            self.origin[0] + x * self.scale[0] + self.offset[0],
            self.origin[1] + z * self.scale[1] + self.offset[1],
        ]
    }
}

pub struct Layout {
    pub pieces: Vec<Piece>,
    pub transform: Transform,
    pub cursor: [[f32; 2]; 6],
}

fn pair(bytes: &[u8], at: usize) -> Result<[f32; 2]> {
    Ok([
        u16_le(bytes, at)? as i16 as f32,
        u16_le(bytes, at + 2)? as i16 as f32,
    ])
}

impl<S: ReadAt> Assets<S> {
    pub fn minimap(&self, episode: u8) -> Result<Option<Layout>> {
        let index = match episode {
            0..=17 => usize::from(episode),
            32 => 18,
            _ => return Ok(None),
        };
        let row = self.table(0x3d0780 + index * 36, 36)?;
        let count = u32_le(row, 0)? as usize;
        let entries = self.object(u32_le(row, 4)? as usize, 14)?;
        if entries.len() != count || !(1..=9).contains(&count) {
            return Err(format!("Invalid Kurenai map layout for episode {episode}"));
        }
        let mut pieces = Vec::with_capacity(count);
        for entry in entries {
            let [u, v] = pair(entry, 2)?.map(|v| v / 16.);
            let [w, h] = pair(entry, 6)?;
            pieces.push(Piece {
                slot: usize::from(u16_le(entry, 0)?),
                uv: [u, v, u + (w - 1.), v + (h - 1.)],
                size: [w, h],
                offset: pair(entry, 10)?,
            });
        }
        let mut cursor = [[0.; 2]; 6];
        for (point, vertex) in cursor
            .iter_mut()
            .zip(self.table(0x3d0a40, 96)?.chunks_exact(16))
        {
            *point = [float(vertex, 0)?, float(vertex, 8)?];
        }
        Ok(Some(Layout {
            pieces,
            transform: Transform {
                offset: pair(row, 8)?,
                origin: [float(row, 28)?, float(row, 32)?],
                scale: [float(row, 20)?, float(row, 24)?],
            },
            cursor,
        }))
    }
}
