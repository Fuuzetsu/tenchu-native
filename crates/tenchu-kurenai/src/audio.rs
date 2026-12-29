//! Portable sound tasks for the Japanese release. Advance with the logic
//! clock, even if there is no audio device. Pitch variation uses game RNG.
mod ambient;
mod checkpoint;
mod custom;
mod effects;
pub use checkpoint::AudioSnapshot;
pub use custom::CustomAudio;
mod events;
mod spatial;
mod stream;

use crate::{Assets, game::Request, random::Random};
use tenchu_assets::{ReadAt, Result, kurenai::audio::Bank};

pub use events::BankRead;
pub(crate) use events::SoundTasks;
pub use spatial::ItemEmitter;
pub use stream::Status;

pub const SAMPLE_RATE: u32 = 48_000;
pub const FRAMES: usize = SAMPLE_RATE as usize / 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Music {
    Loop(u8),
    Once(u8),
    Stop,
    Fade,
    Resume,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Event {
    Player(u8),
    Stage {
        episode: u8,
        offset: u8,
    },
    Cutscene {
        block: u8,
        number: u8,
    },
    Music(Music),
    Ambient(bool),
    BeginScene,
    SceneVoice(u16, u8),
    StopSceneVoices,
    /// K2SE_On_Vol uses an automatically allocated voice.
    Sound(u16),
    /// K2SE_VoiceOn_Vol takes an explicit voice number, including zero.
    Voice(u16, u8),
    Off(u16),
    StopVoice(u8),
    Reserve(u8),
    Release(u8),
    VoiceGain(u8, [u16; 2]),
    EffectsGain([u16; 2]),
    MusicGain([u16; 2]),
    None,
}

impl From<Request> for Event {
    fn from(request: Request) -> Self {
        match request {
            Request::Audio(event) => event,
            Request::LoopMusic(id) => Self::Music(Music::Loop(id)),
            Request::StopMusic => Self::Music(Music::Stop),
            Request::FadeMusic => Self::Music(Music::Fade),
            Request::GameOverMusic => Self::Music(Music::Once(6)),
            Request::ResumeMusic => Self::Music(Music::Resume),
            Request::Confirm => Self::Voice(22, 2),
            _ => Self::None,
        }
    }
}

impl From<Music> for Event {
    fn from(music: Music) -> Self {
        Self::Music(music)
    }
}

pub fn config_volume(setting: u8) -> u16 {
    (setting as i8 as u16).wrapping_mul(164).min(0x3fff)
}

/// main2 samples the pause switch before TaskSysMain. A stage request
/// can change SYS_PAUSED later in the same field, before GameBGMCtrl.
#[derive(Clone, Copy, Default)]
pub struct PauseState {
    paused: bool,
    loading: bool,
    flags: u32,
}

impl PauseState {
    pub fn sample(world: &crate::world::World) -> Self {
        Self {
            paused: world.mission.game.paused,
            loading: world.streaming.load_pause,
            flags: world.mission.game.flags,
        }
    }
}

pub struct Audio {
    effects: effects::Effects,
    ambient: ambient::Ambient,
    spatial: spatial::Spatial,
    scene_voices: u32,
    music: stream::Controller,
    effects_max: u16,
    music_max: u16,
    paused: bool,
    pending_cue: Option<u16>,
    pub surround: bool,
}

impl Audio {
    pub fn load(assets: &Assets<impl ReadAt>) -> Result<Self> {
        Ok(Self {
            effects: effects::Effects::load(assets)?,
            ambient: ambient::Ambient::default(),
            spatial: spatial::Spatial::default(),
            scene_voices: 0,
            music: stream::Controller::default(),
            effects_max: 0x3fff,
            music_max: 0x3fff,
            paused: false,
            pending_cue: None,
            surround: false,
        })
    }

    pub fn configure(&mut self, effects_volume: u8, music_volume: u8, surround: bool) {
        self.surround = surround;
        self.effects_max = config_volume(effects_volume);
        self.music_max = config_volume(music_volume);
        self.effects.master([self.effects_max; 2]);
        self.music.volume([self.music_max; 2]);
    }

    pub fn set_stereo(&mut self, enabled: bool) {
        self.effects.stereo = enabled;
    }

    pub fn track(&self) -> Option<u8> {
        self.music.track
    }

    /// GameBGMCtrl can be idle during playback. Its work ends once the
    /// stream accepts the command, independently of the output device.
    pub fn music_busy(&self) -> bool {
        self.music.busy()
    }

    pub fn music_status(&self) -> Status {
        self.music.status
    }

    pub fn has_mission_music(&self) -> bool {
        !self.paused && self.music.mission_loop()
    }

    /// One field for the optional host pause. The presentation playhead
    /// survives resume, while game DMA, commands and effects stay frozen.
    pub fn advance_paused_music(
        &mut self,
        assets: &Assets<impl ReadAt>,
    ) -> Result<[[i16; 2]; FRAMES]> {
        let mut out = [[0; 2]; FRAMES];
        if self.has_mission_music() {
            self.refresh_library();
            for frame in &mut out {
                *frame = self.music.frame(assets, true)?.map(|s| s as i16);
            }
        }
        Ok(out)
    }

    pub fn voice_in_use(&self, voice: u8) -> bool {
        self.effects.in_use(voice)
    }

    pub fn music(&mut self, request: Music) {
        self.music.request(request);
    }

    pub fn events<T: Into<Event>>(
        &mut self,
        assets: &Assets<impl ReadAt>,
        events: impl IntoIterator<Item = T>,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) -> Result<()> {
        for event in events {
            self.event(assets, event, random, timer)?;
        }
        Ok(())
    }

    pub fn event(
        &mut self,
        assets: &Assets<impl ReadAt>,
        event: impl Into<Event>,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) -> Result<()> {
        match event.into() {
            Event::Player(hero) => self.effects.install(assets, Bank::Player(hero))?,
            Event::Stage { episode, offset } => self
                .effects
                .install(assets, Bank::Stage { episode, offset })?,
            Event::Cutscene { block, number } => self
                .effects
                .install(assets, Bank::Cutscene { block, number })?,
            Event::Music(request) => self.music(request),
            Event::Ambient(enabled) => {
                self.ambient.paused = !enabled;
                self.ambient.reset |= enabled;
            }
            Event::BeginScene => self.scene_voices = 0,
            Event::SceneVoice(id, voice) => {
                self.effects.play(id, voice, [0x3fff; 2], random, timer);
                if voice < 24 {
                    self.scene_voices |= 1 << voice;
                }
            }
            Event::StopSceneVoices => {
                for voice in 0..24 {
                    if self.scene_voices & (1 << voice) != 0 {
                        self.effects.stop(voice);
                    }
                }
            }
            Event::Sound(id) => {
                if let Some(voice) = self.effects.allocate() {
                    self.effects.play(id, voice, [0x3fff; 2], random, timer);
                }
            }
            Event::Voice(id, voice) => self.effects.play(id, voice, [0x3fff; 2], random, timer),
            Event::Off(id) => self.effects.off(id),
            Event::StopVoice(voice) => self.effects.stop(voice),
            Event::Reserve(voice) => self.effects.reserve(voice, true),
            Event::Release(voice) => self.effects.reserve(voice, false),
            Event::VoiceGain(voice, gain) => self.effects.gain(voice, gain),
            Event::EffectsGain(gain) => self.effects.master(gain.map(|v| v.min(self.effects_max))),
            Event::MusicGain(gain) => self.music.volume(gain.map(|v| v.min(self.music_max))),
            Event::None => {}
        }
        Ok(())
    }

    /// Run one game frame of requests followed by 1/60 s of IOP time.
    pub fn tick(
        &mut self,
        assets: &Assets<impl ReadAt>,
        paused: bool,
    ) -> Result<[[i16; 2]; FRAMES]> {
        self.tick_with_flags(assets, paused, 0)
    }

    /// SCP_PauseIn uses the same dedicated voice for cursor and confirmation.
    pub fn pause_sound(&mut self, id: u16) {
        self.pending_cue = Some(id);
    }

    pub fn tick_with_flags(
        &mut self,
        assets: &Assets<impl ReadAt>,
        paused: bool,
        game_flags: u32,
    ) -> Result<[[i16; 2]; FRAMES]> {
        self.tick_after_tasks(
            assets,
            PauseState {
                paused,
                loading: false,
                flags: game_flags,
            },
            paused,
        )
    }

    pub fn tick_after_tasks(
        &mut self,
        assets: &Assets<impl ReadAt>,
        before: PauseState,
        paused: bool,
    ) -> Result<[[i16; 2]; FRAMES]> {
        self.refresh_library();
        // Dynamic room loads directly toggle the task flag and never send
        // SCP_PauseIn, SCP_PauseOut or the BGM pause and restart commands.
        if !before.loading && before.paused != self.paused {
            if before.flags & 0x10 == 0 {
                self.music.pause(before.paused);
            }
            self.effects
                .pause(if before.paused { 25 } else { 26 }, self.effects_max);
            self.paused = before.paused;
        }
        if let Some(id) = self.pending_cue.take() {
            self.effects.pause(id, self.effects_max);
        }
        self.effects.transfer();
        self.music
            .tick(assets, paused, self.effects.library.as_ref())?;
        let mut out = [[0; 2]; FRAMES];
        self.mix(assets, &mut out)?;
        self.effects.poll();
        Ok(out)
    }

    /// MPEG owns PCM output and suspends the EE task loop, including
    /// K2SE_CommandTrans and the voice status poll. Existing SPU2 voices
    /// continue aging, so old menu sounds cannot resume after the movie.
    pub(crate) fn movie_field(&mut self) {
        for _ in 0..FRAMES {
            self.effects.frame(self.paused);
        }
    }

    pub(crate) fn restore_music_volume(&mut self) {
        self.music.volume([self.music_max; 2]);
    }

    /// Advance only the audio timers. The normal game loop uses tick.
    pub fn mix(&mut self, assets: &Assets<impl ReadAt>, output: &mut [[i16; 2]]) -> Result<()> {
        for frame in output {
            let music = self.music.frame(assets, false)?;
            let sounds = self.effects.frame(self.paused);
            *frame = std::array::from_fn(|c| (sounds[c] + music[c]).clamp(-32768, 32767) as i16);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_uses_a_signed_setting_then_unsigned_saturation() {
        assert_eq!(config_volume(0), 0);
        assert_eq!(config_volume(50), 8200);
        assert_eq!(config_volume(100), 0x3fff);
        assert_eq!(config_volume(255), 0x3fff);
    }
}
