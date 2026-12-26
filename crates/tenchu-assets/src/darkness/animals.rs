//! Model and motion bank selections and route programs for stage animals.
use super::data_offset;
use crate::{Result, slice, u16_le, u32_le};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Kind {
    Cat,
    Frog,
    Rodent,
    Beetle,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum Command {
    Place([i32; 3]),
    Rotate([i32; 3]),
    Pause(i16),
    Walk(i32, i32),
    Move([i32; 3]),
    AwaitPlayer,
    Repeat(usize),
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Spawn {
    pub model: u8,
    pub kind: Kind,
    pub clips: Vec<i32>,
    pub route: Vec<Command>,
}

pub struct Animals {
    stages: [Vec<Spawn>; 6],
}

impl Animals {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut stages = std::array::from_fn(|_| Vec::new());
        for (list, table) in stages
            .iter_mut()
            .zip([0x45a5d8, 0x45a5f0, 0x45a800, 0x45aa68, 0x45aad8, 0x45ac88])
        {
            let base = data_offset(table)?;
            for i in 0..=5 {
                let record = base + i * 8;
                let variant = u16_le(exe, record)?;
                if variant == 0xffff {
                    break;
                }
                if variant >= 6 || i == 5 {
                    return Err("Invalid RFD stage animal".into());
                }
                let model = slice(exe, data_offset(0x45a4ec)? + 2 * usize::from(variant), 2)?;
                let kind = match model[1] {
                    0 => Kind::Cat,
                    1 => Kind::Frog,
                    2 => Kind::Rodent,
                    3 => Kind::Beetle,
                    _ => return Err("Invalid RFD animal type".into()),
                };
                let clips = data_offset(u32_le(
                    exe,
                    data_offset(0x45a4dc)? + 4 * usize::from(model[1]),
                )?)?;
                let count = if kind == Kind::Rodent { 2 } else { 3 };
                let clips = (0..count)
                    .map(|j| Ok(u32_le(exe, clips + 4 * j)? as i32))
                    .collect::<Result<_>>()?;
                let addr = u32_le(exe, record + 4)?;
                list.push(Spawn {
                    model: model[0],
                    kind,
                    clips,
                    route: route(exe, data_offset(addr)?)?,
                });
            }
        }
        Ok(Self { stages })
    }

    pub fn stage(&self, stage: u32, alternate: bool) -> &[Spawn] {
        let index = match stage {
            0 => usize::from(alternate),
            3 => 2,
            5 => 3,
            26 => 4,
            28 => 5,
            _ => return &[],
        };
        &self.stages[index]
    }

    pub fn template(&self, kind: Kind) -> Option<&Spawn> {
        self.stages
            .iter()
            .flatten()
            .find(|spawn| spawn.kind == kind)
    }
}

fn route(data: &[u8], start: usize) -> Result<Vec<Command>> {
    let mut route = Vec::new();
    for i in 0..64 {
        let row = slice(data, start + 16 * i, 16)?;
        let a = u32_le(row, 4)? as i32;
        let b = u32_le(row, 8)? as i32;
        let c = u32_le(row, 12)? as i32;
        let command = match u32_le(row, 0)? {
            0 => Command::Place([a, b, c]),
            1 => Command::Rotate([a, b, c]),
            2 => Command::Pause(a as i16),
            3 => Command::Walk(a, b),
            4 => Command::Move([a, b, c]),
            5 => Command::AwaitPlayer,
            6 if (a as usize) < i => {
                route.push(Command::Repeat(a as usize));
                return Ok(route);
            }
            _ => return Err("Invalid RFD animal route".into()),
        };
        route.push(command);
    }
    Err("Unterminated RFD animal route".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_targets_must_point_to_an_earlier_command() {
        let mut data = [0; 32];
        data[16] = 6;
        assert!(matches!(route(&data, 0).unwrap()[1], Command::Repeat(0)));
        data[20] = 1;
        assert!(route(&data, 0).is_err());
        assert!(route(&data[..31], 0).is_err());
    }
}
