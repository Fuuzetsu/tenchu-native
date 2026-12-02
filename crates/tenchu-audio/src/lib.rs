mod ambience;
mod envelope;
mod thunder;
pub use ambience::Ambience;
pub use thunder::{ThunderCue, ThunderStyle};

mod tenchu2;
mod voice;
use std::sync::Arc;
use tenchu_assets::audio::{bank::Bank, stream::Clip};
use voice::Voice;
pub use voice::clip as voice_clip;

struct Music {
    clip: Arc<Clip>,
    position: f64,
    elapsed: f64,
    end: Option<f64>,
    step: f64,
    repeat: bool,
}

impl Music {
    fn new(clip: Arc<Clip>, rate: u32, repeat: bool) -> Option<Self> {
        (!clip.frames.is_empty()).then(|| Self {
            step: f64::from(clip.rate) / f64::from(rate),
            clip,
            position: 0.0,
            elapsed: 0.0,
            end: None,
            repeat,
        })
    }

    fn finished(&self) -> bool {
        self.end.is_some_and(|end| self.elapsed >= end)
            || !self.repeat && self.position >= self.clip.frames.len() as f64
    }

    fn frame(&mut self) -> Option<[f32; 2]> {
        if self.finished() {
            return None;
        }
        let length = self.clip.frames.len();
        self.position %= length as f64;
        let index = self.position as usize;
        let next = if index + 1 < length {
            index + 1
        } else if self.repeat {
            0
        } else {
            index
        };
        let fraction = self.position.fract() as f32;
        let frame = std::array::from_fn(|channel| {
            let a = f32::from(self.clip.frames[index][channel]);
            let b = f32::from(self.clip.frames[next][channel]);
            (a + (b - a) * fraction) / 32768.0
        });
        self.position += self.step;
        self.elapsed += 1.0;
        Some(frame)
    }
}

enum Preview {
    Music(Music),
    Effect(Voice),
    Clip(ClipVoice),
}

struct ClipVoice {
    music: Music,
    gain: [f32; 2],
}

enum Effect {
    Source(Voice),
    Clip(ClipVoice),
}

impl Effect {
    fn during_pause(&self) -> bool {
        matches!(self, Self::Source(voice) if voice.during_pause)
    }

    fn frame(&mut self, ticks: u64) -> Option<[f32; 2]> {
        match self {
            Self::Source(voice) => voice.frame(ticks),
            Self::Clip(voice) => voice.frame(),
        }
    }
}

impl ClipVoice {
    fn frame(&mut self) -> Option<[f32; 2]> {
        self.music
            .frame()
            .map(|frame| std::array::from_fn(|i| frame[i] * self.gain[i]))
    }
}

pub struct Mixer {
    bank: Option<Arc<Bank>>,
    voices: [Option<Effect>; 24],
    next_voice: usize,
    music: Option<Music>,
    background_music: Option<Music>,
    background_active: bool,
    background_seconds: f64,
    preview: Option<Preview>,
    clips: Vec<ClipVoice>,
    thunder: [Option<thunder::Thunder>; 2],
    ambience: Option<ambience::Bed>,
    soundscape: Option<tenchu2::Soundscape>,
    rate: u32,
    envelope_clock: u64,
    pause_envelope_clock: u64,
    pub paused: bool,
    pub music_while_paused: bool,
    pub volume: f32,
    pub music_volume: f32,
    pub effects_volume: f32,
    pub stereo: bool,
}

impl Mixer {
    pub fn new(rate: u32) -> Self {
        assert!(rate > 0);
        Self {
            bank: None,
            voices: std::array::from_fn(|_| None),
            next_voice: 0,
            music: None,
            background_music: None,
            background_active: false,
            background_seconds: 0.0,
            preview: None,
            clips: Vec::new(),
            thunder: [None, None],
            ambience: None,
            soundscape: None,
            rate,
            envelope_clock: 0,
            pause_envelope_clock: 0,
            paused: false,
            music_while_paused: false,
            volume: 0.5,
            music_volume: 1.0,
            effects_volume: 1.0,
            stereo: true,
        }
    }

    pub fn set_bank(&mut self, bank: Arc<Bank>) {
        self.bank = Some(bank);
        self.clear_effects();
    }

    pub fn clear_effects(&mut self) {
        self.background_active = false;
        self.voices = std::array::from_fn(|_| None);
        self.preview = None;
        self.clips.clear();
        self.thunder = [None, None];
        self.ambience = None;
        self.soundscape = None;
    }

    pub fn tenchu2_ambience(&mut self, ambience: tenchu_assets::tenchu2::music::Ambience) {
        self.soundscape = Some(tenchu2::Soundscape::new(ambience, self.rate));
    }

    pub fn ambience(&mut self, ambience: Ambience) {
        if ambience.rain > 0.0 || ambience.wind > 0.0 || self.ambience.is_some() {
            self.ambience
                .get_or_insert_with(|| ambience::Bed::new(self.rate))
                .set(ambience);
        }
    }

    pub fn thunder(&mut self, cue: Option<ThunderCue>) {
        if let Some(cue) = cue.filter(|c| c.strength > 0.0) {
            self.thunder[1] = if cue.style == ThunderStyle::Simple {
                None
            } else {
                self.thunder[0].take()
            };
            self.thunder[0] = Some(thunder::Thunder::new(cue, self.rate));
        } else {
            self.thunder = [None, None];
        }
    }

    pub fn play(&mut self, id: i16, volume: u8, pan: u8) {
        self.play_note(id, volume, pan, 36);
    }

    pub fn play_from(&mut self, bank: &Arc<Bank>, id: i16, volume: u8, pan: u8) {
        self.next_voice = (self.next_voice + 1) % self.voices.len();
        if let Some(voice) = Voice::new(bank, id, volume, pan, 36, self.rate, false) {
            self.voices[self.next_voice] = Some(Effect::Source(voice));
        }
    }

    pub fn play_ui(&mut self, id: i16, volume: u8, pan: u8) {
        self.play_note_inner(id, volume, pan, 36, true);
    }

    pub fn play_note(&mut self, id: i16, volume: u8, pan: u8, note: u8) {
        self.play_note_inner(id, volume, pan, note, false);
    }

    pub fn play_at(&mut self, slot: usize, id: i16, volume: [u8; 2], note: u8) {
        if let Some(slot) = self.voices.get_mut(slot)
            && let Some(voice) = self
                .bank
                .as_ref()
                .and_then(|bank| Voice::stereo(bank, id, volume, note, self.rate))
        {
            *slot = Some(Effect::Source(voice));
        }
    }

    pub fn play_at_from(
        &mut self,
        bank: &Arc<Bank>,
        slot: usize,
        id: i16,
        volume: [u8; 2],
        note: u8,
    ) {
        if let Some(slot) = self.voices.get_mut(slot)
            && let Some(voice) = Voice::stereo(bank, id, volume, note, self.rate)
        {
            *slot = Some(Effect::Source(voice));
        }
    }

    fn play_note_inner(&mut self, id: i16, volume: u8, pan: u8, note: u8, during_pause: bool) {
        self.next_voice = (self.next_voice + 1) % self.voices.len();
        if let Some(voice) = self
            .bank
            .as_ref()
            .and_then(|bank| Voice::new(bank, id, volume, pan, note, self.rate, during_pause))
        {
            self.voices[self.next_voice] = Some(Effect::Source(voice));
        }
    }

    /// Replace one T1 event, retaining the source's round-robin voice allocation.
    pub fn replace_effect(&mut self, clip: Arc<Clip>, volume: u8, pan: u8) {
        self.next_voice = (self.next_voice + 1) % self.voices.len();
        let volume = f32::from(volume.min(127)) / 127.0;
        let pan = pan.min(127);
        self.replace_effect_at(
            self.next_voice,
            clip,
            [
                volume * (f32::from(127 - pan) / 63.0).min(1.0),
                volume * (f32::from(pan) / 64.0).min(1.0),
            ],
        );
    }

    /// Replace one T2 event in its already allocated source voice.
    pub fn replace_effect_stereo(&mut self, slot: usize, clip: Arc<Clip>, volume: [u8; 2]) {
        self.replace_effect_at(slot, clip, volume.map(|v| f32::from(v.min(127)) / 127.0));
    }

    fn replace_effect_at(&mut self, slot: usize, clip: Arc<Clip>, gain: [f32; 2]) {
        if let Some(slot) = self.voices.get_mut(slot)
            && let Some(music) = Music::new(clip, self.rate, false)
        {
            *slot = Some(Effect::Clip(ClipVoice { music, gain }));
        }
    }

    pub fn music(&mut self, clip: Option<Arc<Clip>>, repeat: bool) {
        self.music = clip.and_then(|clip| Music::new(clip, self.rate, repeat));
    }

    /// Loop a replacement only within the original cue's decoded playback window.
    pub fn music_window(&mut self, clip: Arc<Clip>, seconds: f64) {
        self.music(Some(clip), true);
        if let Some(music) = &mut self.music {
            music.end = Some(seconds.max(0.0) * f64::from(self.rate));
        }
    }

    pub fn music_seconds(&self) -> Option<f64> {
        self.music
            .as_ref()
            .filter(|music| !music.finished())
            .map(|music| music.elapsed / f64::from(self.rate))
    }

    pub fn background_music(&mut self, clip: Option<Arc<Clip>>) {
        if match (&self.background_music, &clip) {
            (None, None) => true,
            (Some(music), Some(clip)) => Arc::ptr_eq(&music.clip, clip),
            _ => false,
        } {
            return;
        }
        self.background_music = clip.and_then(|clip| Music::new(clip, self.rate, true));
        if let Some(music) = &mut self.background_music {
            music.position = self.background_seconds * f64::from(music.clip.rate);
        }
    }

    pub fn background_active(&mut self, active: bool, seconds: Option<f64>) {
        self.background_active = active;
        if let Some(seconds) = seconds {
            self.background_seconds = if seconds.is_finite() {
                seconds.max(0.0)
            } else {
                0.0
            };
            if let Some(music) = &mut self.background_music {
                music.position = self.background_seconds * f64::from(music.clip.rate);
            }
        }
    }

    pub fn preview(&mut self, clip: Option<Arc<Clip>>) {
        self.preview = clip
            .and_then(|clip| Music::new(clip, self.rate, false))
            .map(Preview::Music);
    }

    pub fn play_clip(&mut self, clip: Arc<Clip>, volume: u8, pan: u8, preview: bool) {
        let Some(music) = Music::new(clip, self.rate, false) else {
            return;
        };
        let volume = f32::from(volume.min(127)) / 127.0;
        let pan = pan.min(127);
        let voice = ClipVoice {
            music,
            gain: [
                volume * (f32::from(127 - pan) / 63.0).min(1.0),
                volume * (f32::from(pan) / 64.0).min(1.0),
            ],
        };
        if preview {
            self.preview = Some(Preview::Clip(voice));
        } else {
            if self.clips.len() == 16 {
                self.clips.remove(0);
            }
            self.clips.push(voice);
        }
    }

    pub fn preview_effect(&mut self, id: i16) {
        self.preview = self
            .bank
            .as_ref()
            .and_then(|bank| Voice::new(bank, id, 127, 64, 36, self.rate, true))
            .map(Preview::Effect);
    }

    pub fn preview_from(&mut self, bank: &Arc<Bank>, id: i16, volume: u8, pan: u8) {
        self.preview = Voice::new(bank, id, volume, pan, 36, self.rate, true).map(Preview::Effect);
    }

    pub fn seek_music(&mut self, seconds: f64) {
        if let Some(music) = &mut self.music {
            let position = seconds.max(0.0) * f64::from(music.clip.rate);
            music.position = if position.is_finite() { position } else { 0.0 };
            music.elapsed = music.position / f64::from(music.clip.rate) * f64::from(self.rate);
        }
    }

    pub fn frame(&mut self) -> [f32; 2] {
        let clock = if self.paused {
            &mut self.pause_envelope_clock
        } else {
            &mut self.envelope_clock
        };
        *clock += 44100;
        let ticks = *clock / u64::from(self.rate);
        *clock %= u64::from(self.rate);
        let mut output = [0.0; 2];
        for slot in &mut self.voices {
            let Some(voice) = slot else {
                continue;
            };
            if self.paused && !voice.during_pause() {
                continue;
            }
            if let Some(frame) = voice.frame(ticks) {
                for (out, sample) in output.iter_mut().zip(frame) {
                    *out += sample;
                }
            } else {
                *slot = None;
            }
        }
        if !self.paused {
            self.clips.retain_mut(|voice| {
                let Some(frame) = voice.frame() else {
                    return false;
                };
                for (out, sample) in output.iter_mut().zip(frame) {
                    *out += sample;
                }
                true
            });
            for slot in &mut self.thunder {
                if let Some(thunder) = slot {
                    if thunder.finished() {
                        *slot = None;
                    } else {
                        for (out, sample) in output.iter_mut().zip(thunder.frame()) {
                            *out += sample;
                        }
                    }
                }
            }
        }
        if !self.paused
            && let Some(rain) = &mut self.ambience
        {
            if rain.finished() {
                self.ambience = None;
            } else {
                for (out, sample) in output.iter_mut().zip(rain.frame()) {
                    *out += sample;
                }
            }
        }
        if !self.paused
            && let Some(soundscape) = &mut self.soundscape
        {
            for (out, sample) in output.iter_mut().zip(soundscape.frame(ticks)) {
                *out += sample;
            }
        }
        output = output.map(|v| v * self.effects_volume);
        let (preview, mute_music) = match &mut self.preview {
            Some(Preview::Clip(voice)) => (
                voice.frame().map(|f| f.map(|s| s * self.effects_volume)),
                false,
            ),
            Some(Preview::Music(music)) => (
                music.frame().map(|f| f.map(|s| s * self.music_volume)),
                true,
            ),
            Some(Preview::Effect(voice)) => (
                voice
                    .frame(ticks)
                    .map(|f| f.map(|s| s * self.effects_volume)),
                false,
            ),
            None => (None, false),
        };
        if preview.is_none() {
            self.preview = None;
        }
        if (!self.paused || self.music_while_paused)
            && let Some(music) = &mut self.music
        {
            if let Some(frame) = music.frame() {
                if !mute_music || preview.is_none() {
                    for (out, sample) in output.iter_mut().zip(frame) {
                        *out += sample * self.music_volume;
                    }
                }
            } else {
                self.music = None;
            }
        }
        if self.background_active && (!self.paused || self.music_while_paused) {
            self.background_seconds += 1.0 / f64::from(self.rate);
            if let Some(music) = &mut self.background_music
                && let Some(frame) = music.frame()
                && self.music.is_none()
                && (!mute_music || preview.is_none())
            {
                for (out, sample) in output.iter_mut().zip(frame) {
                    *out += sample * self.music_volume;
                }
            }
        }
        if let Some(frame) = preview {
            for (out, sample) in output.iter_mut().zip(frame) {
                *out += sample;
            }
        }
        if !self.stereo {
            output = [(output[0] + output[1]) * 0.5; 2];
        }
        output.map(|v| (v * self.volume).clamp(-1.0, 1.0))
    }

    pub fn render(&mut self, output: &mut [[f32; 2]]) {
        for frame in output {
            *frame = self.frame();
        }
    }
}

#[cfg(test)]
mod tests;
