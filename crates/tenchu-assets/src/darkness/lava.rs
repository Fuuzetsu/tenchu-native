//! Stage seven vent and door positions in DEFAULT.XBE.
use super::{data_offset, float};
use crate::Result;

type Point = [f32; 4];

pub struct Sites {
    pub channels: [Point; 16],
    pub pipes: [Point; 17],
    pub lava: [Point; 10],
    pub doors: [Point; 10],
}

fn positions<const N: usize>(exe: &[u8], address: u32) -> Result<[Point; N]> {
    let mut output = [[0.; 4]; N];
    let base = data_offset(address)?;
    for (i, value) in output.iter_mut().flatten().enumerate() {
        *value = float(exe, base + 4 * i)?;
    }
    Ok(output)
}

impl Sites {
    pub fn read(exe: &[u8]) -> Result<Self> {
        Ok(Self {
            channels: positions(exe, 0x480ea8)?,
            pipes: positions(exe, 0x480fa8)?,
            lava: positions(exe, 0x4810b8)?,
            doors: positions(exe, 0x481158)?,
        })
    }
}
