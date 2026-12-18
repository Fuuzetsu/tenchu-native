//! Stage lighting data in the verified Return from Darkness executable.
use super::{data_offset, float};
use crate::{Result, u32_le};

#[derive(Clone, Copy, Debug, Default)]
pub struct Patch {
    pub min_y: i32,
    pub max_y: i32,
    pub corners: [[f32; 3]; 4],
}

impl Patch {
    fn read(exe: &[u8], at: usize) -> Result<Self> {
        let mut corners = [[0.; 3]; 4];
        for (i, p) in corners.iter_mut().enumerate() {
            let offset = at + 8 + 16 * i;
            *p = [
                float(exe, offset)?,
                float(exe, offset + 4)?,
                float(exe, offset + 8)?,
            ];
        }
        Ok(Self {
            min_y: u32_le(exe, at)? as i32,
            max_y: u32_le(exe, at + 4)? as i32,
            corners,
        })
    }
}

#[derive(Default)]
pub struct Patches {
    stages: [Vec<Patch>; 27],
    pub raised: [[f32; 5]; 3],
}

impl Patches {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut result = Self::default();
        for (stage, address, count) in [
            (0, 0x4b60d8, 7),
            (1, 0x4b6bc8, 37),
            (2, 0x4b82c8, 1),
            (3, 0x4b9a58, 11),
            (4, 0x4ba210, 1),
            (5, 0x4bbe20, 27),
            (6, 0x4bd170, 1),
            (7, 0x4be438, 7),
            (17, 0x4bf510, 2),
            (26, 0x4bf728, 10),
        ] {
            let at = data_offset(address)?;
            result.stages[stage] = (0..count)
                .map(|i| Patch::read(exe, at + 72 * i))
                .collect::<Result<_>>()?;
        }
        let at = data_offset(0x4b89c0)?;
        for (i, component) in result.raised.iter_mut().flatten().enumerate() {
            *component = float(exe, at + 4 * i)?;
        }
        Ok(result)
    }
    pub fn stage(&self, stage: usize) -> &[Patch] {
        self.stages.get(stage).map_or(&[], Vec::as_slice)
    }
}
