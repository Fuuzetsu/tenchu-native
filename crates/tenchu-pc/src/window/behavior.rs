use super::*;
use tenchu_core::ai::profiles::Settings as Profiles;

impl Application {
    pub(super) fn set_behavior_profiles(&mut self, settings: Profiles) {
        if self.campaign.game.intelligence.profiles != settings {
            self.stop_edited_recording();
        }
        self.settings.behavior_profiles = settings;
        self.campaign.game.set_behavior_profiles(settings);
        self.debug.update(&self.campaign.game);
    }

    pub(super) fn edit_behavior(&mut self, item: Item, direction: i32, reset: bool) -> Result<()> {
        if matches!(item, Item::ActorCombat | Item::ActorIdle) {
            if !self.campaign.playing() || self.demo.is_some() || self.benchmarks.run.is_some() {
                return Err("Start a mission before editing guard behavior".into());
            }
            self.debug.update(&self.campaign.game);
            let mut overrides = self.debug.actor_behavior.ok_or("Select an ordinary living guard; story actors, bosses, civilians and animals are protected")?;
            crate::settings::behavior::change_actor(&mut overrides, item, direction, reset);
            self.campaign
                .game
                .set_actor_behavior(self.debug.selected_actor, overrides)?;
            self.stop_edited_recording();
            self.debug.actors_edited = true;
            self.trial.eligible = false;
            self.debug.update(&self.campaign.game);
            return Ok(());
        }
        let mut settings = self.settings.behavior_profiles;
        crate::settings::behavior::change(&mut settings, item, direction, reset);
        self.set_behavior_profiles(settings);
        Ok(())
    }
}
