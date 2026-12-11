use crate::debug::Debug;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Experiment {
    pub remember: bool,
    pub god_mode: bool,
    pub stealth: bool,
    pub armor: bool,
    pub click_teleport: bool,
    pub click_kill: bool,
}

impl Experiment {
    pub fn capture(&mut self, debug: &Debug) {
        if self.remember {
            self.god_mode = debug.god_mode;
            self.stealth = debug.stealth;
            self.armor = debug.armor;
            self.click_teleport = debug.click_teleport;
            self.click_kill = debug.click_kill;
        }
    }

    pub fn restore_tools(self, debug: &mut Debug) {
        if self.remember {
            debug.click_teleport = self.click_teleport;
            debug.click_kill = self.click_kill && !self.click_teleport;
        }
    }

    pub fn apply(self, game: &mut tenchu_core::game::Game) {
        if self.remember {
            game.roster.get_mut(game.player_id).invulnerable = self.god_mode;
            game.combat.armor = self.armor;
            game.intelligence.ignore_player = self.stealth;
            if self.stealth {
                game.intelligence.alert = 0;
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn apply_native(self, world: &mut tenchu_core::tenchu2::world::World) {
        if self.remember {
            world.actors[world.player].actor.invulnerable = self.god_mode;
            world.controls.armor = self.armor;
            world.ai.ignore_player = self.stealth;
        }
    }
}

impl super::menu::Item {
    pub fn remembers_experiment(self) -> bool {
        matches!(
            self,
            Self::RememberExperiment
                | Self::GodMode
                | Self::Stealth
                | Self::Armor
                | Self::ClickTeleport
                | Self::ClickKill
                | Self::GameplayPreset
        )
    }
}
