use super::*;
use crate::enemy_replacements::{self, Event};

impl Application {
    pub(super) fn replacement_action(&mut self, event: Event) -> Result<()> {
        match event {
            Event::Focus(id) => {
                if self
                    .campaign
                    .game
                    .roster
                    .actors
                    .get(id)
                    .and_then(Option::as_ref)
                    .is_none()
                {
                    return Err("Actor is no longer in this mission".into());
                }
                self.debug.selected_actor = id;
                self.debug.inspect_actor = true;
                let point = enemy_replacements::location(&self.campaign.game, id)
                    .ok_or("No placed or scripted location is available")?;
                self.debug.free_camera(&self.campaign.game).focus(
                    glam::Vec3::from(point.to_array().map(|v| v as f32)) - glam::Vec3::Y * 900.0,
                    false,
                );
                self.menu.open = false;
                self.set_paused(true);
                Ok(())
            }
            Event::ReturnCamera => {
                self.debug.return_camera();
                Ok(())
            }
            Event::Apply { key, lineup } => {
                if !self.menu.enemy_replacements.allowed
                    || key != enemy_replacements::key(&self.campaign.game)
                {
                    return Err(
                        "Open the replacement table in the current regular T1 mission".into(),
                    );
                }
                let view = self.view.as_ref().ok_or("Renderer is not ready")?;
                let library = view
                    .model_library
                    .as_ref()
                    .ok_or("Model library is not ready")?;
                let mut options = self.campaign.options;
                options.layout = self.campaign.game.mission.layout_index + 1;
                let mut game = options.load_equipped(
                    &self.assets,
                    self.campaign.seed,
                    self.campaign.game.player().inventory[..20]
                        .try_into()
                        .unwrap(),
                )?;
                enemy_replacements::apply(&mut game, &lineup, library)?;
                self.stop_edited_recording();
                if lineup.is_empty() {
                    self.settings.enemy_replacements.remove(&key);
                } else {
                    self.settings.enemy_replacements.insert(key, lineup);
                }
                self.campaign.options = options;
                self.campaign.game = game;
                self.campaign.screen = Screen::Playing;
                self.menu.enemy_replacements.applied();
                // Already prepared above; reload detects the imported script identities.
                self.reload_game()?;
                self.menu.open = false;
                self.sync_pause();
                Ok(())
            }
        }
    }

    pub(super) fn load_enemy_replacements(&mut self) -> Result<()> {
        let game = &self.campaign.game;
        if game.tick != 0
            || self.campaign.patrols.is_some()
            || game.trial.is_some()
            || game.mission.world_vram.is_some()
            || self.campaign.randomized.is_some()
            || self.demo.is_some()
            || self.studio_previous.is_some()
            || game
                .roster
                .order
                .iter()
                .any(|&id| game.roster.get(id).script_kind.is_some())
        {
            return Ok(());
        }
        let Some(lineup) = self
            .settings
            .enemy_replacements
            .get(&enemy_replacements::key(game))
            .filter(|v| !v.is_empty())
            .cloned()
        else {
            return Ok(());
        };
        let view = self.view.as_mut().ok_or("Renderer is not ready")?;
        if view.model_library.is_none() {
            view.load_model_library(&self.assets, game, &self.settings)?;
        }
        // Keep a failed import from leaving a partly replaced mission behind.
        let encoded = postcard::to_allocvec(game).map_err(|e| e.to_string())?;
        let mut prepared: Game = postcard::from_bytes(&encoded).map_err(|e| e.to_string())?;
        enemy_replacements::apply(&mut prepared, &lineup, view.model_library.as_ref().unwrap())?;
        self.campaign.game = prepared;
        self.stop_edited_recording();
        Ok(())
    }
}
