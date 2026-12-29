//! CharacterDefinition and the Japanese enemyParametor selector.
use super::Assets;
use crate::{ReadAt, Result, darkness::float, u16_le, u32_le};

pub const SELECTORS: u16 = 58;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Motion {
    pub id: u16,
    pub resource: u16,
    pub sole: u16,
}

#[derive(Debug)]
pub struct Definition {
    pub id: u16,
    pub palette: i8,
    pub secret: super::items::Stack,
    pub model: u16,
    pub weapon: u16,
    pub category: i16,
    pub collision_class: i8,
    pub cling_duration: i16,
    pub guard_duration: i16,
    pub guard_rate: f32,
    pub radius: f32,
    pub bottom: f32,
    pub life: f32,
    pub voices: Option<[[u16; 4]; 33]>,
    pub run: f32,
    pub walk: f32,
    pub backpedal: f32,
    pub strafe: f32,
    pub turn: f32,
    pub sequence_mask: u64,
    pub actions: [bool; 109],
    pub motions: Box<[Option<Motion>]>,
    pub neutral_blends: [[i8; 2]; 27],
    pub lock_run: f32,
    pub sight_range: f32,
    pub vertical_sight: f32,
    pub horizontal_sight: f32,
    pub offset_reach: f32,
    pub escape_rate: f32,
    pub reversal_rate: f32,
    pub weights: Option<AttackWeights>,
    pub attack_actions: Option<[i8; 18]>,
    pub ranges: [f32; 3],
    pub kill_range: f32,
    pub enemy_chains: [Vec<super::player::ComboMotion>; 2],
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Choices {
    pub count: i16,
    pub weights: [i8; 18],
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct AttackWeights {
    pub tactic: [Choices; 3],
    pub movement: [Choices; 3],
    pub attack: [Choices; 3],
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn motion_table(
        &self,
        address: usize,
        count: usize,
    ) -> Result<Box<[Option<Motion>]>> {
        let mut motions = vec![None; count].into_boxed_slice();
        let entries = self.table(address, motions.len() * 6)?;
        for (slot, row) in motions.iter_mut().zip(entries.chunks_exact(6)) {
            let id = u16_le(row, 0)?;
            if id != u16::MAX {
                *slot = Some(Motion {
                    id,
                    resource: u16_le(row, 2)?,
                    sole: u16_le(row, 4)?,
                });
            }
        }
        Ok(motions)
    }

    pub(super) fn blends(&self, address: usize) -> Result<[[i8; 2]; 27]> {
        let mut neutral_blends = [[0; 2]; 27];
        let entries = self.table(address, neutral_blends.len() * 2)?;
        for (slot, row) in neutral_blends.iter_mut().zip(entries.chunks_exact(2)) {
            *slot = [row[0] as i8, row[1] as i8];
        }
        Ok(neutral_blends)
    }

    fn attack_weights(&self, address: usize) -> Result<Option<AttackWeights>> {
        if address == 0 {
            return Ok(None);
        }
        let mut table = AttackWeights::default();
        let entries = table
            .tactic
            .iter_mut()
            .chain(&mut table.movement)
            .chain(&mut table.attack);
        for (entry, row) in entries.zip(self.table(address, 180)?.chunks_exact(20)) {
            entry.count = crate::i16_le(row, 0)?;
            for (weight, byte) in entry.weights.iter_mut().zip(&row[2..]) {
                *weight = *byte as i8;
            }
        }
        Ok(Some(table))
    }

    /// glbDogReleaseTbl has seven rows but the game indexes past it on a
    /// failed escape. Include adjacent EE data through the last reachable roll.
    pub fn dog_release(&self) -> Result<Vec<[i16; 4]>> {
        let mut rows = Vec::new();
        let mut effort = 0;
        for index in 0..=256 {
            let bytes = self.table(0x37a400 + index * 8, 8)?;
            let mut row = [0; 4];
            for (i, chance) in row.iter_mut().enumerate() {
                *chance = crate::i16_le(bytes, i * 2)?;
            }
            rows.push(row);
            // Presses accumulate. Once a column guarantees release it cannot
            // lead to a lower effort on a later roll.
            while effort < 4 && row[effort] >= 100 {
                effort += 1;
            }
            if effort == 4 {
                return Ok(rows);
            }
        }
        Err("Unbounded Kurenai dog release table".into())
    }

    pub fn guard_weights(&self, mode: u8) -> Result<Option<AttackWeights>> {
        if mode >= 53 {
            return Err(format!("Invalid Kurenai guard mode {mode}"));
        }
        self.attack_weights(self.pointer(0x34b630 + usize::from(mode) * 4)?)
    }

    fn enemy_chains(&self, id: u16) -> Result<[Vec<super::player::ComboMotion>; 2]> {
        let first = match id {
            2 => self.combo(0x36ffe0, 13)?,
            5 => self.combo(0x370090, 15)?,
            6 => self.combo(0x36d7c0, 12)?,
            3 | 15 | 19 => self.combo(0x34d360, 3)?,
            8 => self.hero_combo(super::player::Hero::Ayame)?,
            10 => self.combo(0x370120, 4)?,
            11 | 13 | 14 => self.hero_combo(super::player::Hero::Rin)?,
            17 | 21 | 36 => self.combo(0x34d380, 2)?,
            18 => self.combo(0x376b60, 2)?,
            22 => self.combo(0x378050, 3)?,
            23 | 26 => self.combo(0x378070, 3)?,
            24 => self.combo(0x350fa0, 4)?,
            25 => self.combo(0x379600, 3)?,
            27 => self.combo(0x379ef0, 4)?,
            28 => self.combo(0x3d38e0, 3)?,
            29 | 55 => self.combo(0x3d22a0, 3)?,
            30 | 56 => self.combo(0x3d2280, 4)?,
            31 | 57 => self.combo(0x3d0aa0, 4)?,
            35 => self.combo(0x37b200, 4)?,
            _ => Vec::new(),
        };
        let second = if id == 6 {
            self.combo(0x36d820, 16)?
        } else if id == 35 {
            self.combo(0x37b220, 2)?
        } else {
            Vec::new()
        };
        Ok([first, second])
    }

    pub fn character(&self, selector: u16) -> Result<Definition> {
        if selector >= SELECTORS {
            return Err(format!("Invalid Kurenai character selector {selector}"));
        }
        let address = self.pointer(0x34aaf0 + usize::from(selector) * 4)?;
        let data = self.table(address, 128)?;
        let mut actions = [false; 109];
        let entries = self.table(self.pointer(address + 16)?, actions.len() * 4)?;
        for (i, present) in actions.iter_mut().enumerate() {
            *present = u32_le(entries, i * 4)? != 0;
        }
        let id = u16_le(data, 0)?;
        let choices = self.pointer(address + 108)?;
        let secret = self.table(0x34caa0 + usize::from(id) * 4, 4)?;
        Ok(Definition {
            id,
            enemy_chains: self.enemy_chains(id)?,
            palette: data[8] as i8,
            secret: super::items::Stack {
                item: crate::i16_le(secret, 0)?,
                count: u16_le(secret, 2)? as u8,
            },
            actions,
            motions: self
                .motion_table(self.pointer(address + 24)?, if id < 2 { 263 } else { 264 })?,
            neutral_blends: self.blends(self.pointer(address + 28)?)?,
            lock_run: float(data, 64)?,
            sight_range: float(data, 72)?,
            vertical_sight: float(data, 76)?,
            horizontal_sight: float(data, 80)?,
            offset_reach: float(data, 84)?,
            escape_rate: float(data, 100)?,
            reversal_rate: float(data, 104)?,
            weights: self.attack_weights(self.pointer(address + 20)?)?,
            attack_actions: if choices == 0 {
                None
            } else {
                Some(
                    <[u8; 18]>::try_from(self.table(choices, 18)?)
                        .unwrap()
                        .map(|v| v as i8),
                )
            },
            ranges: [float(data, 112)?, float(data, 116)?, float(data, 120)?],
            kill_range: float(data, 124)?,
            model: u16_le(data, 2)?,
            weapon: u16_le(data, 6)?,
            category: crate::i16_le(data, 4)?,
            collision_class: data[9] as i8,
            cling_duration: crate::i16_le(data, 10)?,
            guard_duration: crate::i16_le(data, 12)?,
            guard_rate: float(data, 96)?,
            radius: float(data, 36)?,
            bottom: float(data, 40)?,
            life: float(data, 44)?,
            voices: self.voices(self.pointer(address + 32)?)?,
            run: float(data, 48)?,
            walk: float(data, 52)?,
            backpedal: float(data, 56)?,
            strafe: float(data, 60)?,
            turn: float(data, 68)?,
            sequence_mask: u64::from_le_bytes(data[88..96].try_into().unwrap()),
        })
    }
}
