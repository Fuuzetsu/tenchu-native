use super::Assets;
use crate::{ReadAt, Result, darkness::float, u16_le, u32_le};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hero {
    Ayame,
    Rin,
}

impl Hero {
    pub fn for_episode(episode: u8) -> Option<Self> {
        match episode {
            0 | 3 | 4 | 6 | 9 | 10 | 12 | 15 | 21 | 22 | 23 | 26 | 28 => Some(Self::Rin),
            1 | 2 | 5 | 7 | 8 | 11 | 13 | 14 | 16 | 17 | 24 | 25 | 27 | 29 | 30 | 99 => {
                Some(Self::Ayame)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Motion {
    pub id: u16,
    pub resource: u16,
    pub sole: u16,
}

#[derive(Debug)]
pub struct PlayerDefinition {
    pub hero: Hero,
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
    pub combo: Vec<ComboMotion>,
    pub lance: Vec<ComboMotion>,
    pub actions: [bool; 109],
    pub motions: [Option<Motion>; 263],
    pub lance_motions: [Option<Motion>; 263],
    pub lance_blends: [[i8; 2]; 27],
    pub neutral_blends: [[i8; 2]; 27],
}

impl PlayerDefinition {
    pub fn motion(&self, motion: i32, lance: bool) -> Result<Motion> {
        let table = if lance {
            &self.lance_motions
        } else {
            &self.motions
        };
        table
            .get(motion as usize)
            .copied()
            .flatten()
            .ok_or_else(|| format!("Unavailable {:?} motion {motion:#x}", self.hero))
    }

    pub fn all_motions(&self) -> impl Iterator<Item = &Motion> {
        self.motions.iter().chain(&self.lance_motions).flatten()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Jump {
    pub initial_speed: f32,
    pub gravity: f32,
    pub horizontal_speed: f32,
    pub damping: f32,
    pub start: u16,
    pub flight: u16,
    pub landing: u16,
}

impl<S: ReadAt> Assets<S> {
    pub fn disguises(&self) -> Result<[[u16; 4]; 41]> {
        let mut models = [[0; 4]; 41];
        let bytes = self.table(0x34fc50, 328)?;
        for (i, id) in models.iter_mut().flatten().enumerate() {
            *id = u16_le(bytes, i * 2)?;
        }
        Ok(models)
    }

    fn combo(&self, address: usize, count: usize) -> Result<Vec<ComboMotion>> {
        self.table(address, count * 8)?
            .chunks_exact(8)
            .map(|row| {
                Ok(ComboMotion {
                    id: i32::from(crate::i16_le(row, 0)?),
                    cancel: i32::from(crate::i16_le(row, 2)?),
                    end: i32::from(crate::i16_le(row, 4)?),
                    blend: crate::i16_le(row, 6)?,
                })
            })
            .collect()
    }

    fn player_motions(&self, address: usize) -> Result<[Option<Motion>; 263]> {
        let mut motions = [None; 263];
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

    fn blends(&self, address: usize) -> Result<[[i8; 2]; 27]> {
        let mut neutral_blends = [[0; 2]; 27];
        let entries = self.table(address, neutral_blends.len() * 2)?;
        for (slot, row) in neutral_blends.iter_mut().zip(entries.chunks_exact(2)) {
            *slot = [row[0] as i8, row[1] as i8];
        }
        Ok(neutral_blends)
    }

    pub fn player(&self, hero: Hero) -> Result<PlayerDefinition> {
        let address = match hero {
            Hero::Ayame => 0x34fda0,
            Hero::Rin => 0x347110,
        };
        let data = self.table(address, 128)?;
        let mut actions = [false; 109];
        let entries = self.table(self.pointer(address + 16)?, actions.len() * 4)?;
        for (i, present) in actions.iter_mut().enumerate() {
            *present = u32_le(entries, i * 4)? != 0;
        }
        Ok(PlayerDefinition {
            hero,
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
            combo: match hero {
                Hero::Ayame => self.combo(0x351020, 6)?,
                Hero::Rin => self.combo(0x350fd0, 8)?,
            },
            lance: self.combo(0x351050, 2)?,
            actions,
            motions: self.player_motions(self.pointer(address + 24)?)?,
            neutral_blends: self.blends(self.pointer(address + 28)?)?,
            lance_motions: self.player_motions(match hero {
                Hero::Ayame => 0x34f490,
                Hero::Rin => 0x346990,
            })?,
            lance_blends: self.blends(0x34fb00)?,
        })
    }

    pub fn jumps(&self) -> Result<[Jump; 13]> {
        let mut jumps = [Jump::default(); 13];
        let rows = self.table(0x3474b0, jumps.len() * 24)?;
        for (jump, row) in jumps.iter_mut().zip(rows.chunks_exact(24)) {
            *jump = Jump {
                initial_speed: float(row, 0)?,
                gravity: float(row, 4)?,
                horizontal_speed: float(row, 8)?,
                damping: float(row, 12)?,
                start: u16_le(row, 16)?,
                flight: u16_le(row, 18)?,
                landing: u16_le(row, 20)?,
            };
        }
        Ok(jumps)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Weapon {
    pub model: i32,
    pub radius: f32,
    pub flags: u32,
    pub start: [f32; 3],
    pub end: [f32; 3],
}

impl<S: ReadAt> Assets<S> {
    pub fn weapons(&self) -> Result<[Weapon; 38]> {
        use crate::darkness::collision::point;
        let mut weapons = [Weapon::default(); 38];
        for (weapon, row) in weapons
            .iter_mut()
            .zip(self.table(0x34ff80, 38 * 48)?.chunks_exact(48))
        {
            *weapon = Weapon {
                model: u32_le(row, 0)? as i32,
                radius: float(row, 4)?,
                flags: u32_le(row, 8)?,
                start: point(row, 16)?,
                end: point(row, 32)?,
            };
        }
        Ok(weapons)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ComboMotion {
    pub id: i32,
    pub cancel: i32,
    pub end: i32,
    pub blend: i16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ReactionRates {
    pub guard: f32,
    pub offset_escape: f32,
    pub offset_reversal: f32,
}

pub struct EnemyRates {
    pub episode: [ReactionRates; 40],
    pub level: [ReactionRates; 3],
    pub stand: [i8; 53],
}

impl<S: ReadAt> Assets<S> {
    fn rates<const N: usize>(&self, address: usize) -> Result<[ReactionRates; N]> {
        let mut out = [ReactionRates::default(); N];
        for (rate, row) in out
            .iter_mut()
            .zip(self.table(address, N * 12)?.chunks_exact(12))
        {
            *rate = ReactionRates {
                guard: float(row, 0)?,
                offset_escape: float(row, 4)?,
                offset_reversal: float(row, 8)?,
            };
        }
        Ok(out)
    }

    pub fn enemy_rates(&self) -> Result<EnemyRates> {
        Ok(EnemyRates {
            episode: self.rates(0x34c890)?,
            level: self.rates(0x34ca70)?,
            stand: <[u8; 53]>::try_from(self.table(0x34b710, 53)?)
                .unwrap()
                .map(|v| v as i8),
        })
    }
}

impl<S: ReadAt> Assets<S> {
    fn sound_group(&self, address: usize) -> Result<[u16; 4]> {
        let row = self.table(address, 8)?;
        Ok([
            u16_le(row, 0)?,
            u16_le(row, 2)?,
            u16_le(row, 4)?,
            u16_le(row, 6)?,
        ])
    }

    fn voices(&self, address: usize) -> Result<Option<[[u16; 4]; 33]>> {
        if address == 0 {
            return Ok(None);
        }
        let mut voices = [[0; 4]; 33];
        for (index, voice) in voices.iter_mut().enumerate() {
            *voice = self.sound_group(address + index * 8)?;
        }
        Ok(Some(voices))
    }

    pub fn enemy_sounds(&self) -> Result<[[u16; 4]; 23]> {
        let mut table = [[0; 4]; 23];
        for (index, group) in table.iter_mut().enumerate() {
            *group = self.sound_group(self.pointer(0x344b90 + index * 4)?)?;
        }
        Ok(table)
    }
}
