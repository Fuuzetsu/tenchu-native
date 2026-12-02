use std::{collections::BTreeMap, sync::Arc};
use tenchu_assets::{
    ReadAt, Result,
    audio::{
        bank::Bank,
        stream::{Clip, Track},
        voice::{Dialect, VoiceSet},
    },
    disc::Disc,
};
use tenchu_core::tenchu2::world::World;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Music {
    tracks: BTreeMap<u16, Track>,
    playing: Option<(u16, u32)>,
    pending: bool,
    clip: Option<Arc<Clip>>,
}

pub(super) struct DeathVoice {
    pub source: Option<(Arc<Bank>, u8)>,
    pub clip: Arc<Clip>,
}

impl Music {
    pub fn load(disc: &Disc<impl ReadAt>) -> Result<Self> {
        Ok(Self {
            tracks: tenchu_assets::tenchu2::music::cues(disc)?,
            ..Default::default()
        })
    }

    pub fn step(&mut self, world: &World, event: Option<u16>) {
        let idle = self.playing.is_none_or(|(cue, start)| {
            let track = &self.tracks[&cue];
            world.tick.wrapping_sub(start) >= (track.end - track.start) / 5
        });
        let cue = event.or_else(|| {
            idle.then(|| {
                let player = &world.actors[world.player].actor;
                let target = world.mission.targets[0]?;
                world.mission.boss_music(
                    world.controls.death_music,
                    player.health,
                    world.actors[target].actor.mission_kind(),
                )
            })?
        });
        if let Some(cue) = cue.filter(|cue| self.tracks.contains_key(cue)) {
            if self.playing.is_none_or(|(previous, _)| previous != cue) {
                self.clip = None;
            }
            self.playing = Some((cue, world.tick));
            self.pending = true;
        }
    }

    pub fn audio(&mut self, disc: &Disc<impl ReadAt>) -> Result<Option<Arc<Clip>>> {
        if !self.pending {
            return Ok(None);
        }
        let (cue, _) = self.playing.ok_or("Missing native T2 music request")?;
        if self.clip.is_none() {
            self.clip = Some(Arc::new(Clip::load(disc, &self.tracks[&cue])?));
        }
        self.pending = false;
        Ok(self.clip.clone())
    }

    pub fn death_voice(&self, cue: u16, voice: &VoiceSet) -> Option<DeathVoice> {
        if !(14..=19).contains(&cue) {
            return None;
        }
        let track = self.tracks.get(&cue)?;
        let frames = usize::try_from(u64::from((track.end - track.start) / 5) * 1470).ok()?;
        let cue = if cue % 2 == 1 && voice.gaisen_player_cue(0x49) {
            0x49
        } else {
            voice.cue(Dialect::Tenchu2, 15, true) as u8
        };
        Some(DeathVoice {
            clip: Arc::new(tenchu_audio::voice_clip(
                &voice.bank,
                i16::from(cue),
                frames,
            )?),
            source: Some((voice.bank.clone(), cue)),
        })
    }

    pub fn set_death_voice(&mut self, event: Option<u16>, voice: Option<DeathVoice>) {
        if event.is_some_and(|cue| (14..=19).contains(&cue) && self.cue() == Some(cue)) {
            // A fresh death can follow a voice preference change with the same
            // source cue. Never reuse the previous selection's decoded clip.
            self.clip = voice.map(|voice| voice.clip);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn european_death_voice(&self, cue: u16, hero: u8) -> Option<DeathVoice> {
        if !(14..=19).contains(&cue) || !self.tracks.contains_key(&cue) {
            return None;
        }
        let disc = crate::tenchu2::discs::open(tenchu_assets::tenchu2::Edition::Europe)?;
        let tracks = tenchu_assets::tenchu2::music::cues(&disc).ok()?;
        let track = tracks.get(&(14 + u16::from(hero) * 2 + cue % 2))?;
        Some(DeathVoice {
            clip: Arc::new(Clip::load(&disc, track).ok()?),
            source: None,
        })
    }

    pub fn interrupt(&mut self) {
        self.playing = None;
        self.pending = false;
        self.clip = None;
    }

    pub fn cue(&self) -> Option<u16> {
        self.playing.map(|(cue, _)| cue)
    }

    pub fn resume(&self, tick: u32, output: &crate::audio::output::Output) {
        use crate::audio::output::Command;
        if let (Some((cue, start)), Some(clip)) = (self.playing, &self.clip) {
            output.send(Command::NativeMusic(cue, clip.clone()));
            output.send(Command::SeekMusic(
                f64::from(tick.wrapping_sub(start)) / 30.0,
            ));
        }
    }

    pub fn capture<C: tenchu_assets::checkpoint::Capture>(
        &self,
        out: &mut C,
    ) -> std::result::Result<(), C::Error> {
        out.value(&self.tracks)?;
        out.value(&self.playing)?;
        out.value(&self.pending)?;
        out.value(&self.clip.is_some())?;
        if let Some(clip) = &self.clip {
            out.shared_arc(clip, true)?;
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        if self.tracks.values().any(|track| track.start >= track.end)
            || self
                .playing
                .is_some_and(|(cue, _)| !self.tracks.contains_key(&cue))
            || self.pending && self.playing.is_none()
            || self.clip.as_ref().is_some_and(|clip| {
                self.playing.is_none() || clip.rate == 0 || clip.frames.is_empty()
            })
        {
            return Err("Invalid native T2 music playback".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
