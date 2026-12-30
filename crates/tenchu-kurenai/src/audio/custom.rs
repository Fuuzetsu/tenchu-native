//! Local shortcuts replace samples only. The disc still drives music DMA,
//! fades, effect allocation, timing and pitch RNG. A replay can therefore
//! use the current user's preferences without embedding any audio files.
use super::{Audio, SAMPLE_RATE};
use std::sync::Arc;
use tenchu_assets::audio::stream::Clip;
use tenchu_audio::library::{Library, Replacement, Shared};

#[derive(Default, Clone)]
pub struct CustomAudio {
    pub block: Option<Arc<Clip>>,
    pub clash: Option<Arc<Clip>>,
    pub mission: Option<Arc<Clip>>,
    pub boss: Option<Arc<Clip>>,
    pub finale: Option<Arc<Clip>>,
}

impl Audio {
    pub fn set_custom_audio(&mut self, clips: CustomAudio) {
        self.effects.custom = [clips.block, clips.clash];
        self.music.custom = [clips.mission, clips.boss, clips.finale];
    }
}

/// A selected variant is tied to a source play, including a long-lived
/// loop. Edits may refresh it, but an IOP timer interrupt never draws a
/// variant or advances the game's RNG.
#[derive(Default)]
pub(super) struct Choices {
    specific: Option<Replacement>,
    shortcut: Option<Replacement>,
}

impl Choices {
    pub(super) fn select(
        library: &mut Library,
        sound: &str,
        episode: Option<&str>,
        shortcut: Option<&str>,
        play: bool,
    ) -> Self {
        let mut pick = |key: &str| {
            if play {
                library.choose(key)
            } else {
                library.current(key)
            }
            .filter(|r| !r.original)
        };
        let specific = episode.and_then(&mut pick).or_else(|| pick(sound));
        let shortcut = if specific.is_none() {
            shortcut.and_then(pick)
        } else {
            None
        };
        Self { specific, shortcut }
    }

    pub(super) fn sample(
        &self,
        direct: Option<&Clip>,
        fallback: Option<&Clip>,
        frame: impl FnOnce() -> Option<u64>,
        repeat: bool,
    ) -> Option<[i16; 2]> {
        let choice = self
            .specific
            .as_ref()
            .or_else(|| self.shortcut.as_ref().filter(|_| direct.is_none()));
        if let Some(choice) = choice {
            let Some(clip) = &choice.clip else {
                return Some([0; 2]);
            };
            let pair = sample(clip, frame()?, repeat)?;
            return Some(pair.map(|v| (f32::from(v) * choice.gain) as i16));
        }
        sample(direct.or(fallback)?, frame()?, repeat)
    }
}

impl Audio {
    pub fn set_sound_library(&mut self, library: Shared) {
        if self
            .effects
            .library
            .as_ref()
            .is_some_and(|active| Arc::ptr_eq(active, &library))
        {
            return;
        }
        self.effects.library = Some(library);
        self.effects.generation = None;
        self.refresh_library();
    }

    /// The default track follows all explicit cue and music shortcuts.
    pub fn set_music_fallback(&mut self, clip: Option<Arc<Clip>>) {
        self.music.fallback = clip;
    }

    pub(super) fn refresh_library(&mut self) {
        let Some(shared) = self.effects.library.clone() else {
            return;
        };
        let mut library = shared.lock().unwrap();
        if self.effects.generation != Some(library.generation) {
            self.effects.generation = Some(library.generation);
            self.effects.refresh(&mut library);
            self.music.select(&mut library, false);
        }
    }
}

/// Frames are addressed on the source playback clock. Replacing or removing
/// a clip in flight leaves the native playhead and checkpoint offsets alone.
pub(super) fn sample(clip: &Clip, frame: u64, repeat: bool) -> Option<[i16; 2]> {
    if clip.rate == 0 || clip.frames.is_empty() {
        return None;
    }
    let rate = u64::from(SAMPLE_RATE);
    let phase = frame.checked_mul(u64::from(clip.rate))?;
    let index = phase / rate;
    let end = clip.frames.len() as u64;
    if index >= end && !repeat {
        return Some([0; 2]);
    }
    let index = (index % end) as usize;
    let first = clip.frames[index];
    let part = (phase % rate) as i64;
    if part == 0 {
        return Some(first);
    }
    let next =
        clip.frames
            .get(index + 1)
            .copied()
            .unwrap_or(if repeat { clip.frames[0] } else { first });
    Some(std::array::from_fn(|c| {
        let a = i64::from(first[c]);
        let b = i64::from(next[c]);
        (a + (b - a) * part / rate as i64) as i16
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_tail_silences_while_music_interpolates_across_the_wrap() {
        let clip = Clip {
            rate: 24000,
            frames: vec![[32000, -32000], [-32000, 32000]],
        };
        assert_eq!(sample(&clip, 1, false), Some([0; 2]));
        assert_eq!(sample(&clip, 3, false), Some(clip.frames[1]));
        assert_eq!(sample(&clip, 3, true), Some([0; 2]));
        assert_eq!(sample(&clip, 4, false), Some([0; 2]));
        assert_eq!(sample(&clip, 4, true), Some(clip.frames[0]));
    }
}
