//! Stage seven vent and door positions in DEFAULT.XBE.
use super::positions;
use crate::Result;

type Point = [f32; 4];

pub struct Sites {
    pub channels: [Point; 16],
    pub pipes: [Point; 17],
    pub lava: [Point; 10],
    pub doors: [Point; 10],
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
