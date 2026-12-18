//! Sky, skyline and star tables in the verified Xbox executable.
use super::{data_offset, float};
use crate::{Result, i16_le, slice, u32_le};

pub struct Preset {
    pub repeat: [i32; 2],
    pub rotation: f32,
    pub height: f32,
    pub inner: [u8; 4],
    pub outer: [u8; 4],
    pub scroll: [f32; 2],
    pub alternate_height: f32,
    pub flags: u8,
}

pub struct Landscape {
    pub offset: i32,
    pub height: i32,
    pub width: i32,
    pub horizon: i32,
    pub color: [u8; 4],
    pub textures: i32,
    pub rows: i32,
    pub repeats: i32,
    pub alternate: bool,
    pub flags: u8,
}

#[derive(Clone, Copy)]
pub struct Selection {
    pub sky: Option<usize>,
    pub landscape: Option<usize>,
}

pub struct Skies {
    pub presets: Vec<Preset>,
    pub landscapes: Vec<Landscape>,
    pub regions: [[f32; 3]; 4],
    pub stars: [[f32; 4]; 32],
    selections: Vec<Selection>,
}

fn index(raw: u8, count: usize) -> Result<Option<usize>> {
    match raw {
        255 => Ok(None),
        n if usize::from(n) < count => Ok(Some(n.into())),
        _ => Err("Invalid RFD sky preset index".into()),
    }
}

impl Skies {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let presets = slice(exe, data_offset(0x478bf0)?, 39 * 40)?
            .chunks_exact(40)
            .map(|row| {
                let repeat = [i16_le(row, 0)?.into(), i16_le(row, 2)?.into()];
                if repeat.iter().any(|&n| n <= 0) || row[36] & 0x80 != 0 {
                    return Err("Invalid RFD sky mesh".into());
                }
                Ok(Preset {
                    repeat,
                    rotation: float(row, 4)?,
                    height: float(row, 8)?,
                    inner: u32_le(row, 12)?.to_le_bytes(),
                    outer: u32_le(row, 16)?.to_le_bytes(),
                    scroll: [float(row, 20)?, float(row, 24)?],
                    alternate_height: float(row, 32)?,
                    flags: row[36],
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let landscapes = slice(exe, data_offset(0x4793c0)?, 36 * 28)?
            .chunks_exact(28)
            .map(|row| {
                let land = Landscape {
                    offset: u32_le(row, 0)? as i32,
                    height: u32_le(row, 4)? as i32,
                    width: u32_le(row, 8)? as i32,
                    horizon: u32_le(row, 12)? as i32,
                    color: u32_le(row, 16)?.to_le_bytes(),
                    textures: row[20].into(),
                    rows: row[21].into(),
                    repeats: i32::from(row[22] as i8),
                    alternate: row[23] != 0,
                    flags: row[24],
                };
                if land.rows == 0
                    || !(1..=4096).contains(&land.width)
                    || !(1..=64).contains(&(land.rows * land.textures * land.repeats))
                {
                    return Err("Invalid RFD landscape dimensions".into());
                }
                Ok(land)
            })
            .collect::<Result<Vec<_>>>()?;
        // The -1 landscape reads the preceding 28 bytes on Xbox. These
        // overlap the last two region records and yield zero texture frames.
        if exe[data_offset(0x4793c0)? - 28 + 20] != 0 {
            return Err("Invalid RFD empty landscape".into());
        }
        let mut regions = [[0.; 3]; 4];
        for (i, region) in regions.iter_mut().enumerate() {
            let pos = data_offset(0x479380)? + i * 16;
            let radius_squared = f32::from_bits(u32_le(exe, pos + 4)?);
            if !radius_squared.is_finite() || radius_squared < 0. {
                return Err("Invalid RFD sky radius".into());
            }
            *region = [float(exe, pos)?, radius_squared, float(exe, pos + 8)?];
        }
        let mut stars = [[0.; 4]; 32];
        for (i, value) in stars.iter_mut().flatten().enumerate() {
            *value = float(exe, data_offset(0x479938)? + i * 4)?;
        }
        let skies = slice(exe, data_offset(0x479208)?, 3 * 31 * 4)?;
        let scenery = slice(exe, data_offset(0x4797b0)?, skies.len())?;
        let selections = skies
            .iter()
            .zip(scenery)
            .map(|(&sky, &land)| {
                Ok(Selection {
                    sky: index(sky, presets.len())?,
                    landscape: index(land, landscapes.len())?,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            presets,
            landscapes,
            regions,
            stars,
            selections,
        })
    }

    pub fn select(&self, stage: u32, layout: u32, variant: u32) -> Result<Selection> {
        if stage >= 31 || variant >= 4 {
            return Err("Invalid RFD sky selection".into());
        }
        let layout = if layout < 3 { layout } else { 0 };
        Ok(self.selections[((layout * 31 + stage) * 4 + variant) as usize])
    }
}
