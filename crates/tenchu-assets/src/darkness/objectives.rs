//! Mission-specific data from DEFAULT.XBE. Addresses refer to the
//! supported Xbox build. Exit records include the signed action at +24.
use super::{data_offset, float, hud::SpriteLayout};
use crate::{Result, i16_le, slice, u32_le};

pub struct Training {
    pub pages: [(i16, u32); 5],
    pub image: SpriteLayout,
    pub opponents: [([f32; 4], f32); 5],
}

pub struct Wave {
    pub characters: [i32; 9],
    pub points: [[f32; 4]; 6],
}

pub struct Tables {
    pub zones: [[u8; 26]; 4],
    pub escort: [[f32; 2]; 8],
    pub rounds: [[u8; 2]; 5],
    pub wave: Wave,
    pub training: Training,
    pub limits: [i32; 4],
    pub defeat_sounds: [i16; 107],
}

fn position(exe: &[u8], at: usize) -> Result<[f32; 4]> {
    Ok([
        float(exe, at)?,
        float(exe, at + 4)?,
        float(exe, at + 8)?,
        float(exe, at + 12)?,
    ])
}

impl Tables {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut zones = [[0; 26]; 4];
        let start = data_offset(0x474350)?;
        for (i, zone) in zones.iter_mut().enumerate() {
            zone.copy_from_slice(slice(exe, start + 28 * i, 26)?);
        }
        let mut escort = [[0.; 2]; 8];
        let start = data_offset(0x4c6ae8)?;
        for (i, point) in escort.iter_mut().enumerate() {
            let [x, _, z, _] = position(exe, start + i * 16)?;
            *point = [x, z];
        }
        let mut rounds = [[0; 2]; 5];
        let start = data_offset(0x474688)?;
        for (i, id) in rounds.iter_mut().flatten().enumerate() {
            *id = u32_le(exe, start + 4 * i)?
                .try_into()
                .map_err(|_| "Invalid RFD round character")?;
        }
        let mut characters = [0; 9];
        let start = data_offset(0x4743c0)?;
        for (i, id) in characters.iter_mut().enumerate() {
            *id = i16_le(exe, start + 4 * i)?.into();
        }
        let mut points = [[0.; 4]; 6];
        let start = data_offset(0x4743e8)?;
        for (i, point) in points.iter_mut().enumerate() {
            *point = position(exe, start + 16 * i)?;
        }
        let mut pages = [(0, 0); 5];
        let counts = data_offset(0x474728)?;
        let textures = data_offset(0x474778)?;
        let start = data_offset(0x474790)?;
        let mut opponents = [([0.; 4], 0.); 5];
        for (i, (page, enemy)) in pages.iter_mut().zip(&mut opponents).enumerate() {
            *page = (i16_le(exe, counts + 2 * i)?, u32_le(exe, textures + 4 * i)?);
            let at = start + 20 * i;
            *enemy = (position(exe, at)?, i16_le(exe, at + 16)?.into());
        }
        let image = SpriteLayout::read(exe, data_offset(0x474738)?)?;
        let mut limits = [0; 4];
        let start = data_offset(0x4747f4)?;
        for (i, frames) in limits.iter_mut().enumerate() {
            *frames = u32_le(exe, start + 4 * i)? as i32;
        }
        let mut defeat_sounds = [0; 107];
        let start = data_offset(0x4a65c8)?;
        for (i, sound) in defeat_sounds.iter_mut().enumerate() {
            *sound = i16_le(exe, start + i * 2)?;
        }
        Ok(Self {
            defeat_sounds,
            zones,
            escort,
            rounds,
            wave: Wave { characters, points },
            training: Training {
                pages,
                image,
                opponents,
            },
            limits,
        })
    }
}
