use super::*;
use crate::{campaign_saves, savestate};

pub(super) const TITLE: campaign_saves::Game = campaign_saves::Game::Taizen;

pub(super) fn profile(path: &Path) -> Result<Saves> {
    let saves: Saves = optional(path)?
        .map(|bytes| postcard::from_bytes(&bytes))
        .transpose()
        .map_err(|e| format!("Taizen save: {e}"))?
        .unwrap_or_default();
    saves.validate()?;
    Ok(saves)
}

#[derive(serde::Serialize, serde::Deserialize)]
struct State {
    practice: Option<u8>,
    game: tenchu_taizen::Checkpoint,
}

impl Session {
    pub(super) fn activate(&mut self, id: u64) -> Result<()> {
        self.persist()?;
        let path = self.campaigns.path(id)?;
        let mut game = boot(
            self.game.assets().clone(),
            self.settings.language,
            profile(&path)?,
            None,
            None,
            true,
        )?;
        game.set_wardrobe(self.settings.wardrobe)?;
        self.campaigns.activate(id)?;
        self.save_path = path;
        self.replace(game, None);
        Ok(())
    }

    fn state_file(&mut self, path: &Path, save: bool) -> Result<()> {
        if self.peer.is_some() || self.media.frame().is_some() || self.game.save_request().is_some()
        {
            return Err(
                "State slots are unavailable in multiplayer, movies and save dialogs.".into(),
            );
        }
        if save {
            let state = State {
                practice: self.practice_mission,
                game: self.game.checkpoint()?,
            };
            let mut payload = b"ULJS00018\x01".to_vec();
            payload = postcard::to_extend(&state, payload).map_err(|e| e.to_string())?;
            storage::atomic_write(path, &savestate::encode_payload(&payload)?)?;
        } else {
            let payload = savestate::decode_payload(&savestate::read(path)?)?;
            let state: State = savestate::deserialize_payload(
                payload
                    .strip_prefix(b"ULJS00018\x01")
                    .ok_or("Not a Taizen state")?,
            )?;
            self.persist()?;
            let saves = self.campaign_saves()?;
            let mut game = Game::restore(self.game.assets().clone(), state.game, saves)?;
            game.set_wardrobe(self.settings.wardrobe)?;
            if let Some(id) = state.practice {
                self.mission = id;
                self.character = game.player_character();
            }
            self.settings.language = game.language();
            self.replace(game, state.practice);
            self.paused = true;
        }
        Ok(())
    }

    pub(super) fn state_slot(&mut self, save: bool) {
        let slot = self.settings.slot + 1;
        let result = campaign_saves::state_directory(TITLE).and_then(|directory| {
            self.state_file(&directory.join(format!("taizen-slot-{slot}.tstate")), save)
        });
        self.controls.clear();
        match result {
            Err(e) => {
                self.page = Some(panel::Page::Saves);
                self.notice = e;
            }
            Ok(()) => {
                self.notice.clear();
                self.toast = Some((
                    Instant::now(),
                    format!("{} state {slot}", if save { "Saved" } else { "Loaded" }),
                ));
            }
        }
    }

    pub(super) fn states(&mut self, ui: &mut egui::Ui) {
        if ui.button("Manage campaigns…").clicked()
            && let Err(e) = self.campaigns.open(TITLE)
        {
            self.notice = e;
        }
        ui.label("Each campaign keeps its own profile, custom stages and state slots.");
        ui.separator();
        ui.strong("Solo mission states");
        ui.horizontal(|ui| {
            ui.label("Slot");
            for slot in 0..5 {
                if ui
                    .selectable_value(&mut self.settings.slot, slot, (slot + 1).to_string())
                    .changed()
                    && let Err(e) = self.settings_changed()
                {
                    self.notice = e;
                }
            }
        });
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.game.playing(), egui::Button::new("Save state   F11"))
                .clicked()
            {
                self.state_slot(true);
            }
            if ui.button("Load state   F12").clicked() {
                self.state_slot(false);
            }
        });
        ui.label("Loading pauses the game. Use F3 or Resume to continue.");
        if let Some((start, message)) = &self.toast
            && start.elapsed() < Duration::from_secs(3)
        {
            ui.label(message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs TENCHU_TAIZEN_DISC"]
    fn solo_state_preserves_practice_and_restores_the_next_frame() -> Result<()> {
        let disc = Destination::Taizen
            .connected()?
            .ok_or("Missing Taizen disc")?;
        let assets = Assets::open(source::open_disc(&disc)?)?;
        let mut launch = Launch::default();
        launch.mission = Some(16);
        let mut session = Application::new(assets, launch)?.session;
        let dir = std::env::temp_dir().join(format!("taizen-checkpoint-{}", std::process::id()));
        std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
        let state = dir.join("slot.tstate");
        session.save_path = dir.join("taizen.sav");
        for _ in 0..600 {
            let g = &mut session.game;
            let start = g.briefing_ready() || (g.in_scene() && g.frame().is_multiple_of(12));
            g.tick(Input {
                buttons: if start { 8 } else { 0 },
                ..Default::default()
            })?;
            g.take_movie();
            if g.playing() && !g.in_scene() {
                break;
            }
        }
        assert!(session.game.playing());
        session.state_file(&state, true)?;
        let input = Input {
            x: 219,
            y: 37,
            buttons: 0x8000,
        };
        for _ in 0..12 {
            session.game.tick(input)?;
        }
        let expected = session.game.render();
        let samples = session.game.audio().to_vec();
        let frame = session.game.frame();
        session.restart(None)?;
        assert_eq!(session.practice_mission, None);
        assert!(session.game.at_title());
        session.state_file(&state, false)?;
        assert!(session.paused);
        assert_eq!(session.practice_mission, Some(16));
        for _ in 0..12 {
            session.game.tick(input)?;
        }
        assert_eq!(session.game.frame(), frame);
        assert!(session.game.render() == expected);
        assert!(session.game.audio() == samples);
        assert!(!session.save_path.exists());
        session
            .campaigns
            .open_at(TITLE, session.save_path.clone())?;
        let id = session
            .campaigns
            .catalog()?
            .create("Separate profile", None)?;
        let alternate = session.campaigns.path(id)?;
        session.activate(id)?;
        assert!(session.game.at_title());
        assert_eq!(session.save_path, alternate);
        assert!(session.practice_mission.is_none());
        std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
    }
}
