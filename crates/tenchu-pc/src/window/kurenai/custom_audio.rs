//! The shared F1 editor owns the local files and preview output. Campaigns
//! and network rooms only receive decoded, optional playback shortcuts.
use super::{Pcm, Session};
use crate::{
    audio::replacements::{Event, mission::Music},
    startup::Destination,
    storage::UserFile,
};
use std::path::Path;
use tenchu_assets::Result;

impl Session {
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
        self.refresh_audio();
        Ok(())
    }

    pub(super) fn refresh_audio(&mut self) {
        let editor = &mut self.panel.combat_sounds;
        let episode = self.campaign.world().map(|world| world.stage.episode);
        let (clips, fallback) = editor.kurenai_clips(episode);
        self.campaign
            .set_custom_audio(clips, fallback, editor.library.kurenai_runtime());
    }

    pub(super) fn audio_action(&mut self, event: Event) {
        self.panel
            .combat_sounds
            .apply(event, self.audio.as_ref().map(Pcm::output));
        self.refresh_audio();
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
    use std::{fs, time::Duration};
    use tenchu_kurenai::world::Phase;
    use winit::keyboard::KeyCode;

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
