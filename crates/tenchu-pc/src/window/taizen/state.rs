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
        let path = self.panel.campaigns.path(id)?;
        let mut game = boot(
            self.game.assets().clone(),
            self.settings.taizen.language,
            profile(&path)?,
            None,
            None,
            true,
        )?;
        game.set_wardrobe(self.settings.taizen.wardrobe)?;
        self.panel.campaigns.activate(id)?;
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
            let mut payload = b"ULJS00018\x02".to_vec();
            payload = postcard::to_extend(
                &(state, self.game.tags(), &self.world, self.rules()),
                payload,
            )
            .map_err(|e| e.to_string())?;
            storage::atomic_write(path, &savestate::encode_payload(&payload)?)?;
        } else {
            let payload = savestate::decode_payload(&savestate::read(path)?)?;
            let (state, tags, world, rules): (
                State,
                tenchu_taizen::render::Tags,
                effects::World,
                tenchu_taizen::practice::Practice,
            ) = if let Some(data) = payload.strip_prefix(b"ULJS00018\x02") {
                savestate::deserialize_payload(data)?
            } else {
                let data = payload
                    .strip_prefix(b"ULJS00018\x01")
                    .ok_or("Not a Taizen state")?;
                (
                    savestate::deserialize_payload(data)?,
                    Default::default(),
                    Default::default(),
                    self.rules(),
                )
            };
            self.persist()?;
            let saves = self.campaign_saves()?;
            let mut game = Game::restore(self.game.assets().clone(), state.game, saves)?;
            game.set_wardrobe(self.settings.taizen.wardrobe)?;
            if let Some(id) = state.practice {
                self.mission = id;
                self.character = game.player_character();
            }
            self.settings.taizen.language = game.language();
            game.set_tags(tags);
            self.replace(game, state.practice);
            self.world = world;
            self.world.rebind(&self.game);
            self.debug.god_mode = rules.invulnerable;
            self.debug.stealth = rules.hidden;
            self.debug.sight_percent = rules.sight;
            self.settings.keep_enemies_active = rules.active;
            self.paused = true;
        }
        Ok(())
    }

    pub(super) fn state_slot(&mut self, save: bool) {
        let slot = self.settings.taizen.slot + 1;
        let result = campaign_saves::state_directory(TITLE).and_then(|directory| {
            self.state_file(&directory.join(format!("taizen-slot-{slot}.tstate")), save)
        });
        self.controls.clear();
        match result {
            Err(e) => {
                self.panel.open = true;
                self.panel.select_page(settings::menu::Page::Simulation);
                self.panel.notice = e;
            }
            Ok(()) => {
                self.panel.notice.clear();
                self.toast = Some((
                    Instant::now(),
                    format!("{} state {slot}", if save { "Saved" } else { "Loaded" }),
                ));
            }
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
            .panel
            .campaigns
            .open_at(TITLE, session.save_path.clone())?;
        let id = session
            .panel
            .campaigns
            .catalog()?
            .create("Separate profile", None)?;
        let alternate = session.panel.campaigns.path(id)?;
        session.activate(id)?;
        assert!(session.game.at_title());
        assert_eq!(session.save_path, alternate);
        assert!(session.practice_mission.is_none());
        std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
    }
}
