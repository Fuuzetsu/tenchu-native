use super::{menu::Item, runtime::Runtime};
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
    // None leaves the stage's loadout alone. Zero explicitly removes the item.
    gaisen_items: [Option<u8>; 19],
    tenchu2_items: [Option<u8>; 21],
}

impl Experiment {
    pub fn capture(&mut self, runtime: Runtime, debug: &mut Debug, item: Item, reset: bool) {
        let saved: &mut [Option<u8>] = match runtime {
            Runtime::Gaisen => &mut self.gaisen_items,
            Runtime::Tenchu2 => &mut self.tenchu2_items,
        };
        match item {
            Item::Inventory(_) | Item::GiveItems | Item::ClearItems => {
                let edits = if self.remember {
                    saved
                } else {
                    &mut debug.pending_items
                };
                for slot in &debug.inventory {
                    if let Item::Inventory(id) = item
                        && id != slot.id
                    {
                        continue;
                    }
                    edits[slot.id] = (!reset).then_some(slot.count);
                }
                return;
            }
            Item::RememberExperiment if self.remember => {
                for (slot, pending) in saved.iter_mut().zip(&mut debug.pending_items) {
                    if let Some(count) = pending.take() {
                        *slot = Some(count);
                    }
                }
            }
            Item::RememberExperiment | Item::ResetTweaks | Item::Reset => {
                *self = Self::default();
                debug.pending_items.fill(None);
                return;
            }
            Item::GodMode
            | Item::Stealth
            | Item::Armor
            | Item::ClickTeleport
            | Item::ClickKill
            | Item::GameplayPreset => {}
            _ => return,
        }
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
            game.apply_inventory_overrides(&self.gaisen_items);
            game.intelligence.ignore_player = self.stealth;
            if self.stealth {
                game.intelligence.alert = 0;
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn apply_native(self, world: &mut tenchu_core::tenchu2::world::World) {
        self.apply_native_toggles(world);
        if self.remember {
            let inventory = &mut world.actors[world.player].actor.inventory;
            // Only the native equipment menu slots can be restored from settings.
            for (id, count) in self.tenchu2_items.into_iter().enumerate() {
                if let Some(count) = count
                    && !matches!(id, 3 | 19)
                {
                    inventory.set_amount(
                        tenchu_core::tenchu2::inventory::Item::try_from(id as u8).unwrap(),
                        count,
                    );
                }
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn apply_native_toggles(self, world: &mut tenchu_core::tenchu2::world::World) {
        if self.remember {
            world.actors[world.player].actor.invulnerable = self.god_mode;
            world.controls.armor = self.armor;
            world.ai.ignore_player = self.stealth;
        }
    }
}

#[test]
fn legacy_experiment_settings_keep_armor_and_separate_the_two_item_lists() {
    use crate::debug::InventorySlot;

    let mut saved: Experiment = serde_json::from_str(r#"{"remember":true,"armor":true}"#).unwrap();
    assert!(saved.gaisen_items.iter().all(Option::is_none));
    assert!(saved.tenchu2_items.iter().all(Option::is_none));

    for (runtime, name, count) in [
        (Runtime::Gaisen, "Shuriken", 255),
        (Runtime::Tenchu2, "Healing potion", 0),
    ] {
        let mut debug = Debug::default();
        debug.inventory.push(InventorySlot { id: 1, name, count });
        saved.capture(runtime, &mut debug, Item::Inventory(1), false);
    }
    let restored: Experiment =
        serde_json::from_slice(&serde_json::to_vec(&saved).unwrap()).unwrap();
    assert!(restored.armor);
    assert_eq!(restored.gaisen_items[1], Some(255));
    assert_eq!(restored.tenchu2_items[1], Some(0));
}
