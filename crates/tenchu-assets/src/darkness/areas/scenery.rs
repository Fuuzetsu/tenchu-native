//! Stationary props and the shutters that move during a room change.
use super::super::{data_offset, float};
use crate::{Result, slice, u32_le};

#[derive(Clone, Copy, Default)]
pub struct Model {
    pub file: u32,
    pub at: [f32; 4],
    pub mask: u32,
}

#[derive(Clone, Copy, Default)]
pub struct Shutter {
    pub model: Model,
    pub area: u8,
    pub floor: f32,
}

pub struct Scenery {
    pub port: [Model; 4],
    pub castle: [Model; 2],
    pub ornaments: [Model; 2],
    pub screens: [Model; 4],
    pub lock: Model,
    pub fences: [Model; 3],
    pub grass: [Model; 6],
    pub shutters: [Shutter; 2],
    pub gates: [[f32; 3]; 3],
    pub stone: [[f32; 3]; 2],
    pub prison: [[f32; 3]; 2],
}

impl Scenery {
    pub(super) fn read(exe: &[u8]) -> Result<Self> {
        fn points<const N: usize>(exe: &[u8], address: u32) -> Result<[[f32; 3]; N]> {
            let mut out = [[0.; 3]; N];
            let start = data_offset(address)?;
            for (i, f) in out.iter_mut().flatten().enumerate() {
                *f = float(exe, start + 4 * i)?;
            }
            Ok(out)
        }
        fn models<const N: usize>(
            exe: &[u8],
            files: u32,
            address: u32,
            stride: usize,
        ) -> Result<[Model; N]> {
            let mut row = [Model::default(); N];
            for (i, model) in row.iter_mut().enumerate() {
                model.file = if files < 543 {
                    files + i as u32
                } else {
                    u32_le(exe, data_offset(files)? + 4 * i)?
                };
                let start = data_offset(address)? + stride * i;
                let pos = start + if matches!(stride, 16 | 48) { 0 } else { 4 };
                for (j, v) in model.at.iter_mut().enumerate() {
                    *v = float(exe, pos + 4 * j)?;
                }
                if stride == 24 {
                    model.mask = u32_le(exe, start + 20)?;
                }
            }
            Ok(row)
        }
        let mut shutters = [Shutter::default(); 2];
        for (i, model) in models::<2>(exe, 0x4b7e18, 0x4b7e20, 48)?
            .into_iter()
            .enumerate()
        {
            let start = data_offset(0x4b7e20)? + 48 * i;
            shutters[i] = Shutter {
                model,
                area: slice(exe, start + 44, 1)?[0],
                floor: float(exe, start + 20)?,
            };
        }
        Ok(Self {
            port: models(exe, 0x4b6ab8, 0x4b6ac8, 20)?,
            castle: models(exe, 0x4b7de8, 0x4b7df0, 20)?,
            ornaments: models(exe, 0x4b8280, 0x4b828c, 20)?,
            screens: models(exe, 0x4b9870, 0x4b9880, 24)?,
            lock: models::<1>(exe, 325, 0x4ba1e4, 20)?[0],
            fences: models(exe, 425, 0x4bebc4, 16)?,
            grass: models(exe, 0x4bf698, 0x4bf6b0, 20)?,
            shutters,
            gates: points(exe, 0x4b9dc8)?,
            stone: points(exe, 0x4bfe10)?,
            prison: points(exe, 0x4c01e4)?,
        })
    }
}
