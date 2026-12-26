//! Per-scene mesh and motion requests, replacements, and offsets into the
//! two pause text archives. Filenames are selected by the scene loader.
use crate::{
    Result,
    darkness::{
        arena, data_offset,
        motions::{MODEL_SLOTS, profiles::Profiles},
    },
    i16_le, slice, u16_le, u32_le,
};
use std::collections::BTreeMap;

mod models;
pub use models::Models;

pub type List = Vec<[u16; 2]>;

/// Motion only (1) plus a private bit. A borrowed bank supplies poses
/// without enabling the actor that owns it. Merging a scene request for
/// the same slot clears the private bit.
pub const BORROWED_MOTION: u16 = 1 | 32;

pub struct Resources {
    pub catalog: Models,
    story: Vec<List>,
    training: [List; 2],
    multiplayer: Vec<List>,
    characters: BTreeMap<u32, List>,
    actors: Vec<List>,
    pub swap: [[List; 2]; 2],
    pub pairs: [[i16; 2]; 6],
    pause: Vec<u32>,
    sounds: [u8; 93],
}

fn list(data: &[u8], address: u32) -> Result<List> {
    let mut at = data_offset(address)?;
    let mut models = Vec::new();
    for _ in 0..=107 {
        let slot = u16_le(data, at)?;
        if slot == u16::MAX {
            return Ok(models);
        }
        let flags = u16_le(data, at + 2)?;
        if slot >= 107 || flags & !31 != 0 {
            return Err("Invalid RFD scene model".into());
        }
        models.push([slot, flags]);
        at += 4;
    }
    Err("Unterminated RFD model list".into())
}

impl Resources {
    pub fn preload(&self, stage: u32, layout: u32) -> Result<bool> {
        let route = if layout > 2 { 0 } else { layout };
        let offset = stage
            .checked_mul(3)
            .and_then(|i| i.checked_add(route))
            .ok_or("Invalid RFD sound stage")?;
        Ok(*self
            .sounds
            .get(offset as usize)
            .ok_or("Invalid RFD sound index")?
            != 0)
    }

    pub fn read(data: &[u8], profiles: &Profiles) -> Result<Self> {
        let mut pairs = [[0; 2]; 6];
        for (i, row) in pairs.iter_mut().flatten().enumerate() {
            *row = i16_le(data, data_offset(0x4f29d0)? + 2 * i)?;
            if !(-1..107).contains(row) {
                return Err("Invalid RFD model substitution".into());
            }
        }
        let mut pause = Vec::new();
        for (address, len, bytes) in [(0x4f1f48, 3 * 9 * 7, 0x6000), (0x4f2240, 3 * 2 * 7, 0x800)] {
            for i in 0..len {
                let offset = u32_le(data, data_offset(address)? + 4 * i)?;
                if offset > bytes - 256 {
                    return Err("Invalid RFD pause message".into());
                }
                pause.push(offset);
            }
        }
        let lists = |address, count: usize| -> Result<Vec<List>> {
            slice(data, data_offset(address)?, 4 * count)?
                .chunks_exact(4)
                .map(|slot| list(data, u32_le(slot, 0)?))
                .collect()
        };
        let mut multiplayer = lists(0x4f0640, 6)?;
        multiplayer.extend(lists(0x4f0688, 6)?);
        // Base heroes followed by unlockable fighters 86–105. The
        // original selection switch aliases 97 to Rikimaru and 99 to 98.
        let mut characters = [
            0x4f0320, 0x4f0328, 0x4f0330, 0x4f0338, 0x4f0340, 0x4f0348, 0x4f0350, 0x4f0358,
            0x4f0360, 0x4f036c, 0x4f0374, 0x4f0384, 0x4f03b4, 0x4f0394, 0x4f0320, 0x4f03a0,
            0x4f03a0, 0x4f03ac, 0x4f03c0, 0x4f03d0, 0x4f03dc, 0x4f03e8, 0x4f03f4,
        ]
        .into_iter()
        .zip((0..=2).chain(86..=105))
        .map(|(address, id)| Ok((id, list(data, address)?)))
        .collect::<Result<BTreeMap<_, _>>>()?;
        // Campaign fighters have no Versus load list. Their actor type gives
        // the mesh, but individual animations can borrow another actor's bank.
        // E.g. BS20 moves use BS02 and Echigoya borrows actions from BS08.
        for fighter in &arena::FIGHTERS[arena::GRID_FIGHTERS..] {
            let actor = &profiles.actors[&profiles.directory[usize::from(fighter.id)]];
            let slots = characters.entry(fighter.id.into()).or_default();
            if slots.is_empty() {
                slots.push([actor.identity[1].into(), 0]);
            }
            for row in profiles.animations[&actor.animations].chunks_exact(6) {
                let bank = u16_le(row, 2)?;
                // Common and multiplayer banks are loaded by the scene.
                if matches!(bank, 84..=90 | 101) || slots.iter().any(|v| v[0] == bank) {
                    continue;
                }
                if usize::from(bank) >= MODEL_SLOTS {
                    return Err("Invalid RFD fighter motion bank".into());
                }
                slots.push([bank, BORROWED_MOTION]);
            }
            slots.sort_unstable();
        }
        let actors = profiles
            .directory
            .iter()
            .enumerate()
            .map(|(id, address)| {
                let actor = &profiles.actors[address];
                let mut slots = vec![[u16::from(actor.identity[1]), 0]];
                if let Some(profile) = crate::darkness::waves::PROFILES
                    .iter()
                    .find(|p| usize::from(p.kind) == id)
                {
                    for &slot in profile.slots {
                        if !slots.iter().any(|v| v[0] == slot) {
                            slots.push([slot, 0]);
                        }
                    }
                }
                for row in profiles.animations[&actor.animations].chunks_exact(6) {
                    let bank = u16_le(row, 2)?;
                    if matches!(bank, 84..=90 | 101) || slots.iter().any(|v| v[0] == bank) {
                        continue;
                    }
                    if usize::from(bank) >= MODEL_SLOTS {
                        return Err("Invalid RFD actor motion bank".into());
                    }
                    slots.push([bank, BORROWED_MOTION]);
                }
                slots.sort_unstable();
                Ok(slots)
            })
            .collect::<Result<Vec<_>>>()?;
        let sounds = slice(data, data_offset(0x4db398)?, 93)?.try_into().unwrap();
        Ok(Self {
            catalog: Models::read(data)?,
            story: lists(0x4f0400, 31 * 3)?,
            training: [list(data, 0x4f00c4)?, list(data, 0x4f00d4)?],
            swap: [
                [list(data, 0x4efef4)?, list(data, 0x4eff1c)?],
                [list(data, 0x4eff30)?, list(data, 0x4eff58)?],
            ],
            sounds,
            pairs,
            characters,
            actors,
            pause,
            multiplayer,
        })
    }

    pub fn models(&self, stage: u32, hero: u32) -> Result<&List> {
        if stage == 26 {
            return Ok(&self.training[usize::from(hero != 0)]);
        }
        if stage > 30 || hero > 2 {
            return Err("Invalid RFD stage model list".into());
        }
        Ok(&self.story[(3 * stage + hero) as usize])
    }

    pub fn fighter(&self, character: u32) -> &List {
        self.characters
            .get(&character)
            .unwrap_or(&self.characters[&0])
    }

    pub fn actor(&self, kind: u8) -> Result<&List> {
        self.actors
            .get(usize::from(kind))
            .ok_or_else(|| "Invalid RFD actor resource type".into())
    }

    pub fn multiplayer(&self, stage: u32) -> Result<&List> {
        Ok(&self.multiplayer[match stage {
            10..=15 => stage as usize - 10,
            20..=25 => stage as usize - 14,
            _ => return Err("Invalid RFD multiplayer model list".into()),
        }])
    }

    pub fn message(&self, stage: u32, hero: u32, language: u32) -> Result<u32> {
        if hero > 2 || language >= 7 {
            return Err("Invalid RFD pause message index".into());
        }
        let row = match stage {
            0..=9 => hero * 9 + stage.min(8),
            29 | 30 => 27 + hero * 2 + stage - 29,
            _ => return Err("Invalid RFD pause message stage".into()),
        };
        Ok(self.pause[(row * 7 + language) as usize])
    }
}
