//! Stage grids and scripted replacements from the verified Xbox image.
use super::{Geometry, name, slot};
use crate::{
    Result,
    darkness::{data_offset, float},
    slice, u32_le,
};

#[derive(Clone, Copy)]
pub struct Block {
    pub offset: u32,
    pub size: u32,
    pub capacity: u32,
}

#[derive(Clone, Copy)]
pub struct Swap {
    pub slot: usize,
    pub offset: u32,
    pub size: u32,
}

pub struct Maps {
    pub room_masks: Vec<[u32; 2]>,
    pub area_file: String,
    pub ground_file: String,
    pub areas: Vec<Block>,
    pub grounds: [Vec<Block>; 3],
    pub changes: Vec<Vec<Geometry>>,
    pub swaps: Vec<Vec<Swap>>,
    pub pursuers: Vec<[f32; 4]>,
    pub arrivals: Vec<[f32; 4]>,
}

fn blocks(exe: &[u8], ptr: u32, first: usize, count: usize, height: bool) -> Result<Vec<Block>> {
    if count == 0 {
        return Ok(Vec::new());
    }
    let stride = if height { 12 } else { 8 };
    let base = data_offset(ptr)? + first * stride;
    slice(exe, base, stride * count)?
        .chunks_exact(stride)
        .map(|row| {
            let size = u32_le(row, 4)?;
            let capacity = if height { u32_le(row, 8)? } else { size };
            if capacity != 0 && size > capacity {
                return Err("Invalid RFD map capacity".into());
            }
            Ok(Block {
                offset: u32_le(row, 0)?,
                size,
                capacity,
            })
        })
        .collect()
}

fn records<T>(
    exe: &[u8],
    table: u32,
    index: usize,
    stride: usize,
    read: impl Fn(&[u8]) -> Result<T>,
) -> Result<Vec<T>> {
    let at = data_offset(table)? + 8 * index;
    let count = u32_le(exe, at)? as usize;
    if !(1..=8).contains(&count) {
        return Err("Invalid RFD replacement count".into());
    }
    let at = data_offset(u32_le(exe, at + 4)?)?;
    slice(exe, at, count * stride)?
        .chunks_exact(stride)
        .map(read)
        .collect()
}

fn change(exe: &[u8], table: u32, index: usize) -> Result<Vec<Geometry>> {
    records(exe, table, index, 16, |row| {
        Ok(Geometry {
            slot: slot(u32_le(row, 0)?)?,
            offset: u32_le(row, 4)?,
            mesh: u32_le(row, 12)?
                .try_into()
                .map_err(|_| "Invalid RFD replacement mesh")?,
        })
    })
}

impl Maps {
    pub(super) fn read(exe: &[u8], stage: usize) -> Result<Self> {
        let column = |base| u32_le(exe, data_offset(base)? + stage * 4);
        let area_file = name(exe, column(0x4c0860)?)?;
        let ground_file = name(exe, column(0x4c08e0)?)?;
        let count = |base| Ok::<_, String>(slice(exe, data_offset(base)? + stage, 1)?[0] as usize);
        let ground_count = count(0x4c0af8)?;
        let area_count = count(0x4c09dc)?;
        if ground_count > 8 || area_count > 16 {
            return Err("Invalid RFD map count".into());
        }
        let areas = blocks(exe, column(0x4c0960)?, 0, area_count, false)?;
        let set = data_offset(0x4c0a00)? + stage * 8;
        let ptr = u32_le(exe, set)?;
        let mut grounds = std::array::from_fn(|_| Vec::new());
        for (rows, &first) in grounds.iter_mut().zip(slice(exe, set + 4, 3)?) {
            if first < 128 {
                *rows = blocks(exe, ptr, first as usize, ground_count, true)?;
            }
        }
        let (table, len) = match stage {
            0 => (0x4b5a60, 4),
            1 => (0x4b6308, 1),
            2 => (0x4b76f8, 3),
            3 => (0x4b8508, 3),
            5 => (0x4bb890, 1),
            6 => (0x4bcb68, 4),
            7 => (0x4bd6e8, 2),
            8 => (0x4be990, 1),
            9 => (0x4bef58, 1),
            17 => (0x4bf320, 1),
            29 => (0x4bfbb0, 2),
            _ => (0, 0),
        };
        let mut changes = (0..len)
            .map(|i| change(exe, table, i))
            .collect::<Result<Vec<_>>>()?;
        let mut swaps = Vec::new();
        if stage == 0 {
            changes.push(change(exe, 0x4b62e0, 0)?);
            for i in 0..4 {
                swaps.push(records(exe, 0x4b5aa4, i, 12, |row| {
                    Ok(Swap {
                        offset: u32_le(row, 0)?,
                        size: u32_le(row, 4)?,
                        slot: slot(u32_le(row, 8)?)?,
                    })
                })?);
            }
        }
        let (table, len) = match stage {
            0 => (0x4b5f40, 8),
            1 => (0x4b6614, 1),
            2 => (0x4b7e80, 2),
            3 => (0x4b8758, 10),
            6 => (0x4bce70, 4),
            7 => (0x4be2b8, 2),
            8 => (0x4beb00, 1),
            9 => (0x4bf05c, 1),
            17 => (0x4bf3e8, 1),
            29 => (0x4bfe48, 6),
            _ => (0, 0),
        };
        let points = |table, len| -> Result<_> {
            let mut positions = vec![[0.; 4]; len];
            for (i, value) in positions.iter_mut().flatten().enumerate() {
                *value = float(exe, data_offset(table)? + i * 4)?;
            }
            Ok(positions)
        };
        let arrivals = points(table, len)?;
        let pursuers = match stage {
            1 => points(0x4b6b18, 9)?,
            2 => points(0x4b7ea0, 9)?,
            _ => Vec::new(),
        };
        let (draw, active, count) = match stage {
            0 => (0x4b5c58, 0, 5),
            1 => (0x4b6558, 0x4b65b8, 23),
            2 => (0x4b78e0, 0x4b7940, 24),
            3 => (0x4b9658, 0x4b96f0, 28),
            4 => (0x4ba0b8, 0x4ba0f8, 16),
            6 => (0x4bcdc0, 0x4bce18, 21),
            7 => (0x4bd908, 0x4bd960, 22),
            8 => (0x4beaa0, 0x4bead0, 12),
            9 => (0x4bf06c, 0x4bf0ac, 10),
            _ => (0, 0, 0),
        };
        let mut room_masks = Vec::with_capacity(count);
        for i in 0..count {
            room_masks.push([
                u32_le(exe, data_offset(draw)? + 4 * i)?,
                if stage == 0 {
                    1 << i
                } else {
                    u32_le(exe, data_offset(active)? + 4 * i)?
                },
            ]);
        }
        Ok(Self {
            room_masks,
            area_file,
            ground_file,
            areas,
            grounds,
            changes,
            swaps,
            pursuers,
            arrivals,
        })
    }
}
