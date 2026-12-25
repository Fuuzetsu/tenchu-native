//! Substitutions are mixed only for source frames consumed by the game.
//! The original packets still drive channel reuse, stops, fades and loops.
use super::{Voice, banks::Banks};
use crate::Game;
use std::sync::Arc;
use tenchu_assets::{ReadAt, Result, audio::stream::Clip};
use tenchu_audio::library::{Library, Original, Recent, Replacement, Shared, stream_id};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Playback {
    key: String,
    choice: Option<Replacement>,
    voice: Option<Replacement>,
    phase: u64,
}

impl Playback {
    fn select(shared: &Shared, key: String, label: String, original: Original) -> Self {
        let mut library = shared.lock().unwrap();
        library.record(key.clone(), label, original);
        let choice = library.choose(&key);
        Self {
            key,
            choice,
            voice: None,
            phase: 0,
        }
    }

    pub fn effect(
        shared: Option<&Shared>,
        banks: &Banks,
        id: u16,
        group: usize,
        index: usize,
    ) -> Option<Self> {
        let voice = banks.voice(group, index);
        let mut sound = if let Some(shared) = shared {
            let (clip, key) = banks.recording(group, index)?;
            Self::select(shared, key, sound_name(id), Original::Effect(clip))
        } else {
            voice.as_ref()?;
            Self {
                key: String::new(),
                choice: None,
                voice: None,
                phase: 0,
            }
        };
        sound.voice = voice.map(|clip| Replacement {
            clip: Some(clip),
            gain: 1.,
            original: false,
        });
        Some(sound)
    }

    pub fn song(shared: &Shared, id: u16, path: &str) -> Self {
        let (key, label, original) = music(id, path);
        Self::select(shared, key, label, original)
    }

    pub fn restart(&mut self) {
        self.phase = 0;
    }

    pub fn refresh(&mut self, library: &mut Library) {
        let choice = library.choose(&self.key);
        let same = match (
            self.choice.as_ref().and_then(|r| r.clip.as_ref()),
            choice.as_ref().and_then(|r| r.clip.as_ref()),
        ) {
            (Some(old), Some(new)) => Arc::ptr_eq(old, new),
            _ => false,
        };
        if !same {
            self.phase = 0;
        }
        self.choice = choice;
    }

    pub fn mix(
        &mut self,
        gains: [f32; 2],
        repeat: bool,
        mut output: &mut [[f32; 2]],
    ) -> Result<bool> {
        let Some(choice) = self
            .choice
            .as_ref()
            .filter(|c| !c.original)
            .or(self.voice.as_ref())
        else {
            return Ok(false);
        };
        let Some(clip) = &choice.clip else {
            return Ok(true);
        };
        if clip.frames.is_empty() || clip.rate == 0 {
            return Ok(false);
        }
        let end = clip.frames.len() as u64 * 48000;
        let step = u64::from(clip.rate);
        let volume = gains.map(|gain| gain * choice.gain);
        let voice = Voice {
            channels: 2,
            ..Voice::default()
        };
        while !output.is_empty() {
            if self.phase >= end {
                if !repeat {
                    break;
                }
                self.phase %= end;
            }
            let n = output.len().min((end - self.phase).div_ceil(step) as usize);
            let (span, rest) = output.split_at_mut(n);
            voice.mix(
                bytemuck::cast_slice(&clip.frames),
                volume,
                self.phase,
                clip.rate,
                span,
            )?;
            self.phase += step * n as u64;
            output = rest;
        }
        Ok(true)
    }
}

fn music(id: u16, path: &str) -> (String, String, Original) {
    let name = path.rsplit('\\').next().unwrap_or(path);
    (
        format!("rfd:music:{id:02}"),
        format!("RFD music {id:02} · {name}"),
        Original::RfdMusic(name.into()),
    )
}

fn sound_name(id: u16) -> String {
    match id {
        27 => "RFD · blocked strike (27)".into(),
        56 => "RFD · weapon clash and trap (56)".into(),
        66 => "RFD · sustained blade clash (66)".into(),
        _ => format!("RFD sound {id:04}"),
    }
}

impl<S: ReadAt> Game<S> {
    /// Local soundtrack for looping mission cues. Keep the disc stream running
    /// so its timing and fades still apply and switching back is immediate.
    pub fn set_mission_music(&mut self, clip: Option<&Arc<Clip>>) {
        let slot = &mut self.host.audio.mission_music;
        let Some(clip) = clip else {
            *slot = None;
            return;
        };
        if slot
            .as_ref()
            .and_then(|p| p.choice.as_ref()?.clip.as_ref())
            .is_some_and(|old| Arc::ptr_eq(old, clip))
        {
            return;
        }
        *slot = Some(Playback {
            key: String::new(),
            choice: Some(Replacement {
                clip: Some(clip.clone()),
                gain: 1.,
                original: false,
            }),
            voice: None,
            phase: 0,
        });
    }

    pub fn set_sound_library(&mut self, library: Shared) {
        self.host.audio.generation = library.lock().unwrap().generation;
        self.host.audio.effects.library = Some(library);
    }

    /// The music table is indexed by script ID. Two cues can share a file.
    pub fn audio_shortcuts(&self) -> Vec<Recent> {
        let mut choices = Vec::new();
        for id in [27, 56, 66] {
            if let Ok(clip) = self.sound_clip(id) {
                choices.push((
                    stream_id(&clip),
                    sound_name(id),
                    Original::Effect(Arc::new(clip)),
                ));
            }
        }
        for id in 0..tenchu_assets::darkness::music::TRACK_COUNT {
            choices.push(music(id, self.host.files.music_path(id)));
        }
        choices
            .into_iter()
            .map(|(id, name, original)| Recent {
                id,
                name,
                count: 0,
                original,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::audio::stream::Clip;
    use tenchu_audio::library::{Rule, Selection};
    fn clip() -> Arc<Clip> {
        Arc::new(Clip {
            rate: 24000,
            frames: vec![[32767, -32768], [0, 0]],
        })
    }

    #[test]
    fn short_music_wraps_at_fractional_rates_and_a_one_shot_stops() -> Result<()> {
        let library = Shared::default();
        let rule = Rule {
            clips: vec![clip()],
            selection: Selection::First,
            gain: 0.5,
            muted: false,
        };
        library
            .lock()
            .unwrap()
            .install(true, [("rfd:music:03".into(), rule)].into());
        let mut playback = Playback::song(&library, 3, "test.wma");
        let mut out = [[0.; 2]; 7];
        playback.mix([1., 0.5], false, &mut out)?;
        assert_eq!(out[0][1], -0.25);
        assert_eq!(out[1][1], -0.125);
        assert_eq!(out[4], [0.; 2]);
        playback.mix([1., 0.5], true, &mut out[4..])?;
        assert_eq!(out[4], out[0]);
        assert_eq!(out[5], out[1]);
        Ok(())
    }
}
