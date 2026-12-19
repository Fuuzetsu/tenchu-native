//! Object groups refer to material by type, and to the intact model and
//! broken pieces by variant. Their tables have different lengths.
use super::super::{data_offset, float};
use crate::{Result, u16_le, u32_le};

#[derive(Default, Clone, Copy)]
pub struct Stalk {
    pub position: [f32; 4],
    pub variety: u32,
    pub offsets: [u32; 3],
}
#[derive(Default, Clone, Copy)]
pub struct Pieces {
    pub count: u32,
    pub files: [u32; 10],
    pub offsets: [u32; 10],
}
#[derive(Default, Clone, Copy)]
pub struct Material {
    pub hits: [u16; 6],
    pub files: [u32; 5],
    pub shards: [Pieces; 5],
}
pub struct Breakables {
    village: Material,
    caverns: Material,
    mansion: Material,
    temple: Material,
    pub stalks: [Stalk; 10],
    pub bamboo: [u32; 30],
    pub splinters: [u32; 18],
    pub splinter_offsets: [u32; 18],
    pub local: [[f32; 4]; 18],
    pub switch: [f32; 4],
    pub wall: [f32; 4],
}
fn words<const N: usize>(exe: &[u8], address: u32) -> Result<[u32; N]> {
    let start = data_offset(address)?;
    let mut row = [0; N];
    for (i, n) in row.iter_mut().enumerate() {
        *n = u32_le(exe, start + 4 * i)?;
    }
    Ok(row)
}
fn position(exe: &[u8], address: u32) -> Result<[f32; 4]> {
    let mut p = [0.; 4];
    for (i, x) in p.iter_mut().enumerate() {
        *x = float(exe, data_offset(address)? + 4 * i)?;
    }
    Ok(p)
}
impl Material {
    fn read(
        exe: &[u8],
        stage: u32,
        types: usize,
        files: u32,
        fragments: u32,
        runs: &[u32],
    ) -> Result<Self> {
        let mut m = Self::default();
        let hits = data_offset(u32_le(exe, data_offset(0x4a9150)? + 4 * stage as usize)?)?;
        for (i, v) in m.hits[..types].iter_mut().enumerate() {
            *v = u16_le(exe, hits + 2 * i)?;
        }
        for (i, &record) in runs.iter().enumerate() {
            m.files[i] = u32_le(exe, data_offset(files)? + 4 * i)?;
            if record == 0 {
                continue;
            }
            let p = &mut m.shards[i];
            let start = data_offset(record)?;
            p.count = u32_le(exe, start)?;
            let width = if stage == 4 { 8 } else { 10 };
            if p.count != width as u32 {
                return Err("Invalid RFD shard count".into());
            }
            for j in 0..width {
                p.files[j] = u32_le(exe, data_offset(fragments)? + (width * i + j) * 4)?;
                // The runtime indexes from the count itself, even for piece zero.
                p.offsets[j] = u32_le(exe, start + 4 * j)?;
            }
        }
        Ok(m)
    }
}
impl Breakables {
    pub(super) fn read(exe: &[u8]) -> Result<Self> {
        let mut stalks = [Stalk::default(); 10];
        for (i, stalk) in stalks.iter_mut().enumerate() {
            let base = 0x4b67c8 + 32 * i as u32;
            let variety = u32_le(exe, data_offset(base)? + 28)?;
            if variety >= 6 {
                return Err("Invalid RFD bamboo variety".into());
            }
            *stalk = Stalk {
                position: position(exe, base + 12)?,
                variety,
                offsets: words(exe, base)?,
            };
        }
        let mut local = [[0.; 4]; 18];
        for (i, v) in local.iter_mut().enumerate() {
            *v = position(exe, 0x4b6998 + 16 * i as u32)?;
        }
        let jars = [0x45afac, 0x45afac, 0x45af80];
        Ok(Self {
            village: Material::read(exe, 0, 6, 0x45ad58, 0x45ae40, &words::<5>(exe, 0x45afd8)?)?,
            caverns: Material::read(exe, 4, 1, 0x45ad6c, 0x45b000, &words::<4>(exe, 0x45b0a4)?)?,
            mansion: Material::read(exe, 29, 3, 0x45ad7c, 0x45b0b8, &jars)?,
            temple: Material::read(exe, 30, 3, 0x45ad8c, 0x45b130, &jars)?,
            stalks,
            local,
            bamboo: words(exe, 0x4b6750)?,
            splinters: words(exe, 0x4b6908)?,
            splinter_offsets: words(exe, 0x4b6950)?,
            wall: position(exe, 0x4ba1d4)?,
            switch: position(exe, 0x4ba1fc)?,
        })
    }
    pub fn material(&self, stage: u32) -> Result<&Material> {
        match stage {
            0 | 16 | 28 => Ok(&self.village),
            4 => Ok(&self.caverns),
            29 => Ok(&self.mansion),
            30 => Ok(&self.temple),
            _ => Err(format!("No breakable objects for RFD stage {stage}")),
        }
    }
}
