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

pub struct Rosters {
    pub story: [i16; 90],
    extra: [i16; 18],
    other: [i16; 19],
}

impl Rosters {
    pub fn count(&self, stage: u32, hero: u16, layout: u16) -> Result<u32> {
        let campaign = hero as usize * 3 + layout as usize;
        let stage = stage as usize;
        let n = match stage {
            0..=9 if hero < 3 && layout < 3 => self.story[campaign * 10 + stage],
            10..=28 => self.other[stage - 10],
            29..=30 if hero < 3 && layout < 3 => self.extra[campaign * 2 + stage - 29],
            _ => return Err("Invalid RFD stage roster".into()),
        };
        if !(0..=128).contains(&n) {
            return Err("Invalid RFD roster count".into());
        }
        Ok(n as u32)
    }
}

fn shorts<const N: usize>(exe: &[u8], address: u32) -> Result<[i16; N]> {
    let mut output = [0; N];
    let start = data_offset(address)?;
    for (i, n) in output.iter_mut().enumerate() {
        *n = i16_le(exe, start + 2 * i)?;
    }
    Ok(output)
}

// The fourth component is the initial yaw. Stages 29 and 30 extend
// the story table, while stage 26 can select two consecutive starts.
pub struct Starts {
    story: [[f32; 4]; 36],
    first: [[f32; 4]; 19],
    second: [[f32; 4]; 18],
}

impl Starts {
    fn read(exe: &[u8]) -> Result<Self> {
        fn points<const N: usize>(exe: &[u8], address: u32) -> Result<[[f32; 4]; N]> {
            let start = data_offset(address)?;
            let mut points = [[0.; 4]; N];
            for (i, point) in points.iter_mut().enumerate() {
                *point = position(exe, start + i * 16)?;
            }
            Ok(points)
        }
        Ok(Self {
            story: points(exe, 0x4d9320)?,
            first: points(exe, 0x4d9560)?,
            second: points(exe, 0x4d9690)?,
        })
    }
    pub fn lookup(&self, stage: u32, character: u8, split: bool, player: u32) -> Result<[f32; 4]> {
        let stage = stage as usize;
        let start = if split {
            let index = stage.wrapping_sub(10);
            if player == 0 {
                self.first.get(index)
            } else {
                self.second.get(index)
            }
        } else {
            match stage {
                0..=10 | 29 | 30 if character < 3 => {
                    let row = if stage > 10 { stage - 19 } else { stage };
                    self.story.get(3 * row + usize::from(character))
                }
                26 if character != 0 => self.first.get(17),
                11..=28 => self.first.get(stage - 10),
                _ => None,
            }
        };
        start
            .copied()
            .ok_or_else(|| "Invalid RFD player start".into())
    }
}

pub struct Tables {
    pub starts: Starts,
    pub rosters: Rosters,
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
        Ok(Self {
            starts: Starts::read(exe)?,
            rosters: Rosters {
                story: shorts(exe, 0x49c890)?,
                extra: shorts(exe, 0x49c944)?,
                other: shorts(exe, 0x49c968)?,
            },
            defeat_sounds: shorts(exe, 0x4a65c8)?,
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
