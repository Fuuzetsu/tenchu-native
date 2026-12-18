//! Eye and mouth sequences in the Xbox executable.
use super::{data_offset, float};
use crate::{Result, i16_le, u32_le};

#[derive(Clone, Copy)]
pub enum Action {
    Wait,
    Blend { from: i16, to: i16, duration: f32 },
    Stop,
    Jump,
}

#[derive(Clone, Copy)]
pub struct Command {
    pub action: Action,
    pub delay: i16,
}

#[derive(Default)]
pub struct Expressions {
    eyes: [Vec<Command>; 13],
    mouth: [Vec<Command>; 8],
}

impl Expressions {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut result = Self::default();
        for (address, table) in [
            (0x4f7054, result.eyes.as_mut_slice()),
            (0x4f7088, result.mouth.as_mut_slice()),
        ] {
            let base = data_offset(address)?;
            for (i, out) in table.iter_mut().enumerate() {
                let mut at = data_offset(u32_le(exe, base + 4 * i)?)?;
                loop {
                    let delay = i16_le(exe, at + 2)?;
                    let action = match i16_le(exe, at)? {
                        0 => Action::Wait,
                        1 => Action::Blend {
                            from: i16_le(exe, at + 4)?,
                            to: i16_le(exe, at + 6)?,
                            duration: float(exe, at + 8)?,
                        },
                        2 => Action::Stop,
                        3 if (delay as usize) <= out.len() => Action::Jump,
                        _ => return Err("Invalid RFD expression command".into()),
                    };
                    out.push(Command { action, delay });
                    if matches!(action, Action::Jump | Action::Stop) {
                        break;
                    }
                    if out.len() >= 16 {
                        return Err("Unterminated RFD expression sequence".into());
                    }
                    at += 12;
                }
            }
        }
        Ok(result)
    }

    pub fn command(&self, channel: i16, index: u32, step: i32) -> Result<Command> {
        let sequences = match channel {
            0 => self.eyes.as_slice(),
            1 => self.mouth.as_slice(),
            _ => return Err("Invalid RFD expression channel".into()),
        };
        sequences
            .get(index as usize)
            .and_then(|sequence| sequence.get(step as usize))
            .copied()
            .ok_or_else(|| "Invalid RFD expression index".into())
    }
}
