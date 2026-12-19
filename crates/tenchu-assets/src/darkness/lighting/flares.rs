//! Lens flare cards, effect joints and wand offsets in the executable.
use super::{data_offset, float};
use crate::{Result, i16_le, slice, u32_le};

pub struct Layer {
    pub radius: f32,
    pub color: u32,
    pub distance: f32,
    pub uv: [f32; 4],
    pub subtract: bool,
}

pub struct Flares {
    pub patterns: Vec<Vec<Layer>>,
    pub sun: Vec<Layer>,
    pub river: Vec<Layer>,
    pub healing: [u16; 8],
    pub skull: [u16; 11],
    pub aura: [u16; 14],
    pub breath: [f32; 4],
    pub corners: [[f32; 4]; 4],
    pub velocity: [[f32; 4]; 4],
}

fn layers(data: &[u8], address: u32, count: usize, stride: usize) -> Result<Vec<Layer>> {
    let start = data_offset(address)?;
    if count > 32 {
        return Err("Invalid RFD flare layer count".into());
    }
    let tiles = data_offset(0x481b78)?;
    slice(data, start, count * stride)?
        .chunks_exact(stride)
        .map(|row| {
            let index = if stride == 12 { row[8] } else { row[12] };
            if index >= 4 {
                return Err("Invalid RFD flare tile".into());
            }
            let tile = tiles + 8 * usize::from(index);
            let mut uv = [0.; 4];
            for (i, value) in uv.iter_mut().enumerate() {
                *value = f32::from(i16_le(data, tile + 2 * i)?) / 4096.;
            }
            Ok(Layer {
                radius: u32_le(row, 0)? as i32 as f32,
                color: u32_le(row, 4)?,
                distance: if stride == 12 { 0. } else { float(row, 8)? },
                uv,
                subtract: stride == 20 && row[13] == 1,
            })
        })
        .collect()
}

fn joints<const N: usize>(data: &[u8], address: u32) -> Result<[u16; N]> {
    let mut joints = [0; N];
    let start = data_offset(address)?;
    for (i, joint) in joints.iter_mut().enumerate() {
        *joint = i16_le(data, start + i * 2)? as u16;
    }
    Ok(joints)
}

fn vectors<const N: usize>(data: &[u8], address: u32) -> Result<[[f32; 4]; N]> {
    let start = data_offset(address)?;
    let mut values = [[0.; 4]; N];
    for (i, v) in values.iter_mut().flatten().enumerate() {
        *v = float(data, start + i * 4)?;
    }
    Ok(values)
}

impl Flares {
    pub fn read(data: &[u8]) -> Result<Self> {
        let table = data_offset(0x482360)?;
        let patterns = slice(data, table, 11 * 8)?
            .chunks_exact(8)
            .map(|row| layers(data, u32_le(row, 0)?, u32_le(row, 4)? as usize, 20))
            .collect::<Result<_>>()?;
        Ok(Self {
            healing: joints(data, 0x4818b8)?,
            skull: joints(data, 0x482a3c)?,
            aura: joints(data, 0x4828d0)?,
            breath: vectors::<1>(data, 0x4828ec)?[0],
            corners: vectors(data, 0x4818c8)?,
            velocity: vectors(data, 0x481908)?,
            patterns,
            sun: layers(data, 0x4823b8, 11, 16)?,
            river: layers(data, 0x4fa9d0, 3, 12)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flare_indices_select_the_disc_tile_and_respect_table_bounds() {
        let tile = data_offset(0x481b78).unwrap() + 3 * 8;
        let row = data_offset(0x481bb8).unwrap();
        let mut data = vec![0; row + 20];
        data[tile..tile + 2].copy_from_slice(&2048_i16.to_le_bytes());
        data[row + 12] = 3;
        data[row + 13] = 1;
        let pattern = layers(&data, 0x481bb8, 1, 20).unwrap();
        assert!(pattern[0].subtract);
        assert_eq!(pattern[0].uv[0], 0.5);
        data[row + 12] = 4;
        assert!(layers(&data, 0x481bb8, 1, 20).is_err());
        assert!(layers(&data, 0x481bb8, usize::MAX, 20).is_err());
    }
}
