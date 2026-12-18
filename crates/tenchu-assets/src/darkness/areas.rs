//! Per-stage tables in the Xbox executable's data section.
use super::{data_offset, float};
use crate::{Result, u32_le};

pub struct Regions {
    pub garden: [u32; 19],
    pub passages: [[f32; 6]; 2],
}

impl Regions {
    pub fn read(executable: &[u8]) -> Result<Self> {
        // The signed map value -1 selects the last word of the preceding
        // stage 5 draw mask table.
        let mut garden = [0; 19];
        let masks = data_offset(0x4bbc98)?;
        for (index, value) in garden.iter_mut().enumerate() {
            *value = u32_le(executable, masks - 4 + 4 * index)?;
        }
        let mut passages = [[0.; 6]; 2];
        let boxes = data_offset(0x4be288)?;
        for (index, value) in passages.iter_mut().flatten().enumerate() {
            *value = float(executable, boxes + index * 4)?;
        }
        Ok(Self { garden, passages })
    }
}
