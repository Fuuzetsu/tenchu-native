//! The stage bank can finish before models start loading. Resolve the
//! selections from the same menu choices as the stage resource list.
use super::{Audio, Bank, Files, ReadAt, Result, Sample};
use crate::tools::Tools;
use std::{collections::BTreeSet, sync::Arc};

pub(crate) struct Cast<'a> {
    pub(super) players: [Option<u8>; 2],
    others: &'a [u8],
    waves: Option<&'a crate::waves::Active>,
}

impl<'a> Cast<'a> {
    pub(crate) fn new(tools: &'a Tools, stage: u16) -> Self {
        if let Some(arena) = &tools.arena {
            let ids = &arena.config.fighters;
            return Self {
                players: [Some(ids[0]), Some(ids[1])],
                others: &ids[2..],
                waves: None,
            };
        }
        let moveset = |i: usize| {
            tenchu_assets::darkness::arena::fighter(tools.tweaks.movesets[i]?).map(|f| f.id)
        };
        let players = if crate::campaign::multiplayer(stage.into()) {
            std::array::from_fn(|i| tools.roster[i].or_else(|| moveset(i)))
        } else if matches!(stage, 0..=9 | 17 | 29 | 30) {
            [moveset(0), None]
        } else {
            [None; 2]
        };
        Self {
            players,
            others: &[],
            waves: tools.waves.as_ref(),
        }
    }

    fn profiles(self) -> BTreeSet<u8> {
        let mut cast: BTreeSet<_> = self.players.into_iter().flatten().collect();
        cast.extend(self.others);
        if let Some(active) = self.waves {
            for wave in &active.mission.waves {
                cast.extend(wave.enemies.iter().map(|enemy| enemy.kind));
            }
        }
        cast
    }
}

// The two off-grid multiplayer profiles point at Rikimaru's voice table.
// Their campaign versions have the same event slots and their own recordings.
fn voice_profile(id: u8) -> u8 {
    match id {
        88 => 28,
        89 => 29,
        _ => id,
    }
}

impl Audio {
    pub(crate) fn fighter_voice(
        &self,
        profiles: &tenchu_assets::darkness::motions::profiles::Profiles,
        fighter: u8,
        player: u8,
        index: usize,
    ) -> Option<u16> {
        let profile = voice_profile(fighter);
        if profile == fighter
            || self.mute_extra_voices
            || self
                .banks
                .voices
                .get(usize::from(player))
                .is_some_and(Option::is_some)
        {
            return None;
        }
        let actor = &profiles.actors[&profiles.directory[usize::from(profile)]];
        let table = &profiles.voices[&actor.voices];
        let [lo, hi] = *table.get(index * 2..)?.first_chunk::<2>()?;
        let sound = u16::from_le_bytes([lo, hi]);
        self.banks.sample(sound).map(|_| sound)
    }
}

impl Bank {
    pub(super) fn supplement(&mut self, files: &Files<impl ReadAt>, cast: Cast<'_>) -> Result<()> {
        let mut voices = BTreeSet::new();
        let mut needed = BTreeSet::new();
        let profiles = &files.profiles;
        for id in cast.profiles() {
            let actor = &profiles.actors[&profiles.directory[usize::from(voice_profile(id))]];
            voices.extend(
                profiles.voices[&actor.voices]
                    .chunks_exact(2)
                    .map(|v| u16::from_le_bytes([v[0], v[1]]))
                    .filter(|id| (3001..4000).contains(id)),
            );
            needed.extend(files.cues.stage_sounds(actor.events));
            // The BS04 attack handler, projectile and EM08 gun call these
            // directly, outside the animation's frame event list.
            match actor.identity[1] {
                19 => needed.extend([3188, 3202, 3204, 3244, 3245, 3246]),
                43 => needed.extend([3202, 3204, 3205]),
                _ => {}
            }
        }
        needed.extend(&voices);
        needed.retain(|id| {
            self.mapping
                .get(usize::from(*id - 3001))
                .is_none_or(|cue| cue % 1000 == 0)
        });
        let mut sounds = tenchu_assets::darkness::sounds::stage_effects(
            files.disc(),
            &files.sounds,
            self.japanese,
            needed,
        )?;
        if sounds.is_empty() {
            return Ok(());
        }
        // Voice rows are contiguous so the mixer can mute them without
        // changing any stage cues, channel lifetimes or attack sounds.
        sounds.sort_by_key(|s| voices.contains(&s.id));
        let data = Arc::make_mut(&mut self.data);
        let end = data.rows.len() + sounds.len();
        if end > 999 {
            return Err("RFD stage sound table is full".into());
        }
        let start = data.rows.len() + sounds.partition_point(|s| !voices.contains(&s.id));
        data.extra_voices = start..end;
        for effect in sounds {
            let start = data.resident.len();
            data.resident.extend_from_slice(&effect.pcm);
            data.rows.push(Sample {
                rate: effect.rate,
                resident: start..data.resident.len(),
                stream: 0..0,
            });
            let index = usize::from(effect.id - 3001);
            if self.mapping.len() <= index {
                self.mapping.resize(index + 1, 0);
            }
            self.mapping[index] = 3000 + data.rows.len() as u16;
        }
        Ok(())
    }
}
