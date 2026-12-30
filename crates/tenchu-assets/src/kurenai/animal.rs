//! Episode placements, escape vectors, sequences and extra motion IDs from SLPS-25384.
use super::Assets;
use crate::{
    ReadAt, Result,
    darkness::{collision::point, float},
    u16_le, u32_le,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Chicken,
    Cat,
    Mouse,
    Reset,
}

#[derive(Clone, Copy, Debug)]
pub enum Command {
    Position([f32; 3]),
    Angles([f32; 3]),
    Wait(i16),
    Move(f32, f32),
    Direct([f32; 3]),
    WaitPlayer,
    Loop(usize),
}

#[derive(Debug)]
pub struct Placement {
    pub kind: Kind,
    pub model: u16,
    pub group: u8,
    pub position: [f32; 3],
    pub heading: f32,
    pub escape: [[f32; 3]; 4],
    pub sequence: Vec<Command>,
    pub motions: Vec<u16>,
}

impl<S: ReadAt> Assets<S> {
    pub fn animals(&self, episode: u8, pattern: u8) -> Result<Vec<Placement>> {
        if episode >= 18 || pattern >= 3 {
            return Ok(Vec::new());
        }
        let list = self.pointer(0x36fee0 + episode as usize * 12 + pattern as usize * 4)?;
        if list == 0 {
            return Ok(Vec::new());
        }

        let mut animals = Vec::new();
        for row in self.object(list, 48)? {
            let index = u16_le(row, 0)?;
            let (kind, address, stride) = match index {
                0 | 1 => (Kind::Chicken, 0x36eec0, 2),
                2..=4 => (Kind::Cat, 0x36eed0, 4),
                5 => (Kind::Mouse, 0x36eef0, 4),
                6 => (Kind::Reset, 0, 0),
                u16::MAX => break,
                _ => return Err("Invalid Kurenai animal type".into()),
            };
            let definition = self.table(0x36ffb8 + index as usize * 2, 2)?;
            let mut motions = Vec::new();
            if address != 0 {
                for motion in self.object(address, stride)? {
                    motions.push(u16_le(motion, 0)?);
                }
            }
            let mut escape = [[0.0; 3]; 4];
            if kind == Kind::Chicken {
                let positions = self.table(u32_le(row, 16)? as usize, 64)?;
                for (i, p) in escape.iter_mut().enumerate() {
                    *p = point(positions, i * 16)?;
                }
            }
            let mut sequence = Vec::new();
            let script = u32_le(row, 4)? as usize;
            if script != 0 {
                let commands = self.object(script, 16)?;
                let count = commands.len();
                for command in commands {
                    let x = u32_le(command, 4)? as i32;
                    let y = u32_le(command, 8)? as i32;
                    let z = u32_le(command, 12)? as i32;
                    let values = [x as f32, y as f32, z as f32];
                    sequence.push(match u32_le(command, 0)? {
                        0 => Command::Position(values),
                        1 => Command::Angles(values),
                        2 => Command::Wait(x as i16),
                        3 => Command::Move(values[0], values[2]),
                        4 => Command::Direct(values),
                        5 => Command::WaitPlayer,
                        6 if (x as usize) < count => Command::Loop(x as usize),
                        _ => return Err("Invalid Kurenai animal command".into()),
                    });
                }
            }
            animals.push(Placement {
                kind,
                model: definition[0] as u16,
                group: definition[1],
                position: point(row, 32)?,
                heading: float(row, 8)?,
                escape,
                sequence,
                motions,
            });
        }
        Ok(animals)
    }
}
