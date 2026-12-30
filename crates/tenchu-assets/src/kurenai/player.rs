pub use super::character::Motion;
use super::{Assets, character::Definition};
use crate::{ReadAt, Result, darkness::float, u16_le, u32_le};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Hero {
    Rin = 0,
    Ayame = 1,
}

impl Hero {
    pub fn other(self) -> Self {
        match self {
            Self::Ayame => Self::Rin,
            Self::Rin => Self::Ayame,
        }
    }

    pub fn for_episode(episode: u8) -> Option<Self> {
        match episode {
            0 | 3 | 4 | 6 | 9 | 10 | 12 | 15 | 21 | 22 | 23 | 26 | 28 => Some(Self::Ayame),
            1 | 2 | 5 | 7 | 8 | 11 | 13 | 14 | 16 | 17 | 24 | 25 | 27 | 29 | 30 | 99 => {
                Some(Self::Rin)
            }
            _ => None,
        }
    }
}

/// _sceneModelSetDirectCh_ID keeps the base slot while loading this archive.
/// Active costume 2 is armor, so the last two Ayame outfits use 3 and 4.
pub fn costume_archive(slot: u16, costume: u8) -> u16 {
    match (slot, costume) {
        (0, 0..=2) | (5, 0..=4) => slot + u16::from(costume),
        _ => slot,
    }
}

#[derive(Debug)]
pub struct PlayerDefinition {
    pub hero: Hero,
    pub base: Definition,
    pub combo: Vec<ComboMotion>,
    pub lance: Vec<ComboMotion>,
    pub lance_motions: Box<[Option<Motion>]>,
    pub lance_blends: [[i8; 2]; 27],
}

impl std::ops::Deref for PlayerDefinition {
    type Target = Definition;

    fn deref(&self) -> &Definition {
        &self.base
    }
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
        self.motions
            .iter()
            .chain(self.lance_motions.iter())
            .flatten()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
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

    pub(super) fn combo(&self, address: usize, count: usize) -> Result<Vec<ComboMotion>> {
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

    pub(super) fn hero_combo(&self, hero: Hero) -> Result<Vec<ComboMotion>> {
        match hero {
            Hero::Rin => self.combo(0x351020, 6),
            Hero::Ayame => self.combo(0x350fd0, 8),
        }
    }

    pub fn player(&self, hero: Hero) -> Result<PlayerDefinition> {
        Ok(PlayerDefinition {
            hero,
            base: self.character(hero as u16)?,
            combo: self.hero_combo(hero)?,
            lance: self.combo(0x351050, 2)?,
            lance_motions: self.motion_table(
                match hero {
                    Hero::Rin => 0x34f490,
                    Hero::Ayame => 0x346990,
                },
                263,
            )?,
            lance_blends: self.blends(0x34fb00)?,
        })
    }

    pub fn jumps(&self) -> Result<[Jump; 13]> {
        self.jump_table(0x3474b0)
    }

    pub fn enemy_jumps(&self) -> Result<[Jump; 13]> {
        self.jump_table(0x3499c0)
    }

    pub fn bs04_jump(&self) -> Result<Jump> {
        Ok(self.jump_table::<1>(0x36d8a0)?[0])
    }

    fn jump_table<const N: usize>(&self, address: usize) -> Result<[Jump; N]> {
        let mut jumps = [Jump::default(); N];
        let rows = self.table(address, jumps.len() * 24)?;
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
    // The lesson placements use guard modes 53 and 54. enemyDownStandUp
    // indexes the two alignment bytes after g_EneStandUpRate for them.
    pub stand: [i8; 55],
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
            stand: <[u8; 55]>::try_from(self.table(0x34b710, 55)?)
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

    pub(super) fn voices(&self, address: usize) -> Result<Option<[[u16; 4]; 33]>> {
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
