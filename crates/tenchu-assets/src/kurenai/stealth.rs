//! Ranbu and X-ray overlays in the SLPS-25384 character sequences.
use super::Assets;
use crate::{ReadAt, Result, darkness::float, u16_le, u32_le};

#[derive(Debug, Clone, Copy, Default)]
pub struct Tile {
    pub width: f32,
    pub height: f32,
    pub origin: [[f32; 2]; 3],
    pub scale: f32,
    pub timers: [i16; 4],
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Base {
    pub size: [f32; 2],
    pub origin: [f32; 2],
    pub rate: f32,
}

#[derive(Debug)]
pub struct Tables {
    pub tiles: [Tile; 44],
    pub sequences: [[i16; 4]; 25],
    pub enemies: [[i32; 9]; 14],
    pub xray: [Base; 8],
}

impl<S: ReadAt> Assets<S> {
    pub fn stealth_tables(&self) -> Result<Tables> {
        let centers = |address| -> Result<[f32; 2]> {
            let p = self.table(address, 4)?;
            Ok([
                f32::from(u16_le(p, 0)?) / 16.,
                f32::from(u16_le(p, 2)?) / 16.,
            ])
        };
        let shorts = |address| -> Result<[i16; 4]> {
            let row = self.table(address, 8)?;
            Ok(std::array::from_fn(|i| {
                i16::from_le_bytes([row[i * 2], row[i * 2 + 1]])
            }))
        };
        let mut tiles = [Tile::default(); 44];
        for (i, tile) in tiles.iter_mut().enumerate() {
            let address = 0x3e03b0 + i * 16;
            let row = self.table(address, 16)?;
            *tile = Tile {
                width: float(row, 0)?,
                height: float(row, 4)?,
                origin: [
                    centers(address + 8)?,
                    centers(0x3e0680 + i * 4)?,
                    centers(0x3e0740 + i * 4)?,
                ],
                scale: float(row, 12)?,
                timers: shorts(0x3e08d0 + i * 8)?,
            };
        }
        let mut sequences = [[0; 4]; 25];
        for (i, ids) in sequences.iter_mut().enumerate() {
            *ids = shorts(0x3e0800 + i * 8)?;
            if ids.iter().any(|&id| !(-1..44).contains(&id)) {
                return Err(format!("Invalid Kurenai Ranbu layer in sequence {i}"));
            }
        }
        let mut enemies = [[0; 9]; 14];
        for (i, id) in enemies.iter_mut().flatten().enumerate() {
            *id = u32_le(self.table(0x3e0a30 + i * 4, 4)?, 0)? as i32;
        }
        // createXrayDisp clamps the older layouts 8..14 back to zero.
        let mut xray = [Base::default(); 8];
        for (i, base) in xray.iter_mut().enumerate() {
            let f = |address| float(self.table(address + i * 4, 4)?, 0);
            let tex = |address| -> Result<f32> {
                Ok(u32_le(self.table(address + i * 4, 4)?, 0)? as f32 / 16.)
            };
            base.size = [f(0x367050)?, f(0x367090)?];
            base.origin = [tex(0x3670d0)?, tex(0x367110)?];
            base.rate = f32::from(u16_le(self.table(0x367150 + i * 2, 2)?, 0)?);
        }
        Ok(Tables {
            tiles,
            sequences,
            enemies,
            xray,
        })
    }
}
