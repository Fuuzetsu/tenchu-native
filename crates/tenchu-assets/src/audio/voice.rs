use super::bank::Bank;
use crate::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dialect {
    Gaisen,
    Tenchu2,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VoiceSet {
    pub bank: Arc<Bank>,
    pub dialect: Dialect,
    pub weapon_cue_program: Option<u8>,
}

#[derive(Clone)]
pub struct Sourced<T> {
    pub context: Option<super::context::Context>,
    pub sound: T,
    pub bank: Option<Arc<Bank>>,
    pub combat: Option<CombatSound>,
    // Original Gaisen player death cue, before an optional voice translation.
    pub player_death: Option<i16>,
    // Equivalent campaign weapon cue for custom rules on an imported sound.
    pub campaign_sound: Option<(Arc<Bank>, i16)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatSound {
    Block,
    Clash,
}

impl<T> From<T> for Sourced<T> {
    fn from(sound: T) -> Self {
        Self {
            sound,
            bank: None,
            combat: None,
            player_death: None,
            campaign_sound: None,
            context: None,
        }
    }
}

impl VoiceSet {
    /// T1 hero packs retain global player vocals at their original program 4 IDs.
    pub fn gaisen_player_cue(&self, id: i16) -> bool {
        self.dialect == Dialect::Gaisen
            && matches!(id, 0x48 | 0x49 | 0x4c)
            && self.bank.programs.get(4).is_some_and(Option::is_some)
    }

    pub fn extract(source: &Bank, program: usize, dialect: Dialect) -> Result<Self> {
        let mut bank = Bank {
            volume: source.volume,
            pan: source.pan,
            programs: Vec::new(),
            samples: Vec::new(),
        };
        bank.import_program(source, program)?;
        Ok(Self {
            bank: Arc::new(bank),
            dialect,
            weapon_cue_program: None,
        })
    }

    pub fn extract_impacts(source: &Bank, program: usize, dialect: Dialect) -> Result<Self> {
        let mut program = source
            .programs
            .get(program)
            .and_then(Option::as_ref)
            .filter(|p| p.tones.len() == 16)
            .ok_or("Missing unarmed impact sounds")?
            .clone();
        let mut samples = vec![super::adpcm::Sample {
            frames: Vec::new(),
            loop_start: None,
        }];
        for (id, tone) in program.tones.iter_mut().enumerate() {
            if matches!(id, 2 | 4 | 5) {
                samples.push(
                    source
                        .samples
                        .get(tone.sample)
                        .ok_or("Invalid unarmed impact sample")?
                        .clone(),
                );
                tone.sample = samples.len() - 1;
            } else {
                tone.sample = 0;
                tone.volume = 0;
            }
        }
        let voice = Self {
            bank: Arc::new(Bank {
                volume: source.volume,
                pan: source.pan,
                programs: vec![Some(program)],
                samples,
            }),
            dialect,
            weapon_cue_program: None,
        };
        voice.validate_impacts()?;
        Ok(voice)
    }

    pub fn validate_impacts(&self) -> Result<()> {
        let bank = &self.bank;
        let valid = bank.programs.len() == 1
            && matches!(bank.samples.len(), 3 | 4)
            && bank.samples[0].frames.is_empty()
            && self.weapon_cue_program.is_none()
            && bank.programs[0].as_ref().is_some_and(|program| {
                program.tones.len() == 16
                    && program.tones.iter().enumerate().all(|(id, tone)| {
                        if id == 2 && bank.samples.len() == 4 {
                            tone.sample == 1 && !bank.samples[1].frames.is_empty()
                        } else if matches!(id, 4 | 5) {
                            tone.sample == id + bank.samples.len() - 6
                                && !bank.samples[tone.sample].frames.is_empty()
                        } else {
                            tone.sample == 0 && tone.volume == 0
                        }
                    })
            })
            && bank.samples.iter().all(|sample| {
                sample.frames.len() <= 44100 * 5
                    && sample.loop_start.is_none_or(|at| at < sample.frames.len())
            });
        if !valid {
            return Err("Invalid unarmed impact sounds".into());
        }
        Ok(())
    }

    pub fn has_unarmed_swing(&self) -> bool {
        self.bank
            .programs
            .first()
            .and_then(Option::as_ref)
            .and_then(|p| p.tones.get(2))
            .is_some_and(|t| {
                t.volume > 0
                    && self
                        .bank
                        .samples
                        .get(t.sample)
                        .is_some_and(|s| !s.frames.is_empty())
            })
    }

    pub fn cue(&self, host: Dialect, id: u8, dead: bool) -> i16 {
        if id <= 1
            && let Some(program) = self.weapon_cue_program
        {
            return i16::from(program) * 16 + i16::from(id);
        }
        let id = match (host, self.dialect) {
            (Dialect::Gaisen, Dialect::Tenchu2) => match id {
                6 | 7 => 13,
                8 => {
                    if dead {
                        15
                    } else {
                        14
                    }
                }
                9 => 10,
                10 => 11,
                11 => 12,
                12 => 7,
                13 => 8,
                14 => 9,
                15 => 6,
                id => id,
            },
            (Dialect::Tenchu2, Dialect::Gaisen) => match id {
                6 => 15,
                7 => 12,
                8 => 13,
                9 => 14,
                10 => 9,
                11 => 10,
                12 => 11,
                13 => 6,
                14 | 15 => 8,
                id => id,
            },
            _ => id,
        };
        i16::from(id)
    }
}
