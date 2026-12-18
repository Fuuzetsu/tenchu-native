//! Rain and leaf geometry, texture coordinates and model attachments in DEFAULT.XBE.
use super::{data_offset, float};
use crate::{Result, u16_le};

#[derive(Default)]
pub struct Rain {
    pub corners: [[f32; 3]; 4],
    pub columns: [f32; 2],
    pub rings: [[f32; 2]; 4],
    pub bones: [[u32; 2]; 16],
    pub tiles: [[[f32; 2]; 4]; 5],
}

impl Rain {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut rain = Self::default();
        let coordinate = |base, index| -> Result<f32> {
            let n = u16_le(exe, data_offset(base)? + 2 * index)?;
            if n > 4096 {
                return Err("Invalid RFD rain texture coordinate".into());
            }
            Ok(f32::from(n) / 4096.)
        };
        for (i, corner) in rain.corners.iter_mut().enumerate() {
            let pos = data_offset(0x482c98)? + i * 16;
            *corner = [float(exe, pos)?, float(exe, pos + 4)?, float(exe, pos + 8)?];
            rain.rings[i] = [coordinate(0x482cdc, i)?, coordinate(0x482ce4, i)?];
        }
        for (i, u) in rain.columns.iter_mut().enumerate() {
            *u = coordinate(0x482cd8, i)?;
        }
        for (i, joint) in rain.bones.iter_mut().flatten().enumerate() {
            *joint = u16_le(exe, data_offset(0x4ee490)? + i * 2)?.into();
            if *joint >= 34 {
                return Err("Invalid RFD rain attachment".into());
            }
        }
        for (i, value) in rain.tiles.iter_mut().flatten().flatten().enumerate() {
            *value = coordinate(0x4ee4d0, i)?;
        }
        Ok(rain)
    }
}
