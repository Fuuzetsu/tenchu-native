use cpal::{
    FromSample, SampleFormat, SizedSample, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::sync::{
    Arc,
    mpsc::{self, Receiver, Sender},
};
use tenchu_assets::{
    Result,
    audio::{bank::Bank, stream::Clip},
};
use tenchu_audio::Mixer;
use tenchu_core::audio::Sound;

#[cfg(target_os = "linux")]
mod pulse;

#[cfg(test)]
mod tests;

#[cfg(not(target_arch = "wasm32"))]
mod pcm;
#[cfg(not(target_arch = "wasm32"))]
pub use pcm::{Mode as PcmMode, Pcm};

pub enum Command {
    #[cfg(not(target_arch = "wasm32"))]
    Stream(Receiver<Box<[[f32; 2]]>>),
    Library(tenchu_audio::library::Shared),
    OriginalPreview(tenchu_audio::library::Original),
    ReplacementPreview(Arc<Clip>, f32, bool),
    PausePreview(bool),
    #[cfg(target_arch = "wasm32")]
    MovieSync(f64, bool),
    Bank(Arc<Bank>),
    Effect(tenchu_assets::audio::voice::Sourced<Sound>),
    EffectClip(Sound, Arc<Clip>),
    Tenchu2Effect(tenchu_assets::audio::voice::Sourced<tenchu_core::tenchu2::audio::Sound>),
    UiEffect(i16),
    Music(Option<Arc<Clip>>, bool),
    #[cfg(not(target_arch = "wasm32"))]
    NativeMusic(u16, Arc<Clip>),
    Clip(Arc<Clip>, u8, u8, bool),
    CombatSounds([Option<Arc<Clip>>; 2]),
    BackgroundTrack(Option<Arc<Clip>>),
    BattleTracks([Option<Arc<Clip>>; 2]),
    #[cfg(not(target_arch = "wasm32"))]
    BackgroundMusic(bool, Option<f64>),
    Preview(Option<Arc<Clip>>),
    PreviewEffect(i16),
    PreviewFrom(tenchu_assets::audio::voice::Sourced<Sound>),
    SeekMusic(f64),
    Clear,
    Pause {
        paused: bool,
        music_while_paused: bool,
    },
    Volume(u16),
    Balance(u8, u8, bool),
    Voice(i16),
    Thunder(Option<tenchu_audio::ThunderCue>),
    Ambience(tenchu_audio::Ambience),
    #[cfg(not(target_arch = "wasm32"))]
    StopAmbience,
    Tenchu2Ambience(tenchu_assets::tenchu2::music::Ambience),
}

pub struct Output {
    _stream: Stream,
    commands: Sender<Command>,
    library: Option<tenchu_audio::library::Shared>,
}

enum Stream {
    #[cfg(test)]
    Recorded,
    Device {
        _stream: cpal::Stream,
    },
    #[cfg(target_os = "linux")]
    Pulse {
        _stream: pulseaudio::PlaybackStream,
    },
}

impl Output {
    #[cfg(test)]
    pub(crate) fn recording() -> (Self, Receiver<Command>) {
        let (commands, receiver) = mpsc::channel();
        (
            Self {
                _stream: Stream::Recorded,
                commands,
                library: None,
            },
            receiver,
        )
    }

    pub fn new() -> Result<Self> {
        let mut output = Self::open()?;
        let library = super::library::runtime();
        output.library = Some(library.clone());
        output.send(Command::Library(library));
        let (sounds, notice) = super::replacements::load();
        if let Some(notice) = notice {
            eprintln!("{notice}");
        }
        output.send(Command::CombatSounds(sounds.clips()));
        output.send(Command::BackgroundTrack(sounds.native_music()));
        output.send(Command::BattleTracks(sounds.battle_music()));
        Ok(output)
    }

    fn open() -> Result<Self> {
        #[cfg(target_os = "linux")]
        if pulseaudio::socket_path_from_env().is_some() {
            match pulse::open() {
                Ok(output) => return Ok(output),
                Err(error) => eprintln!("Named PulseAudio output: {error}; trying CPAL"),
            }
        }
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("No audio output device")?;
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        let mut stream_config = config.config();
        if let cpal::SupportedBufferSize::Range { min, max } = *config.buffer_size() {
            stream_config.buffer_size = cpal::BufferSize::Fixed(512u32.clamp(min, max));
        }
        let (commands, receiver) = mpsc::channel();
        let stream = match config.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, stream_config, receiver),
            SampleFormat::F64 => build::<f64>(&device, stream_config, receiver),
            SampleFormat::I16 => build::<i16>(&device, stream_config, receiver),
            SampleFormat::I24 => build::<cpal::I24>(&device, stream_config, receiver),
            SampleFormat::I32 => build::<i32>(&device, stream_config, receiver),
            SampleFormat::U16 => build::<u16>(&device, stream_config, receiver),
            SampleFormat::U32 => build::<u32>(&device, stream_config, receiver),
            format => return Err(format!("Unsupported output sample format {format}")),
        }?;
        #[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
        {
            let cpal::platform::StreamInner::WebAudio(output) = stream.as_inner();
            crate::web::configure_game_audio(output.audio_context());
        }
        stream.play().map_err(|e| e.to_string())?;
        println!("Audio output: {}", device.id().map_err(|e| e.to_string())?);
        Ok(Self {
            _stream: Stream::Device { _stream: stream },
            commands,
            library: None,
        })
    }

    pub fn send(&self, command: Command) {
        let command = if let Command::OriginalPreview(original) = command {
            match original.prepare_preview() {
                Some(clip) => Command::Clip(clip, 127, 64, true),
                None => Command::OriginalPreview(original),
            }
        } else {
            command
        };
        if let Some(library) = &self.library {
            use tenchu_audio::library::{prepare_bank, prepare_stream};
            match &command {
                Command::Bank(bank) => prepare_bank(library, bank),
                Command::Effect(e) => {
                    if let Some(bank) = &e.bank {
                        prepare_bank(library, bank);
                    }
                    if let Some((bank, _)) = &e.campaign_sound {
                        prepare_bank(library, bank);
                    }
                }
                Command::Tenchu2Effect(e) => {
                    if let Some(bank) = &e.bank {
                        prepare_bank(library, bank);
                    }
                }
                Command::Music(Some(clip), _)
                | Command::Clip(clip, ..)
                | Command::EffectClip(_, clip)
                | Command::BackgroundTrack(Some(clip)) => prepare_stream(library, clip),
                #[cfg(not(target_arch = "wasm32"))]
                Command::NativeMusic(_, clip) => prepare_stream(library, clip),
                Command::Tenchu2Ambience(a) => prepare_bank(library, &a.bank),
                _ => (),
            }
        }
        let _ = self.commands.send(command);
    }
}

struct Playback {
    #[cfg(not(target_arch = "wasm32"))]
    pcm: pcm::Buffer,
    mixer: Mixer,
    commands: Receiver<Command>,
    volume: f32,
    combat_sounds: [Option<Arc<Clip>>; 2],
    battle_tracks: [Option<Arc<Clip>>; 2],
    native_music: Option<(u16, Arc<Clip>)>,
}

impl Playback {
    fn new(rate: u32, commands: Receiver<Command>) -> Self {
        Self {
            mixer: Mixer::new(rate),
            #[cfg(not(target_arch = "wasm32"))]
            pcm: pcm::Buffer::new(rate),
            commands,
            volume: 1.0,
            combat_sounds: [None, None],
            battle_tracks: [None, None],
            native_music: None,
        }
    }

    fn frame(&mut self) -> [f32; 2] {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(frame) = self.pcm.frame() {
            if !self.mixer.has_preview() && !self.mixer.has_weather() {
                return frame;
            }
            let cue = self.mixer.frame();
            return std::array::from_fn(|i| (frame[i] + cue[i]).clamp(-1., 1.));
        }
        self.mixer.frame()
    }

    fn update(&mut self) {
        while let Ok(command) = self.commands.try_recv() {
            match command {
                #[cfg(not(target_arch = "wasm32"))]
                Command::Stream(receiver) => self.pcm.connect(receiver),
                Command::Library(library) => self.mixer.set_library(library),
                Command::OriginalPreview(original) => self.mixer.preview_original(original),
                Command::ReplacementPreview(clip, gain, music) => {
                    self.mixer.preview_replacement(clip, gain, music)
                }
                Command::PausePreview(paused) => self.mixer.pause_preview(paused),
                #[cfg(target_arch = "wasm32")]
                Command::MovieSync(seconds, playing) => self.mixer.sync_movie(seconds, playing),
                Command::Bank(bank) => self.mixer.set_bank(bank),
                Command::EffectClip(sound, clip) => {
                    self.mixer.replace_effect(clip, sound.volume, sound.pan);
                }
                Command::Effect(event) => {
                    let sound = event.sound;
                    self.mixer.effect_context(event.context);
                    self.mixer.fallback_effect(self.replacement(event.combat));
                    if let Some(bank) = event.bank {
                        self.mixer.play_imported(
                            &bank,
                            sound.id,
                            sound.volume,
                            sound.pan,
                            event.campaign_sound.as_ref().map(|(bank, id)| (bank, *id)),
                        );
                    } else {
                        self.mixer.play(sound.id, sound.volume, sound.pan);
                    }
                }
                Command::Tenchu2Effect(event) => {
                    let sound = event.sound;
                    self.mixer.effect_context(event.context);
                    self.mixer.fallback_effect(self.replacement(event.combat));
                    if let Some(bank) = event.bank {
                        self.mixer.play_at_from(
                            &bank,
                            usize::from(sound.slot),
                            i16::from(sound.id),
                            sound.volume,
                            sound.note,
                        );
                    } else {
                        self.mixer.play_at(
                            usize::from(sound.slot),
                            i16::from(sound.id),
                            sound.volume,
                            sound.note,
                        );
                    }
                }
                Command::UiEffect(id) => self.mixer.play_ui(id, 127, 64),
                Command::Music(clip, repeat) => {
                    self.native_music = None;
                    self.mixer.music(clip, repeat);
                }
                #[cfg(not(target_arch = "wasm32"))]
                Command::NativeMusic(cue, clip) => {
                    self.native_music = Some((cue, clip));
                    self.play_native_music();
                }
                Command::Clip(clip, volume, pan, preview) => {
                    self.mixer.play_clip(clip, volume, pan, preview)
                }
                Command::CombatSounds(sounds) => self.combat_sounds = sounds,
                Command::BackgroundTrack(clip) => self.mixer.background_music(clip),
                Command::BattleTracks(tracks) => {
                    let changed = match &self.native_music {
                        Some((cue, _)) if (9..=10).contains(cue) => {
                            let index = usize::from(*cue - 9);
                            match (&self.battle_tracks[index], &tracks[index]) {
                                (None, None) => false,
                                (Some(old), Some(new)) => !Arc::ptr_eq(old, new),
                                _ => true,
                            }
                        }
                        _ => false,
                    };
                    self.battle_tracks = tracks;
                    if changed && let Some(seconds) = self.mixer.music_seconds() {
                        self.play_native_music();
                        self.mixer.seek_music(seconds);
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                Command::BackgroundMusic(active, seconds) => {
                    self.mixer.background_active(active, seconds);
                }
                Command::Preview(clip) => self.mixer.preview(clip),
                Command::PreviewEffect(id) => self.mixer.preview_effect(id),
                Command::PreviewFrom(event) => {
                    if let Some(bank) = event.bank {
                        self.mixer.preview_from(
                            &bank,
                            event.sound.id,
                            event.sound.volume,
                            event.sound.pan,
                        );
                    }
                }
                Command::SeekMusic(seconds) => self.mixer.seek_music(seconds),
                Command::Clear => self.mixer.clear_effects(),
                Command::Pause {
                    paused,
                    music_while_paused,
                } => {
                    self.mixer.paused = paused;
                    self.mixer.music_while_paused = music_while_paused;
                }
                Command::Volume(percent) => self.volume = f32::from(percent.min(100)) / 100.0,
                Command::Balance(music, effects, stereo) => {
                    self.mixer.music_volume = f32::from(music) / 96.0;
                    self.mixer.effects_volume = f32::from(effects) / 96.0;
                    self.mixer.stereo = stereo;
                }
                Command::Voice(id) => self.mixer.play_note(id, 127, 64, 48),
                Command::Thunder(cue) => self.mixer.thunder(cue),
                Command::Ambience(ambience) => self.mixer.ambience(ambience),
                #[cfg(not(target_arch = "wasm32"))]
                Command::StopAmbience => self.mixer.stop_ambience(),
                Command::Tenchu2Ambience(ambience) => self.mixer.tenchu2_ambience(ambience),
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.pcm
            .update(self.mixer.paused && !self.mixer.music_while_paused);
        self.mixer.refresh_library();
    }

    fn replacement(
        &self,
        sound: Option<tenchu_assets::audio::voice::CombatSound>,
    ) -> Option<Arc<Clip>> {
        use tenchu_assets::audio::voice::CombatSound;
        sound.and_then(|sound| {
            self.combat_sounds[match sound {
                CombatSound::Block => 0,
                CombatSound::Clash => 1,
            }]
            .clone()
        })
    }

    fn play_native_music(&mut self) {
        let Some((cue, source)) = &self.native_music else {
            return;
        };
        let replacement = cue
            .checked_sub(9)
            .and_then(|index| self.battle_tracks.get(usize::from(index)))
            .and_then(Option::as_ref);
        self.mixer
            .music_with_fallback(Some(source.clone()), false, replacement.cloned());
    }
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    commands: Receiver<Command>,
) -> Result<cpal::Stream> {
    let mut playback = Playback::new(config.sample_rate, commands);
    let channels = usize::from(config.channels);
    let mut reported = false;
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                playback.update();
                for frame in data.chunks_exact_mut(channels) {
                    let [left, right] = playback.frame();
                    for (channel, out) in frame.iter_mut().enumerate() {
                        let value = if channels == 1 {
                            (left + right) * 0.5
                        } else {
                            match channel {
                                0 => left,
                                1 => right,
                                _ => 0.0,
                            }
                        };
                        *out = T::from_sample(value * playback.volume);
                    }
                }
            },
            move |error| {
                if !reported {
                    eprintln!("Audio device: {error}");
                    reported = true;
                }
            },
            None,
        )
        .map_err(|e| e.to_string())
}
