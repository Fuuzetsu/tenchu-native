use super::Assets;
use crate::{ReadAt, Result, darkness::float, u32_le};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub struct CheatStep {
    pub context: u8,
    pub pressed: u16,
    pub held: u16,
    pub port: u8,
}

#[derive(Debug)]
pub struct Command {
    pub lock_on: bool,
    pub window: u8,
    pub tolerance: f32,
    pub steps: Vec<f32>,
}

pub struct InputTables {
    pub cheats: [Vec<CheatStep>; 15],
    pub commands: [Vec<Command>; 4],
}

impl<S: ReadAt> Assets<S> {
    pub fn input_tables(&self) -> Result<InputTables> {
        let mut cheats: [Vec<CheatStep>; 15] = Default::default();
        for (i, steps) in cheats.iter_mut().enumerate() {
            let start = self.pointer(0x2b28e0 + i * 4)?;
            for offset in 0..=14 {
                let row = self.table(start + offset * 16, 16)?;
                let context = u32_le(row, 0)?;
                steps.push(CheatStep {
                    context: (context & 0x7fff_ffff) as u8,
                    pressed: u32_le(row, 4)? as u16,
                    held: u32_le(row, 8)? as u16,
                    port: u32_le(row, 12)? as u8,
                });
                if context & 0x8000_0000 != 0 {
                    break;
                }
                if offset == 14 {
                    return Err("Unterminated Kurenai cheat sequence".into());
                }
            }
        }
        let mut commands: [Vec<Command>; 4] = Default::default();
        for (i, group) in commands.iter_mut().enumerate() {
            for slot in 0..8 {
                let addr = self.pointer(0x3477c0 + i * 32 + slot * 4)?;
                if addr == 0 {
                    break;
                }
                let row = self.table(addr, 32)?;
                let lock_on = float(row, 0)? == -1.0;
                let header = if lock_on { 4 } else { 0 };
                let window = float(row, header)? as u8;
                let tolerance = float(row, header + 4)?;
                let mut steps = Vec::new();
                for at in (header + 8..32).step_by(4) {
                    let value = float(row, at)?;
                    if value == 3.0 * TAU {
                        break;
                    }
                    steps.push(value);
                }
                if steps.is_empty() || header + 8 + steps.len() * 4 >= 32 || window > 60 {
                    return Err("Invalid Kurenai command sequence".into());
                }
                group.push(Command {
                    lock_on,
                    window,
                    tolerance,
                    steps,
                });
            }
        }
        Ok(InputTables { cheats, commands })
    }
}
