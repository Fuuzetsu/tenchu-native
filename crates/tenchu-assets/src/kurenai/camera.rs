//! Player camera framing and stick curves from SLPS-25384.
mod script;
pub use script::{Cut, Events, Pattern, Shot, Techniques};

use super::{Assets, player::Hero};
use crate::{ReadAt, Result, darkness::float, u32_le};

#[derive(Debug, Default)]
pub enum Indoor {
    #[default]
    Outside,
    Always,
    Gate,
    Rooms(Vec<[f32; 4]>),
}

impl Indoor {
    pub fn contains(&self, [x, _, z]: [f32; 3]) -> bool {
        match self {
            Self::Outside => false,
            Self::Always => true,
            Self::Gate => x >= 10700.,
            Self::Rooms(rooms) => rooms.iter().any(|&[left, right, back, front]| {
                left <= x && x <= right && back <= z && z <= front
            }),
        }
    }
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn indoor_camera(&self, procedures: usize) -> Result<Indoor> {
        // CreateBackTaskStage04 sets the mode once, including in reused arenas.
        if self.pointer(procedures)? == 0x233020 {
            return Ok(Indoor::Always);
        }
        let (base, count) = match self.pointer(procedures + 32)? {
            0 => return Ok(Indoor::Outside),
            0x17b7f0 => return Ok(Indoor::Gate),
            0x17ab70 => (0x345550, 1),
            0x230640 => (0x3548e0, 5),
            0x2311e0 => (0x355200, 2),
            _ => return Err("Unknown Kurenai indoor camera procedure".into()),
        };
        let rows = self.table(base, count * 28)?;
        // Every match reads the first row's mode, even on STG02 and STG07.
        if u32_le(rows, 24)? as u16 == 0 {
            return Ok(Indoor::Outside);
        }
        let mut rooms = Vec::with_capacity(count);
        for row in rows.chunks_exact(28) {
            let front = if base == 0x345550 {
                // GetInDoorStage00 uses row 2's upper Z in a one-row table.
                float(self.table(base + 2 * 28 + 16, 4)?, 0)?
            } else {
                float(row, 16)?
            };
            rooms.push([float(row, 0)?, float(row, 4)?, float(row, 20)?, front]);
        }
        Ok(Indoor::Rooms(rooms))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Mode {
    pub state: i32,
    pub local: f32,
    pub world: f32,
    pub incoming: bool,
    pub outgoing: bool,
    pub anchor: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Offset {
    pub eye: [f32; 3],
    pub target: [f32; 3],
}

#[derive(Debug, Clone, Copy)]
pub struct Rate {
    pub amount: f32,
    pub frames: i8,
}

#[derive(Debug)]
pub struct Presets {
    pub events: Events,
    pub techniques: Techniques,
    pub anchors: [[f32; 3]; 8],
    pub offsets: [Offset; 33],
    pub limits: [[f32; 4]; 13],
    pub modes: [Mode; 39],
    pub follow_x: [Rate; 9],
    pub follow_y: [f32; 9],
    pub spider_y: [f32; 9],
    pub direct_x: [Rate; 9],
    pub direct_y: [Rate; 9],
    pub zoom: [Rate; 9],
}

fn rows<const N: usize, T>(
    data: &[u8],
    width: usize,
    parse: impl Fn(&[u8]) -> Result<T>,
) -> Result<[T; N]> {
    data.chunks_exact(width)
        .map(parse)
        .collect::<Result<Vec<_>>>()?
        .try_into()
        .map_err(|_| "Invalid Kurenai camera array".into())
}

fn vector(data: &[u8]) -> Result<[f32; 3]> {
    Ok([float(data, 0)?, float(data, 4)?, float(data, 8)?])
}

impl<S: ReadAt> Assets<S> {
    pub fn camera(&self, hero: Hero) -> Result<Presets> {
        let rates = |at| {
            rows(self.table(at, 9 * 8)?, 8, |r| {
                Ok(Rate {
                    amount: float(r, 0)?,
                    frames: u32_le(r, 4)? as i8,
                })
            })
        };
        let angles = |at| rows(self.table(at, 9 * 4)?, 4, |r| float(r, 0));
        let id = hero as usize;
        Ok(Presets {
            events: Events::parse(&crate::darkness::read(&self.disc, "BIN/EC.BIN", 0x1800)?)?,
            techniques: Techniques::parse(&crate::darkness::read(
                &self.disc,
                "BIN/TC.BIN",
                0xc800,
            )?)?,
            anchors: rows(self.table(0x351520 + id * 128, 128)?, 16, vector)?,
            offsets: rows(self.table(0x351620 + id * 1056, 1056)?, 32, |r| {
                Ok(Offset {
                    eye: vector(r)?,
                    target: vector(&r[16..])?,
                })
            })?,
            limits: rows(self.table(0x351e60, 13 * 16)?, 16, |r| {
                Ok([float(r, 0)?, float(r, 4)?, float(r, 8)?, float(r, 12)?])
            })?,
            modes: rows(self.table(0x351f30, 39 * 16)?, 16, |r| {
                let state = u32_le(r, 0)? as i32;
                if r[14] >= 8 || r[15] >= 33 || state == 1000 && r[15] < 20 {
                    return Err("Invalid Kurenai camera mode".into());
                }
                Ok(Mode {
                    state,
                    local: float(r, 4)?,
                    world: float(r, 8)?,
                    incoming: r[12] != 0,
                    outgoing: r[13] != 0,
                    anchor: usize::from(r[14]),
                    offset: usize::from(r[15]),
                })
            })?,
            follow_x: rates(0x3521a0)?,
            follow_y: angles(0x3521f0)?,
            spider_y: angles(0x352220)?,
            direct_x: rates(0x352250)?,
            direct_y: rates(0x3522a0)?,
            zoom: rates(0x3522f0)?,
        })
    }
}
