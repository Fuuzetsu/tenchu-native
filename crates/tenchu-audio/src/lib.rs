mod ambience;
mod envelope;
mod thunder;
pub use ambience::Ambience;
pub use thunder::{ThunderCue, ThunderStyle};

pub mod library;
mod tenchu2;
mod voice;
use std::sync::Arc;
use tenchu_assets::audio::{bank::Bank, stream::Clip};
use voice::Voice;
pub use voice::clip as voice_clip;

pub struct Music {
    clip: Arc<Clip>,
    position: f64,
    elapsed: f64,
    end: Option<f64>,
    step: f64,
    repeat: bool,
    gain: f32,
}

impl Music {
    pub fn new(clip: Arc<Clip>, rate: u32, repeat: bool) -> Option<Self> {
        (!clip.frames.is_empty()).then(|| Self {
            step: f64::from(clip.rate) / f64::from(rate),
            clip,
            position: 0.0,
            elapsed: 0.0,
            end: None,
            repeat,
            gain: 1.0,
        })
    }

    fn finished(&self) -> bool {
        self.end.is_some_and(|end| self.elapsed >= end)
            || !self.repeat && self.position >= self.clip.frames.len() as f64
    }

    pub fn uses(&self, clip: &Arc<Clip>) -> bool {
        Arc::ptr_eq(&self.clip, clip)
    }

    pub fn frame(&mut self) -> Option<[f32; 2]> {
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
        Some(frame.map(|s| s * self.gain))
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
    during_pause: bool,
}

enum Effect {
    Source(Voice),
    Clip(ClipVoice),
    Loop(ClipVoice, Box<Voice>),
}

impl Effect {
    fn source(
        voice: Voice,
        rate: u32,
        library: Option<&library::Shared>,
        fallback: Option<Arc<Clip>>,
        context: Option<tenchu_assets::audio::context::Context>,
        campaign: Option<(&Arc<Bank>, i16)>,
    ) -> Option<Self> {
        let replacement = library.and_then(|lib| {
            library::voice(lib, &voice.bank, voice.id, voice.note, context, campaign)
        });
        if replacement.is_none()
            && let Some(clip) = fallback
        {
            return Music::new(clip, rate, false).map(|music| {
                Self::Clip(ClipVoice {
                    music,
                    gain: voice.event_gain,
                    during_pause: voice.during_pause,
                })
            });
        }
        if let Some(replacement) = replacement {
            if replacement.original {
                return Some(Self::Source(voice));
            }
            let mut music = Music::new(replacement.clip?, rate, voice.looping)?;
            music.step *= ((f64::from(voice.note) - 36.0) / 12.0).exp2();
            music.gain = replacement.gain;
            let clip = ClipVoice {
                music,
                gain: voice.volume,
                during_pause: voice.during_pause,
            };
            Some(if voice.looping {
                Self::Loop(clip, Box::new(voice))
            } else {
                Self::Clip(clip)
            })
        } else {
            Some(Self::Source(voice))
        }
    }

    fn during_pause(&self) -> bool {
        match self {
            Self::Source(v) => v.during_pause,
            Self::Clip(v) | Self::Loop(v, _) => v.during_pause,
        }
    }

    fn frame(&mut self, ticks: u64) -> Option<[f32; 2]> {
        match self {
            Self::Source(voice) => voice.frame(ticks),
            Self::Clip(voice) => voice.frame(),
            Self::Loop(clip, source) => {
                source.frame(ticks)?;
                clip.frame()
            }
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
    library: Option<library::Shared>,
    library_generation: u64,
    fallback_effect: Option<Arc<Clip>>,
    effect_context: Option<tenchu_assets::audio::context::Context>,
    music_source: Option<(Arc<Clip>, bool)>,
    music_fallback: Option<Arc<Clip>>,
    music_suspended: bool,
    music_follows_video: bool,
    background_source: Option<Arc<Clip>>,
    preview_paused: bool,
    weather_active: [bool; 2],
    weather_generation: u64,
    weather_clips: [Option<Music>; 2],
    weather_override: [bool; 2],
    thunder_clips: [Option<ClipVoice>; 2],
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
            library: None,
            library_generation: 0,
            fallback_effect: None,
            effect_context: None,
            music_source: None,
            music_fallback: None,
            music_suspended: false,
            music_follows_video: false,
            background_source: None,
            preview_paused: false,
            weather_active: [false; 2],
            weather_generation: 0,
            weather_clips: [None, None],
            weather_override: [false; 2],
            thunder_clips: [None, None],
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
        if let Some(library) = &self.library {
            library::prepare_bank(library, &bank);
        }
        self.bank = Some(bank);
        self.clear_effects();
    }

    /// End optional weather loops immediately, without stopping music, previews or thunder.
    pub fn stop_ambience(&mut self) {
        self.weather_active = [false; 2];
        self.weather_clips = [None, None];
        self.weather_override = [false; 2];
        self.ambience = None;
    }

    pub fn clear_effects(&mut self) {
        self.stop_ambience();
        self.thunder_clips = [None, None];
        self.background_active = false;
        self.voices = std::array::from_fn(|_| None);
        self.preview = None;
        self.clips.clear();
        self.thunder = [None, None];
        self.soundscape = None;
    }

    pub fn tenchu2_ambience(&mut self, ambience: tenchu_assets::tenchu2::music::Ambience) {
        self.soundscape = Some(tenchu2::Soundscape::new(
            ambience,
            self.rate,
            self.library.clone(),
        ));
    }

    pub fn ambience(&mut self, ambience: Ambience) {
        if let Some(library) = &self.library {
            let generation = library.lock().unwrap().generation;
            for (i, active) in [ambience.rain > 0.0, ambience.wind > 0.0]
                .into_iter()
                .enumerate()
            {
                if active && (!self.weather_active[i] || generation != self.weather_generation) {
                    let replacement = library::generated(
                        library,
                        if i == 0 {
                            "generated:rain"
                        } else {
                            "generated:wind"
                        },
                        if i == 0 { "Rain" } else { "Wind" },
                        library::Original::Weather(i == 0),
                        !self.weather_active[i],
                    )
                    .filter(|r| !r.original);
                    self.weather_override[i] = replacement.is_some();
                    self.weather_clips[i] = replacement.and_then(|r| {
                        let mut music = Music::new(r.clip?, self.rate, true)?;
                        music.gain = r.gain;
                        Some(music)
                    });
                }
                self.weather_active[i] = active;
            }
            self.weather_generation = generation;
        }
        if ambience.rain > 0.0 || ambience.wind > 0.0 || self.ambience.is_some() {
            self.ambience
                .get_or_insert_with(|| ambience::Bed::new(self.rate))
                .set(ambience);
        }
    }

    pub fn thunder(&mut self, cue: Option<ThunderCue>) {
        if let Some(cue) = cue.filter(|c| c.strength > 0.0) {
            self.thunder_clips[1] = if cue.style == ThunderStyle::Simple {
                None
            } else {
                self.thunder_clips[0].take()
            };
            if let Some(replacement) = self
                .library
                .as_ref()
                .and_then(|library| {
                    let style = match cue.style {
                        ThunderStyle::Simple => "simple",
                        ThunderStyle::Rolling => "rolling",
                        ThunderStyle::Retro => "retro",
                        ThunderStyle::Natural => "natural",
                    };
                    library::generated(
                        library,
                        &format!("generated:thunder:{style}"),
                        &format!("Thunder ({style})"),
                        library::Original::Thunder(cue),
                        true,
                    )
                })
                .filter(|r| !r.original)
            {
                self.thunder[1] = if cue.style == ThunderStyle::Simple {
                    None
                } else {
                    self.thunder[0].take()
                };
                self.thunder[0] = None;
                self.thunder_clips[0] = replacement
                    .clip
                    .and_then(|clip| Music::new(clip, self.rate, false))
                    .map(|music| ClipVoice {
                        music,
                        gain: [
                            cue.strength * (1.0 - cue.pan.max(0.0)) * replacement.gain,
                            cue.strength * (1.0 + cue.pan.min(0.0)) * replacement.gain,
                        ],
                        during_pause: false,
                    });
                return;
            }
            self.thunder_clips[0] = None;
            self.thunder[1] = if cue.style == ThunderStyle::Simple {
                None
            } else {
                self.thunder[0].take()
            };
            self.thunder[0] = Some(thunder::Thunder::new(cue, self.rate));
        } else {
            self.thunder = [None, None];
            self.thunder_clips = [None, None];
        }
    }

    pub fn play(&mut self, id: i16, volume: u8, pan: u8) {
        self.play_note(id, volume, pan, 36);
    }

    pub fn play_from(&mut self, bank: &Arc<Bank>, id: i16, volume: u8, pan: u8) {
        self.play_imported(bank, id, volume, pan, None);
    }

    /// Imported equipment retains the campaign's custom weapon sound rules.
    pub fn play_imported(
        &mut self,
        bank: &Arc<Bank>,
        id: i16,
        volume: u8,
        pan: u8,
        campaign_sound: Option<(&Arc<Bank>, i16)>,
    ) {
        let fallback = self.fallback_effect.take();
        let context = self.effect_context.take();
        self.next_voice = (self.next_voice + 1) % self.voices.len();
        if let Some(voice) = Voice::new(bank, id, volume, pan, 36, self.rate, false) {
            self.voices[self.next_voice] = Effect::source(
                voice,
                self.rate,
                self.library.as_ref(),
                fallback,
                context,
                campaign_sound,
            );
        }
    }

    pub fn play_ui(&mut self, id: i16, volume: u8, pan: u8) {
        self.play_note_inner(id, volume, pan, 36, true);
    }

    pub fn play_note(&mut self, id: i16, volume: u8, pan: u8, note: u8) {
        self.play_note_inner(id, volume, pan, note, false);
    }

    pub fn play_at(&mut self, slot: usize, id: i16, volume: [u8; 2], note: u8) {
        let fallback = self.fallback_effect.take();
        let context = self.effect_context.take();
        if let Some(slot) = self.voices.get_mut(slot)
            && let Some(voice) = self
                .bank
                .as_ref()
                .and_then(|bank| Voice::stereo(bank, id, volume, note, self.rate))
        {
            *slot = Effect::source(
                voice,
                self.rate,
                self.library.as_ref(),
                fallback,
                context,
                None,
            );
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
        let fallback = self.fallback_effect.take();
        let context = self.effect_context.take();
        if let Some(slot) = self.voices.get_mut(slot)
            && let Some(voice) = Voice::stereo(bank, id, volume, note, self.rate)
        {
            *slot = Effect::source(
                voice,
                self.rate,
                self.library.as_ref(),
                fallback,
                context,
                None,
            );
        }
    }

    fn play_note_inner(&mut self, id: i16, volume: u8, pan: u8, note: u8, during_pause: bool) {
        let fallback = self.fallback_effect.take();
        let context = self.effect_context.take();
        self.next_voice = (self.next_voice + 1) % self.voices.len();
        if let Some(voice) = self
            .bank
            .as_ref()
            .and_then(|bank| Voice::new(bank, id, volume, pan, note, self.rate, during_pause))
        {
            self.voices[self.next_voice] = Effect::source(
                voice,
                self.rate,
                self.library.as_ref(),
                fallback,
                context,
                None,
            );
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
        self.fallback_effect = None;
        self.effect_context = None;
        let replacement = self
            .library
            .as_ref()
            .and_then(|library| library::effect_stream(library, &clip, "Recorded effect / voice"))
            .filter(|r| !r.original);
        let (clip, gain) = if let Some(replacement) = replacement {
            let Some(clip) = replacement.clip else {
                if let Some(slot) = self.voices.get_mut(slot) {
                    *slot = None;
                }
                return;
            };
            (clip, gain.map(|v| v * replacement.gain))
        } else {
            (clip, gain)
        };
        if let Some(slot) = self.voices.get_mut(slot)
            && let Some(music) = Music::new(clip, self.rate, false)
        {
            *slot = Some(Effect::Clip(ClipVoice {
                music,
                gain,
                during_pause: false,
            }));
        }
    }

    pub fn music(&mut self, clip: Option<Arc<Clip>>, repeat: bool) {
        self.music_with_fallback(clip, repeat, None);
    }

    pub fn music_with_fallback(
        &mut self,
        clip: Option<Arc<Clip>>,
        repeat: bool,
        fallback: Option<Arc<Clip>>,
    ) {
        self.music_suspended = false;
        self.music_follows_video = false;
        self.music_source = clip.clone().map(|c| (c, repeat));
        self.music_fallback = fallback.clone();
        self.music = clip.and_then(|clip| {
            let replacement = self
                .library
                .as_ref()
                .and_then(|library| library::stream(library, &clip, "Music / dialogue / movie"))
                .or_else(|| {
                    fallback.map(|clip| library::Replacement {
                        clip: Some(clip),
                        gain: 1.0,
                        original: false,
                    })
                });
            self.resolved_music(clip, repeat, replacement)
        });
    }

    fn resolved_music(
        &self,
        source: Arc<Clip>,
        repeat: bool,
        replacement: Option<library::Replacement>,
    ) -> Option<Music> {
        if let Some(r) = replacement {
            if r.original {
                return Music::new(source, self.rate, repeat);
            }
            let mut music = Music::new(
                r.clip.unwrap_or_else(|| {
                    Arc::new(Clip {
                        rate: 8000,
                        frames: vec![[0; 2]],
                    })
                }),
                self.rate,
                true,
            )?;
            if !repeat {
                music.end = Some(
                    source.frames.len() as f64 / f64::from(source.rate) * f64::from(self.rate),
                );
            }
            music.gain = r.gain;
            Some(music)
        } else {
            Music::new(source, self.rate, repeat)
        }
    }

    pub fn set_library(&mut self, library: library::Shared) {
        self.library_generation = library.lock().unwrap().generation;
        if let Some(bank) = &self.bank {
            library::prepare_bank(&library, bank);
        }
        self.library = Some(library);
    }

    /// Context applies to the next source event only, even if its voice is invalid.
    pub fn effect_context(&mut self, context: Option<tenchu_assets::audio::context::Context>) {
        self.effect_context = context;
    }

    pub fn fallback_effect(&mut self, clip: Option<Arc<Clip>>) {
        self.fallback_effect = clip;
    }

    pub fn refresh_library(&mut self) {
        let Some(library) = &self.library else {
            return;
        };
        let generation = {
            let mut library = library.lock().unwrap();
            library.preview = (self.preview.is_some(), self.preview_paused);
            library.generation
        };
        if generation == self.library_generation {
            return;
        }
        self.library_generation = generation;
        if let Some((source, repeat)) = self.music_source.clone()
            && let Some(seconds) = self.music_seconds()
        {
            let replacement =
                library::stream_inner(library, &source, "Music / dialogue / movie", false).or_else(
                    || {
                        self.music_fallback
                            .clone()
                            .map(|clip| library::Replacement {
                                clip: Some(clip),
                                gain: 1.0,
                                original: false,
                            })
                    },
                );
            self.music = self.resolved_music(source, repeat, replacement);
            self.seek_music(seconds);
        }
        self.resolve_background(false);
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

    pub fn sync_movie(&mut self, seconds: f64, playing: bool) {
        if !seconds.is_finite() || seconds < 0.0 {
            return;
        }
        self.music_follows_video = true;
        if self.music_suspended
            || self
                .music_seconds()
                .is_some_and(|s| (s - seconds).abs() > 0.08)
        {
            self.seek_music(seconds);
        }
        self.music_suspended = !playing;
    }

    pub fn background_music(&mut self, clip: Option<Arc<Clip>>) {
        if match (&self.background_source, &clip) {
            (None, None) => true,
            (Some(source), Some(clip)) => Arc::ptr_eq(source, clip),
            _ => false,
        } {
            return;
        }
        self.background_source = clip.clone();
        self.resolve_background(self.background_active);
    }

    fn resolve_background(&mut self, record: bool) {
        self.background_music = self.background_source.clone().and_then(|clip| {
            let replacement = self.library.as_ref().and_then(|library| {
                library::stream_inner(library, &clip, "Background music", record)
            });
            self.resolved_music(clip, true, replacement)
        });
        if let Some(music) = &mut self.background_music {
            music.position = self.background_seconds * f64::from(music.clip.rate);
        }
    }

    pub fn background_active(&mut self, active: bool, seconds: Option<f64>) {
        if active
            && !self.background_active
            && let (Some(library), Some(clip)) = (&self.library, &self.background_source)
        {
            library::observe_stream(library, clip, "Background music");
        }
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

    pub fn has_weather(&self) -> bool {
        self.ambience.is_some()
            || self.thunder.iter().any(Option::is_some)
            || self.thunder_clips.iter().any(Option::is_some)
    }

    pub fn has_preview(&self) -> bool {
        self.preview.is_some()
    }

    pub fn preview(&mut self, clip: Option<Arc<Clip>>) {
        self.preview_paused = false;
        self.preview = clip
            .and_then(|clip| Music::new(clip, self.rate, false))
            .map(Preview::Music);
    }

    pub fn play_clip(&mut self, clip: Arc<Clip>, volume: u8, pan: u8, preview: bool) {
        let replacement = if preview {
            None
        } else {
            self.library
                .as_ref()
                .and_then(|library| library::effect_stream(library, &clip, "Custom event audio"))
                .filter(|r| !r.original)
        };
        let (clip, gain) = if let Some(r) = replacement {
            let Some(c) = r.clip else {
                return;
            };
            (c, r.gain)
        } else {
            (clip, 1.0)
        };
        let Some(music) = Music::new(clip, self.rate, false) else {
            return;
        };
        let volume = f32::from(volume.min(127)) / 127.0 * gain;
        let pan = pan.min(127);
        let voice = ClipVoice {
            music,
            during_pause: false,
            gain: [
                volume * (f32::from(127 - pan) / 63.0).min(1.0),
                volume * (f32::from(pan) / 64.0).min(1.0),
            ],
        };
        if preview {
            self.preview_paused = false;
            self.preview = Some(Preview::Clip(voice));
        } else {
            if self.clips.len() == 16 {
                self.clips.remove(0);
            }
            self.clips.push(voice);
        }
    }

    pub fn preview_effect(&mut self, id: i16) {
        self.preview_paused = false;
        self.preview = self
            .bank
            .as_ref()
            .and_then(|bank| Voice::new(bank, id, 127, 64, 36, self.rate, true))
            .map(Preview::Effect);
    }

    pub fn preview_from(&mut self, bank: &Arc<Bank>, id: i16, volume: u8, pan: u8) {
        self.preview_paused = false;
        self.preview = Voice::new(bank, id, volume, pan, 36, self.rate, true).map(Preview::Effect);
    }

    pub fn pause_preview(&mut self, paused: bool) {
        self.preview_paused = paused;
    }

    pub fn preview_replacement(&mut self, clip: Arc<Clip>, gain: f32, music: bool) {
        if music {
            self.preview(Some(clip));
        } else {
            self.play_clip(clip, 127, 64, true);
        }
        let gain = if gain.is_finite() {
            gain.clamp(0.0, 4.0)
        } else {
            1.0
        };
        match &mut self.preview {
            Some(Preview::Music(music)) => music.gain = gain,
            Some(Preview::Clip(clip)) => clip.music.gain = gain,
            _ => (),
        }
    }

    pub fn preview_original(&mut self, original: library::Original) {
        self.preview_paused = false;
        match original {
            library::Original::Voice { bank, id, note } => {
                self.preview =
                    Voice::new(&bank, id, 127, 64, note, self.rate, true).map(Preview::Effect)
            }
            library::Original::Stream(clip) => self.preview(Some(clip)),
            library::Original::Effect(clip) => self.play_clip(clip, 127, 64, true),
            original => {
                if let Some(clip) = original.prepare_preview() {
                    self.play_clip(clip, 127, 64, true);
                }
            }
        }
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
            for slot in &mut self.thunder_clips {
                if let Some(clip) = slot {
                    if let Some(frame) = clip.frame() {
                        for (out, s) in output.iter_mut().zip(frame) {
                            *out += s;
                        }
                    } else {
                        *slot = None;
                    }
                }
            }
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
                let replacements = std::array::from_fn(|i| {
                    self.weather_override[i].then(|| {
                        self.weather_clips[i]
                            .as_mut()
                            .and_then(Music::frame)
                            .unwrap_or([0.0; 2])
                    })
                });
                for (out, sample) in output.iter_mut().zip(rain.frame_with(replacements)) {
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
        let (preview, mute_music) = if self.preview_paused {
            (None, false)
        } else {
            match &mut self.preview {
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
            }
        };
        if preview.is_none() && !self.preview_paused {
            self.preview = None;
        }
        if (!self.paused || self.music_while_paused && !self.music_follows_video)
            && !self.music_suspended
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

    /// Mix only the original 48 kHz console bank. The console streams XA
    /// separately, with no replacement clips, previews or ambient layers.
    pub fn render_bank(&mut self, output: &mut [[f32; 2]]) {
        assert_eq!(self.rate, 48_000);
        output.fill([0.0; 2]);
        if self.paused {
            return;
        }
        for slot in &mut self.voices {
            if let Some(Effect::Source(voice)) = slot
                && !voice.add_block(output, self.envelope_clock as u32)
            {
                *slot = None;
            }
        }
        self.envelope_clock = (self.envelope_clock + output.len() as u64 * 44100) % 48000;
        for frame in output {
            *frame = frame.map(|v| (v * self.effects_volume * self.volume).clamp(-1.0, 1.0));
        }
    }

    pub fn render(&mut self, output: &mut [[f32; 2]]) {
        self.refresh_library();
        for frame in output {
            *frame = self.frame();
        }
    }
}

#[cfg(test)]
mod tests;
