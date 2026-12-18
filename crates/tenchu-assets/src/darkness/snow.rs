//! Roof volumes (also used by the map) and the corners of the snow footprint.
use super::{data_offset, float};
use crate::Result;

#[derive(Clone, Copy, Default)]
pub struct Shelter {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

#[derive(Default)]
pub struct Snow {
    pub shelters: [Shelter; 10],
    pub corners: [[f32; 3]; 4],
}

impl Snow {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut snow = Self::default();
        for (i, s) in snow.shelters.iter_mut().enumerate() {
            let pos = data_offset(0x482cf0)? + i * 24;
            for j in 0..3 {
                s.min[j] = float(exe, pos + j * 8)?;
                s.max[j] = float(exe, pos + j * 8 + 4)?;
                if s.min[j] >= s.max[j] {
                    return Err("Invalid RFD snow shelter".into());
                }
            }
        }
        for (i, p) in snow.corners.iter_mut().enumerate() {
            let pos = data_offset(0x4f7120)? + i * 16;
            *p = [float(exe, pos)?, float(exe, pos + 4)?, float(exe, pos + 8)?];
        }
        Ok(snow)
    }
}
