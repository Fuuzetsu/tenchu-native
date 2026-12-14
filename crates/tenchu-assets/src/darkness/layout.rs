//! Stage starts and placements from the user's game disc. See SOURCES.md.
use crate::{ReadAt, Result, disc::Disc, i16_le, slice, u16_le, u32_le};

#[derive(Clone, Copy, Debug)]
pub struct Spawn {
    pub position: [f32; 3],
    pub yaw: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Selection {
    pub stage: u8,
    pub route: usize,
    pub layout: usize,
    pub entry: usize,
}

pub struct Layout {
    pub player: Spawn,
    pub guards: Vec<Spawn>,
}

pub fn story(stage: u8) -> bool {
    matches!(stage, 0..=9 | 29 | 30)
}

// The same six maps and collision blocks are reused for stages 20–25.
// ST10 and ST12 have no usable regular guards in their first set of tables.
pub fn bonus_setups(stage: u8) -> Option<[u8; 2]> {
    match stage {
        10 | 12 => Some([stage + 10, stage]),
        11 | 13..=15 => Some([stage, stage + 10]),
        _ => None,
    }
}

pub fn layout_count(stage: u8) -> usize {
    if story(stage) {
        3
    } else if bonus_setups(stage).is_some() {
        2
    } else {
        1
    }
}

pub fn routes(stage: u8) -> usize {
    match stage {
        1 | 7..=9 | 26 => 2,
        _ if story(stage) => 3,
        _ => 1,
    }
}

// These are relocation destinations, not the individual geometry files.
fn arrivals(stage: u8) -> (usize, usize, usize) {
    match stage {
        0 => (0x4b5f40, 0x40d410, 8),
        1 => (0x4b6614, 0x447510, 1),
        2 => (0x4b7e80, 0x40e030, 2),
        3 => (0x4b8758, 0x40e960, 10),
        6 => (0x4bce70, 0x455050, 4),
        8 => (0x4beb00, 0x458cf0, 1),
        9 => (0x4bf05c, 0x459220, 1),
        17 => (0x4bf3e8, 0x461d70, 1),
        29 => (0x4bfe48, 0, 6),
        _ => (0, 0, 0),
    }
}

pub fn entry_count(stage: u8) -> usize {
    1 + arrivals(stage).2
}

struct Tables<'a> {
    data: &'a [u8],
    xbox: bool,
}

impl Tables<'_> {
    fn read(&self, xbox: usize, ps2: usize, length: usize) -> Result<&[u8]> {
        if self.xbox {
            slice(self.data, super::data_offset(xbox as u32)?, length)
        } else {
            super::address(self.data, ps2, length)
        }
    }

    fn start(&self, selection: Selection) -> Result<Spawn> {
        let Selection {
            stage,
            route,
            entry,
            ..
        } = selection;
        let id = usize::from(stage);
        let record = if entry > 0 {
            let (xbox, ps2, count) = arrivals(stage);
            if entry > count {
                return Err("Unknown stage entry".into());
            }
            self.read(xbox + 16 * (entry - 1), ps2 + 16 * (entry - 1), 16)?
        } else if story(stage) {
            // loadPlayer indexes ST29 and ST30 after the ten main missions.
            let index = if stage >= 29 { id - 19 } else { id };
            let offset = (index * 3 + route) * 16;
            self.read(0x4d9320 + offset, 0x41ecc0 + offset, 16)?
        } else {
            let offset = (id - 10 + usize::from(stage == 26 && route != 0)) * 16;
            self.read(0x4d9560 + offset, 0x41eea0 + offset, 16)?
        };
        spawn(record, super::float(record, 12)?)
    }

    fn fixed_guards(&self, stage: u8, route: usize) -> Result<&[u8]> {
        let (xbox, ps2, count) = match stage {
            12 => (0x49e370, 0x3a8d50, 19),
            13 => (0x49e830, 0x3a9210, 6),
            14 => (0x49e9b0, 0x3a9390, 5),
            15 => (0x49eaf0, 0x3a94d0, 5),
            16 => (0x49f440, 0x3a9d60, 12),
            17 => (0x49d440, 0x3a8990, 15),
            20 => (0x49ff68, 0x3aa810, 9),
            22 => (0x4a0e50, 0x3ab6d0, 9),
            23 => (0x4a18c0, 0x3ac0e0, 8),
            24 => (0x4a22e8, 0x3acaf0, 11),
            25 => (0x4a2e78, 0x3ad650, 12),
            26 if route == 0 => (0x4a3178, 0x3ad950, 4),
            26 => (0x4a3278, 0x3ada50, 4),
            _ => return Ok(&[]),
        };
        self.read(xbox, ps2, count * 64)
    }

    fn bank(&self, disc: &Disc<impl ReadAt>, choice: Selection) -> Result<Vec<u8>> {
        let row = choice.route * 3 + choice.layout;
        let stage = usize::from(choice.stage);
        let span = if stage >= 29 {
            self.read(0x4a6518 + (row * 2 + stage - 29) * 8, 0, 8)?
        } else {
            let offset = (row * 10 + stage) * 8;
            self.read(0x4a6248 + offset, 0x3afa50 + offset, 8)?
        };
        let path = if self.xbox {
            "MEDIA/K2/ARC/EN_SDATA.BIN"
        } else {
            "ARC/EN_SDATA.BIN"
        };
        let offset = u64::from(u32_le(span, 0)?);
        let size = u32_le(span, 4)? as usize;
        if !(4..=256 * 1024).contains(&size) {
            return Err("Invalid stage placement block".into());
        }
        disc.file(&disc.find(path)?).read(offset, size)
    }
}

fn spawn(record: &[u8], yaw: f32) -> Result<Spawn> {
    let position = [
        super::float(record, 0)?,
        super::float(record, 4)?,
        super::float(record, 8)?,
    ];
    if position.iter().any(|v| v.abs() > 32768.0) {
        return Err("Stage placement exceeds the map".into());
    }
    Ok(Spawn { position, yaw })
}

fn records(bank: &[u8]) -> Result<&[u8]> {
    let actors = usize::from(u16_le(bank, 0)?);
    let scripts = usize::from(u16_le(bank, 2)?);
    // The command arrays are fixed size even when the end marker is early.
    let offset = (4 + 964 * scripts + 4 * actors).next_multiple_of(16);
    if actors > 128 || offset + actors * 64 != bank.len() {
        return Err("Invalid stage placement table".into());
    }
    Ok(&bank[offset..])
}

fn guard(record: &[u8], mask: u32) -> Result<Option<Spawn>> {
    // Exclude unused, non-guard and mission-triggered actors before reading a position.
    if record[1] == 0
        || !matches!(record[0], 46..=82 | 98..=102 | 108..=111)
        || u32_le(record, 32)? & mask == 0
        || u16_le(record, 46)? != 0
    {
        return Ok(None);
    }
    let yaw = f32::from(i16_le(record, 6)?) * 0.017453292;
    spawn(&record[16..], yaw).map(Some)
}

pub fn load(disc: &Disc<impl ReadAt>, choice: Selection, difficulty: u8) -> Result<Layout> {
    let stage = choice.stage;
    if !(matches!(stage, 0..=18 | 26) || disc.is_xbox() && matches!(stage, 29 | 30))
        || choice.route >= routes(stage)
        || choice.layout >= layout_count(stage)
        || difficulty > 2
    {
        return Err("Invalid stage or guard layout selection".into());
    }
    let data = super::executable(disc)?;
    let tables = Tables {
        data: &data,
        xbox: disc.is_xbox(),
    };
    let setup = bonus_setups(stage).map_or(stage, |ids| ids[choice.layout]);
    let player = tables.start(Selection {
        stage: setup,
        ..choice
    })?;
    let bank;
    let placements = if story(stage) {
        bank = tables.bank(disc, choice)?;
        records(&bank)?
    } else {
        tables.fixed_guards(setup, choice.route)?
    };
    let mut guards = Vec::new();
    for record in placements.chunks_exact(64) {
        if let Some(spawn) = guard(record, 1 << difficulty)? {
            guards.push(spawn);
        }
    }
    Ok(Layout { player, guards })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bindings_are_padded_and_only_initial_guards_match_the_difficulty() {
        // Three bindings follow a single fixed-size script. The file pads
        // the first placement to byte 992.
        let mut bank = vec![0_u8; 992 + 3 * 64];
        bank[..4].copy_from_slice(&[3, 0, 1, 0]);
        for (id, actor) in bank[992..].chunks_exact_mut(64).enumerate() {
            actor[0] = if id == 0 { 8 } else { 46 };
            actor[1] = 1;
            actor[6..8].copy_from_slice(&90_i16.to_le_bytes());
            actor[16..20].copy_from_slice(&(-54.5_f32).to_le_bytes());
            actor[32] = 6;
            actor[46] = u8::from(id == 1);
        }
        assert!(records(&bank[..bank.len() - 1]).is_err());
        let mut actors = records(&bank).unwrap().chunks_exact(64);
        assert!(guard(actors.next().unwrap(), 2).unwrap().is_none());
        assert!(guard(actors.next().unwrap(), 2).unwrap().is_none());
        let actor = actors.next().unwrap();
        assert!(guard(actor, 1).unwrap().is_none());
        let placed = guard(actor, 4).unwrap().unwrap();
        assert_eq!(placed.position, [-54.5, 0.0, 0.0]);
        assert!((placed.yaw - std::f32::consts::FRAC_PI_2).abs() < 0.00001);
        bank[2..4].copy_from_slice(&u16::MAX.to_le_bytes());
        assert!(records(&bank).is_err());
    }
}
