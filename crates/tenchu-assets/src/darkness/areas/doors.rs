//! Door placement, panel models, approach zones and key lock positions.
use super::super::{data_offset, events::Door, float};
use crate::{Result, slice, u16_le, u32_le};

#[derive(Clone, Copy, Default)]
pub struct Panel {
    pub offset: u32,
    pub file: i32,
    pub x: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Opening {
    pub first: Panel,
    pub second: Panel,
    pub y: f32,
    pub travel: f32,
    pub yaw: f32,
    pub area: u8,
    pub other: u8,
    pub sound: u16,
    pub flags: u8,
    pub layouts: u16,
    pub required: u16,
    pub locked: u8,
    pub zone: Option<Door>,
}

#[derive(Clone, Copy, Default)]
pub struct Lock {
    pub offset: u32,
    pub file: i32,
    pub at: [f32; 4],
}

#[derive(Default)]
pub struct Targets {
    pub standing: [[f32; 4]; 2],
    pub fallen: [f32; 4],
    pub pickup: [f32; 4],
    pub room: super::Bounds,
}
#[derive(Default)]
pub struct Doors {
    pub targets: Targets,
    entries: [Vec<Opening>; 7],
    pub locks: [Lock; 4],
}
impl Doors {
    pub fn for_stage(&self, stage: u32) -> &[Opening] {
        let slot = match stage {
            0 => 0,
            16 | 18 | 28 => 1,
            2 => 2,
            3 => 3,
            17 => 4,
            29 => 5,
            30 => 6,
            _ => return &[],
        };
        &self.entries[slot]
    }
    pub(super) fn read(exe: &[u8]) -> Result<Self> {
        let mut tables = Self::default();
        for (entries, (count, definitions, files, other)) in tables.entries.iter_mut().zip([
            (5, 0x4b5d10, 0x4b5ce8, 0),
            (5, 0x4b5e28, 0x4b5cfc, 0),
            (13, 0x4b7b10, 0x4b7ad8, 0),
            (34, 0x4b8e48, 0x4b8d38, 0x4b8dc0),
            (1, 0x4bf4a8, 0x4bf4a0, 0x4bf4a4),
            (3, 0x4bfd68, 0x4bfd50, 0x4bfd5c),
            (1, 0x4c0488, 0x4c0480, 0x4c0484),
        ]) {
            for i in 0..count {
                let p = data_offset(definitions)? + 56 * i;
                let b = slice(exe, p, 56)?;
                let panel = |n: usize, base: u32, x, z| -> Result<Panel> {
                    let file = if base == 0 {
                        0
                    } else {
                        u32_le(exe, data_offset(base)? + 4 * i)? as i32
                    };
                    Ok(Panel {
                        offset: u32_le(b, n * 4)?,
                        file,
                        x: float(b, x)?,
                        z: float(b, z)?,
                    })
                };
                let zone = u32_le(b, 52)?;
                entries.push(Opening {
                    first: panel(0, files, 8, 16)?,
                    second: panel(1, other, 20, 24)?,
                    y: float(b, 12)?,
                    travel: float(b, 28)?,
                    yaw: float(b, 32)?,
                    area: b[36],
                    other: b[37],
                    sound: u16_le(b, 38)?,
                    flags: b[40],
                    layouts: u16_le(b, 42)?,
                    required: u16_le(b, 44)?,
                    locked: b[47],
                    zone: if zone == 0 {
                        None
                    } else {
                        Some(Door::read(exe, zone)?)
                    },
                });
            }
        }
        for (i, lock) in tables.locks.iter_mut().enumerate() {
            let p = if i == 0 {
                data_offset(0x4b8310)?
            } else {
                data_offset(0x4b9d7c)? + 20 * (i - 1)
            };
            lock.offset = u32_le(exe, p)?;
            lock.file = if i == 0 {
                234
            } else {
                u32_le(exe, data_offset(0x4b9d70)? + 4 * (i - 1))? as i32
            };
            for (j, f) in lock.at.iter_mut().enumerate() {
                *f = float(exe, p + 4 + 4 * j)?;
            }
        }
        let position = |address| -> Result<[f32; 4]> {
            let p = data_offset(address)?;
            Ok([
                float(exe, p)?,
                float(exe, p + 4)?,
                float(exe, p + 8)?,
                float(exe, p + 12)?,
            ])
        };
        tables.targets = Targets {
            standing: [position(0x4b62e8)?, position(0x4b8354)?],
            fallen: position(0x4b8364)?,
            pickup: position(0x4b8374)?,
            room: super::Bounds::read(exe, 0x4b833c)?,
        };
        Ok(tables)
    }
}
