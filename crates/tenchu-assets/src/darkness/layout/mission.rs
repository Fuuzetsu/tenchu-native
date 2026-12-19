//! Xbox stage item lists and enemy routes. Main missions use EN_SDATA,
//! while the extra missions keep their patrol commands in DEFAULT.XBE.
use super::Tables;
use crate::{
    Result,
    darkness::{data_offset, float},
    i16_le, slice, u16_le, u32_le,
};

#[derive(Clone, Copy)]
pub struct Pickup {
    pub code: u16,
    pub count: u16,
    pub position: [f32; 4],
}

pub struct Items {
    pub pickups: Vec<Pickup>,
    pub bundles: Vec<Pickup>,
}

pub struct Guard {
    pub record: [u8; 64],
    pub scripts: Option<[Vec<[u8; 20]>; 2]>,
}

#[derive(Clone, Copy)]
pub struct Block {
    pub offset: u32,
    pub bytes: u32,
}

pub struct Missions {
    pub items: Vec<Items>,
    choices: [[Vec<[u16; 5]>; 3]; 2],
    guards: Vec<Vec<Guard>>,
    blocks: Vec<Option<Block>>,
}

fn list(data: &[u8], address: u32) -> Result<Vec<Pickup>> {
    let at = data_offset(address)?;
    let n = u32_le(data, at)? as usize;
    // One empty bundle list still carries a pointer.
    if n == 0 {
        return Ok(Vec::new());
    }
    let base = data_offset(u32_le(data, at + 4)?)?;
    let rows = slice(
        data,
        base,
        n.checked_mul(16).ok_or("Invalid RFD item list")?,
    )?;
    rows.chunks_exact(16)
        .map(|p| {
            Ok(Pickup {
                code: u16_le(p, 0)?,
                count: u16_le(p, 2)?,
                position: [float(p, 4)?, float(p, 8)?, float(p, 12)?, 1.],
            })
        })
        .collect()
}

fn choices(data: &[u8], address: u32, count: usize) -> Result<Vec<[u16; 5]>> {
    let base = data_offset(address)?;
    let mut rows = vec![[0; 5]; count];
    for (i, slot) in rows.iter_mut().flatten().enumerate() {
        *slot = u16_le(data, base + i * 2)?;
    }
    Ok(rows)
}

fn route(data: &[u8], address: u32) -> Result<Vec<[u8; 20]>> {
    let mut commands = Vec::new();
    if address == 0 {
        return Ok(commands);
    }
    let start = data_offset(address)?;
    for i in 0..48 {
        let row = slice(data, start + i * 20, 20)?;
        commands.push(row.try_into().unwrap());
        if u32_le(row, 8)? & 2 != 0 {
            return Ok(commands);
        }
    }
    Err("Unterminated RFD patrol".into())
}

fn fixed(data: &[u8], records: &[u8]) -> Result<Vec<Guard>> {
    records
        .chunks_exact(64)
        .map(|row| {
            let address = u32_le(row, 52)?;
            let scripts = if address == 0 {
                None
            } else {
                let pair = data_offset(address)?;
                Some([
                    route(data, u32_le(data, pair)?)?,
                    route(data, u32_le(data, pair + 4)?)?,
                ])
            };
            let mut record: [u8; 64] = row.try_into().unwrap();
            record[52..56].fill(0);
            Ok(Guard { record, scripts })
        })
        .collect()
}

impl Missions {
    pub fn read(data: &[u8]) -> Result<Self> {
        let table = Tables { data, xbox: true };
        let items = (0..127)
            .map(|i| {
                Ok(Items {
                    pickups: list(data, 0x4d68c8 + i * 8)?,
                    bundles: list(data, 0x4d83b0 + i * 8)?,
                })
            })
            .collect::<Result<_>>()?;
        let choices = [
            [
                choices(data, 0x4d87a8, 28)?,
                choices(data, 0x4d88e0, 10)?,
                choices(data, 0x4d8968, 10)?,
            ],
            [
                choices(data, 0x4d88c0, 3)?,
                choices(data, 0x4d8944, 3)?,
                choices(data, 0x4d89cc, 3)?,
            ],
        ];
        let mut guards = Vec::new();
        for stage in 10..=28 {
            let rows = match stage {
                21 => table.read(0x4a01a8, 0, 10 * 64)?,
                28 => table.read(0x4a3868, 0, 5 * 64)?,
                _ => table.fixed_guards(stage, 0)?,
            };
            guards.push(fixed(data, rows)?);
        }
        guards.push(fixed(data, table.fixed_guards(26, 1)?)?);
        let mut blocks = Vec::new();
        for row in 0..9 {
            for stage in (0..10).chain([29, 30]) {
                let span = table.enemy_block(stage, row)?;
                let offset = u32_le(span, 0)?;
                let bytes = u32_le(span, 4)?;
                if bytes == u32::MAX && offset == u32::MAX {
                    blocks.push(None);
                } else if (4..=256 * 1024).contains(&bytes) && offset.checked_add(bytes).is_some() {
                    blocks.push(Some(Block { offset, bytes }));
                } else {
                    return Err("Invalid RFD enemy archive range".into());
                }
            }
        }
        Ok(Self {
            items,
            choices,
            guards,
            blocks,
        })
    }

    pub fn bundle(&self, hero: usize, stage: u32, late: bool) -> Result<[u16; 5]> {
        self.choices[usize::from(late)]
            .get(hero)
            .and_then(|rows| rows.get(stage as usize))
            .copied()
            .ok_or_else(|| "Invalid RFD bundle row".into())
    }

    pub fn guards(&self, stage: u32, hero: u32) -> Result<&[Guard]> {
        let i = match stage {
            26 if hero != 0 => 19,
            10..=28 => (stage - 10) as usize,
            _ => return Err("Invalid RFD fixed stage".into()),
        };
        Ok(&self.guards[i])
    }

    pub fn block(&self, stage: u32, hero: u32, layout: u32) -> Result<Option<Block>> {
        if hero >= 3 || layout >= 3 {
            return Err("Invalid RFD layout".into());
        }
        let i = match stage {
            0..=9 => stage,
            29 | 30 => stage - 19,
            _ => return Err("Invalid RFD story stage".into()),
        };
        Ok(self.blocks[((hero * 3 + layout) * 12 + i) as usize])
    }
}

pub struct Patrols {
    pub scripts: usize,
    pub bindings: usize,
    pub placements: usize,
    pub count: usize,
}

impl Patrols {
    pub fn read(bank: &[u8]) -> Result<Self> {
        let count = usize::from(u16_le(bank, 0)?);
        let scripts = usize::from(u16_le(bank, 2)?);
        let bindings = 4 + 964 * scripts;
        let placements = (bindings + 4 * count).next_multiple_of(16);
        if count > usize::from(super::ACTOR_SLOTS) || placements + 64 * count != bank.len() {
            return Err("Invalid stage placement table".into());
        }
        Ok(Self {
            scripts,
            bindings,
            placements,
            count,
        })
    }

    pub fn routes(&self, bank: &[u8], index: usize) -> Result<[u32; 2]> {
        if index >= self.count {
            return Err("Invalid RFD guard index".into());
        }
        let row = slice(bank, self.bindings + 4 * index, 4)?;
        let n = i16_le(row, 0)?;
        if !(0..=2).contains(&n) {
            return Err("Invalid RFD patrol binding".into());
        }
        let mut offsets = [0; 2];
        for i in 0..n as usize {
            let id = usize::from(row[2 + i]);
            if id >= self.scripts {
                return Err("Invalid RFD patrol index".into());
            }
            offsets[i] = (8 + 964 * id) as u32;
        }
        Ok(offsets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_routes_point_past_the_command_counts_and_unused_slots_are_ignored() -> Result<()> {
        let mut bank = vec![0; (4usize + 2 * 964 + 8).next_multiple_of(16) + 128];
        bank[..4].copy_from_slice(&[2, 0, 2, 0]);
        bank[1932..1940].copy_from_slice(&[2, 0, 1, 0, 1, 0, 0, 255]);
        let table = Patrols::read(&bank)?;
        assert_eq!(table.routes(&bank, 0)?, [972, 8]);
        assert_eq!(table.routes(&bank, 1)?, [8, 0]);
        bank[1938] = 2;
        assert!(table.routes(&bank, 1).is_err());
        bank[1936] = 3;
        assert!(table.routes(&bank, 1).is_err());
        Ok(())
    }
}
