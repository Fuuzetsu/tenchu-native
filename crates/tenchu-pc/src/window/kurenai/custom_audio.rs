//! The shared F1 editor owns the local files and preview output. Campaigns
//! and network rooms only receive decoded, optional playback shortcuts.
use super::{Duration, Pcm, Session};
use crate::{
    audio::replacements::{Event, mission::Music},
    startup::Destination,
    storage::UserFile,
};
use std::path::Path;
use tenchu_assets::Result;

impl Session {
    pub(super) fn allow_paused_music(&self) -> bool {
        self.settings.music_while_paused
            && !self.multiplayer.active()
            && !self.debug.photo_mode
            && !self.rewind.preview
            && !self.dialog.active()
            && !self.panel.combat_sounds.open
            && !self.randomizer.open()
            && self.launcher.is_none()
            && self.campaign.has_mission_music()
    }

    pub(super) fn advance_paused_music(&mut self, elapsed: Duration) -> Result<()> {
        self.music_clock
            .elapse(elapsed.min(Duration::from_millis(250)));
        while self.music_clock.step_at_rate(60).is_some() {
            let samples = self.campaign.advance_paused_music()?;
            self.write_samples(samples);
        }
        Ok(())
    }

    pub(super) fn write_samples(&self, samples: [[i16; 2]; tenchu_kurenai::audio::FRAMES]) {
        if let Some(pcm) = &self.audio {
            pcm.write(&samples.map(|frame| frame.map(|s| f32::from(s) / 32768.)));
        }
    }

    pub(super) fn connect_audio(&mut self, path: &Path) -> Result<()> {
        let music = Music::for_kurenai(
            UserFile::KurenaiMusic.path()?,
            path.to_owned(),
            Destination::Darkness.connected().ok().flatten(),
            Destination::Gaisen.connected().ok().flatten(),
            Destination::Tenchu2.connected().ok().flatten().or_else(|| {
                crate::tenchu2::discs::known_discs()
                    .into_iter()
                    .find_map(|(_, path)| path.exists().then_some(path))
            }),
        );
        let editor = &mut self.panel.combat_sounds;
        editor.library.set_kurenai(path.to_owned());
        editor.connect_kurenai(UserFile::KurenaiSounds.path()?, music);
        if let Some(pcm) = &self.audio {
            pcm.output().send(crate::audio::output::Command::Library(
                crate::audio::library::runtime(),
            ));
        }
        self.refresh_audio()
    }

    pub(super) fn refresh_audio(&mut self) -> Result<()> {
        let editor = &mut self.panel.combat_sounds;
        let episode = self.campaign.world().map(|world| world.stage.episode);
        let (clips, fallback) = editor.kurenai_clips(episode);
        self.campaign.set_custom_audio(
            clips,
            fallback,
            editor.library.kurenai_runtime(),
            self.settings.kurenai_voices,
        )
    }

    pub(super) fn audio_action(&mut self, event: Event) {
        self.panel
            .combat_sounds
            .apply(event, self.audio.as_ref().map(Pcm::output));
        if let Err(error) = self.refresh_audio() {
            self.panel.notice = error;
        }
        self.reset_input();
    }

    pub(super) fn close_audio(&mut self) {
        if self.panel.combat_sounds.open {
            self.panel.combat_sounds.open = false;
            self.audio_action(Event::Stop);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        audio::{
            output::{Command, Output},
            replacements::Slot,
        },
        kurenai::save::Storage,
        level_editor::custom::tests::wav,
        settings::{self, Store, overlay::Edit},
        window::kurenai::{
            Players,
            campaign::{Campaign, Disc},
        },
    };
    use std::fs;
    use tenchu_kurenai::world::Phase;
    use winit::keyboard::KeyCode;

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_paused_music_uses_a_separate_offline_clock() -> Result<()> {
        let root =
            std::env::temp_dir().join(format!("tenchu-krn-pause-music-{}", std::process::id()));
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let menu = Campaign::open(disc, Storage::volatile(), None, false)?;
        assert!(!menu.has_mission_music());
        let mut campaign = menu.benchmark(0, 0)?;
        for _ in 0..120 {
            campaign.tick(&mut Default::default(), &mut || 7)?;
        }
        assert!(campaign.has_mission_music());
        let (output, commands) = Output::recording();
        let mut s = Session::with_campaign(
            campaign,
            settings::Settings::default(),
            Store {
                path: root.join("settings.json"),
            },
            Players::Solo,
            Some(Pcm::connect(output)),
            settings::library::Manager::new(root.join("presets.json")),
        );
        s.settings.music_while_paused = false;
        s.settings.pause_in_menu = true;
        s.settings.pause_on_defocus = true;
        s.sync_practice(false);
        s.refresh_audio()?;
        let state = |s: &Session| {
            s.campaign
                .checkpoint(
                    &s.pads,
                    &s.settings,
                    &mut crate::rewind::Recorder::default(),
                )?
                .bytes()
        };
        let advance = |s: &mut Session| {
            s.last -= Duration::from_secs(1);
            s.advance()
        };
        let start = state(&s)?;
        s.key(KeyCode::F3, true);
        advance(&mut s)?;
        assert_eq!(s.music_clock.ticks(), 0);
        assert!(matches!(commands.try_recv(), Ok(Command::Stream(_))));
        s.settings.music_while_paused = true;
        advance(&mut s)?;
        assert_eq!(s.music_clock.ticks(), 15);
        assert!(state(&s)? == start);
        let stream = commands
            .try_iter()
            .find_map(|c| match c {
                Command::Stream(s) => Some(s),
                _ => None,
            })
            .unwrap();
        assert!(
            stream
                .try_iter()
                .any(|chunk| chunk.len() == tenchu_kurenai::audio::FRAMES
                    && chunk.iter().any(|s| *s != [0., 0.]))
        );
        // F4 consumes exactly one gameplay field, then returns to a host pause.
        s.key(KeyCode::F4, true);
        advance(&mut s)?;
        assert_eq!((s.clock.ticks(), s.music_clock.ticks()), (1, 15));
        let stepped = state(&s)?;
        assert!(stepped != start);
        advance(&mut s)?;
        s.key(KeyCode::F3, true);
        s.key(KeyCode::F1, true);
        advance(&mut s)?;
        assert_eq!(s.music_clock.ticks(), 45);
        s.key(KeyCode::F1, true);
        s.focused = false;
        advance(&mut s)?;
        assert_eq!(s.music_clock.ticks(), 60);
        assert!(state(&s)? == stepped);
        // The game's pause and cutscene states always take precedence.
        s.campaign.world_mut().unwrap().mission.game.paused = true;
        advance(&mut s)?;
        s.campaign.world_mut().unwrap().mission.game.paused = false;
        s.campaign.world_mut().unwrap().mission.in_cutscene = true;
        advance(&mut s)?;
        assert_eq!(s.music_clock.ticks(), 60);
        assert!(commands.try_iter().any(|c| matches!(
            c,
            Command::Pause {
                paused: true,
                music_while_paused: false
            }
        )));
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_audio_modal_previews_and_closes_without_advancing() -> Result<()> {
        let root =
            std::env::temp_dir().join(format!("tenchu-krn-audio-modal-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_KURENAI_DISC").unwrap());
        let disc = Disc::open(crate::source::open_disc(&path)?)?;
        let campaign = Campaign::open(disc, Storage::volatile(), Some((3, 0)), false)?;
        let (output, receiver) = Output::recording();
        let mut game = Session::with_campaign(
            campaign,
            settings::Settings::default(),
            Store {
                path: root.join("settings.json"),
            },
            Players::Solo,
            Some(Pcm::connect(output)),
            settings::library::Manager::new(root.join("presets.json")),
        );
        assert!(matches!(receiver.try_recv().unwrap(), Command::Stream(_)));
        game.panel.combat_sounds.connect_kurenai(
            root.join("audio.json"),
            Music::for_kurenai(root.join("music.json"), path, None, None, None),
        );
        game.settings.pause_in_menu = false;
        game.key(KeyCode::F1, true);
        game.panel.combat_sounds.open(false);
        game.panel
            .combat_sounds
            .import_bytes(Slot::Clash, "Test.wav".into(), wav(), None)?;
        game.edit(Edit::CombatSound(Event::Preview(Slot::Clash)));
        assert!(matches!(
            receiver.try_recv().unwrap(),
            Command::Clip(_, 127, 64, true)
        ));
        game.key(KeyCode::Escape, true);
        assert!(matches!(
            receiver.try_recv().unwrap(),
            Command::Preview(None)
        ));
        assert!(game.panel.open && !game.panel.combat_sounds.open);
        game.panel.combat_sounds.open(false);
        game.last -= Duration::from_millis(100);
        game.advance()?;
        assert_eq!(game.campaign.world().unwrap().phase(), Phase::Player);
        game.key(KeyCode::F1, true);
        assert!(!game.menu_active() && !game.panel.combat_sounds.open);
        fs::remove_dir_all(root).unwrap();
        Ok(())
    }
}
