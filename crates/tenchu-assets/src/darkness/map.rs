//! The in-game map uses different projections and tile layouts. Training
//! shares the prologue projection, with event targets in world units.
use super::{data_offset, float};
use crate::{Result, i16_le, slice, u16_le};

#[derive(Clone, Copy, Default)]
pub struct Projection {
    pub bounds: [f32; 4],
    pub pixels: [i16; 4],
}

#[derive(Clone, Copy)]
pub struct Tile {
    pub layer: u16,
    pub uv: [u16; 2],
    pub origin: [u16; 2],
    pub size: [u16; 2],
    pub area: u16,
    pub underlay: u16,
}

pub struct Maps {
    pub projections: [[Projection; 4]; 21],
    pub tiles: [Vec<Tile>; 20],
    pub rooms: [[f32; 5]; 11],
    pub floors: [[f32; 4]; 2],
    pub objectives: [[[[i16; 4]; 2]; 3]; 13],
    pub training: [([i16; 2], [f32; 3]); 3],
    pub cavern: [Vec<u8>; 6],
}

impl Maps {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut projections = [[Projection::default(); 4]; 21];
        for (i, addr) in [
            0x47c328, 0x47c340, 0, 0, 0x47c4bc, 0x47c4d4, 0x47c4ec, 0, 0x47c578, 0x47c590,
            0x47c5a8, 0x47c5c0, 0x47c5d8, 0x47c5f0, 0x47c608, 0x47c620, 0x47c638, 0, 0x47c638,
            0x47c680, 0x47c698,
        ]
        .into_iter()
        .enumerate()
        {
            if addr != 0 {
                projections[i][0] = projection(exe, addr, addr + 16)?;
            }
        }
        let mut floors = [[0.; 4]; 2];
        for (id, count, base, rects, stride) in [
            (2, 3, 0x47c358, 0x47c394, 20),
            (3, 2, 0x47c3ac, 0x47c3cc, 16),
            (7, 4, 0x47c508, 0x47c558, 20),
            (17, 2, 0x47c650, 0x47c670, 16),
        ] {
            for i in 0..count {
                let start = base + i * stride;
                projections[id][i as usize] = projection(exe, start, rects + i * 8)?;
                if stride == 20 {
                    floors[usize::from(id == 7)][i as usize] =
                        float(exe, data_offset(start + 16)?)?;
                }
            }
        }
        let mut rooms = [[0.; 5]; 11];
        let mut objectives = [[[[0; 4]; 2]; 3]; 13];
        let mut training = [([0; 2], [0.; 3]); 3];
        for (i, v) in rooms.iter_mut().flatten().enumerate() {
            *v = float(exe, data_offset(0x47c3e0)? + 4 * i)?;
        }
        for (i, v) in objectives
            .iter_mut()
            .flatten()
            .flatten()
            .flatten()
            .enumerate()
        {
            *v = i16_le(exe, data_offset(0x47c6b0)? + 2 * i)?;
        }
        for (i, (trigger, target)) in training.iter_mut().enumerate() {
            for (j, t) in trigger.iter_mut().enumerate() {
                *t = i16_le(exe, data_offset(0x47c950)? + 4 * i + 2 * j)?;
            }
            for (j, t) in target.iter_mut().enumerate() {
                *t = float(exe, data_offset(0x47c920)? + 16 * i + 4 * j)?;
            }
        }
        let mut tiles: [Vec<Tile>; 20] = Default::default();
        for (i, row) in tiles.iter_mut().enumerate() {
            let count = u16_le(exe, data_offset(0x479b98)? + 2 * i)?;
            if count > 28 {
                return Err("Too many RFD map tiles".into());
            }
            for j in 0..usize::from(count) {
                let start = data_offset(0x479bc8)? + 18 * (i * 28 + j);
                let word = |k: usize| u16_le(exe, start + k * 2);
                let tile = Tile {
                    layer: word(0)?,
                    uv: [word(1)?, word(2)?],
                    origin: [word(3)?, word(4)?],
                    size: [word(5)?, word(6)?],
                    area: word(7)?,
                    underlay: word(8)?,
                };
                // Layout 3 counts the unused zero-filled entries too.
                row.push(tile);
            }
        }
        let mut cavern: [Vec<u8>; 6] = Default::default();
        for (text, (address, size)) in cavern.iter_mut().zip([
            (0x4cc310, 120),
            (0x4cbf78, 179),
            (0x4cc030, 162),
            (0x4cc0d8, 186),
            (0x4cc248, 197),
            (0x4cc198, 173),
        ]) {
            *text = slice(exe, data_offset(address)?, size)?.to_vec();
        }
        Ok(Self {
            projections,
            tiles,
            rooms,
            floors,
            objectives,
            training,
            cavern,
        })
    }
}

fn projection(exe: &[u8], world: u32, rect: u32) -> Result<Projection> {
    let mut projection = Projection::default();
    for i in 0..4 {
        projection.bounds[i] = float(exe, data_offset(world)? + 4 * i)?;
        projection.pixels[i] = i16_le(exe, data_offset(rect)? + 2 * i)?;
    }
    Ok(projection)
}
