//! Rotations of the three blood mark tiles in the common effect atlas.
use super::data_offset;
use crate::{Result, u16_le};

#[derive(Default)]
pub struct Tiles {
    pub axes: [[[u16; 12]; 4]; 2],
}

impl Tiles {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut tiles = Self::default();
        for (table, base) in tiles.axes.iter_mut().zip([0x45ac98, 0x45acf8]) {
            for (i, value) in table.iter_mut().flatten().enumerate() {
                *value = u16_le(exe, data_offset(base)? + i * 2)?;
            }
        }
        Ok(tiles)
    }
    pub fn uv(&self, tile: usize) -> [[f32; 2]; 4] {
        std::array::from_fn(|i| {
            std::array::from_fn(|axis| (f32::from(self.axes[axis][i][tile] >> 4) + 0.5) / 256.)
        })
    }
}
