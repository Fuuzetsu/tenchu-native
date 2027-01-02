use super::{menu::Item, runtime::Runtime};
use crate::debug::Debug;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SavedExperiment")]
pub struct Experiment {
    pub remember: bool,
    pub remember_items: bool,
    pub reduce_item_counts: bool,
    pub god_mode: bool,
    pub stealth: bool,
    pub armor: bool,
    pub click_teleport: bool,
    pub click_kill: bool,
    // None leaves the stage's loadout alone. Zero explicitly removes the item.
    gaisen_items: [Option<u8>; 19],
    tenchu2_items: [Option<u8>; 21],
    darkness_items: [Option<u8>; 30],
    kurenai_items: [tenchu_kurenai::practice::Counts; 2],
    pub(crate) taizen_items: [[Option<u8>; 32]; 4],
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct SavedExperiment {
    remember: bool,
    remember_items: Option<bool>,
    reduce_item_counts: Option<bool>,
    god_mode: bool,
    stealth: bool,
    armor: bool,
    click_teleport: bool,
    click_kill: bool,
    gaisen_items: [Option<u8>; 19],
    tenchu2_items: [Option<u8>; 21],
    darkness_items: [Option<u8>; 30],
    kurenai_items: [tenchu_kurenai::practice::Counts; 2],
    pub(crate) taizen_items: [[Option<u8>; 32]; 4],
}

impl Default for Experiment {
    fn default() -> Self {
        SavedExperiment::default().into()
    }
}

impl From<SavedExperiment> for Experiment {
    fn from(saved: SavedExperiment) -> Self {
        // v0.49 and v0.50 used one switch. Preserve actual item choices, including zero.
        let remember_items = saved.remember_items.unwrap_or_else(|| {
            saved.remember
                && saved
                    .gaisen_items
                    .iter()
                    .chain(&saved.tenchu2_items)
                    .any(Option::is_some)
        });
        let mut experiment = Self {
            remember: saved.remember,
            remember_items,
            reduce_item_counts: saved.reduce_item_counts.unwrap_or(true),
            god_mode: saved.god_mode,
            stealth: saved.stealth,
            armor: saved.armor,
            click_teleport: saved.click_teleport,
            click_kill: saved.click_kill,
            taizen_items: saved
                .taizen_items
                .map(|row| row.map(|x| x.map(|n| n.min(25)))),
            gaisen_items: saved.gaisen_items,
            tenchu2_items: saved.tenchu2_items,
            darkness_items: saved.darkness_items.map(|count| count.map(|n| n.min(25))),
            kurenai_items: saved
                .kurenai_items
                .map(|items| items.map(|count| count.map(|n| n.min(25)))),
        };
        if !remember_items {
            experiment.forget_items();
        }
        experiment
    }
}

impl Experiment {
    fn forget_items(&mut self) {
        self.reduce_item_counts = true;
        self.taizen_items = Default::default();
        self.gaisen_items.fill(None);
        self.tenchu2_items.fill(None);
        self.darkness_items.fill(None);
        self.kurenai_items = Default::default();
    }

    pub fn persistent(&self) -> bool {
        self.remember || self.remember_items
    }

    pub fn fixed_items(&self) -> Option<[Option<u8>; 19]> {
        (self.remember_items && !self.reduce_item_counts).then_some(self.gaisen_items)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn fixed_native_items(&self) -> Option<[Option<u8>; 21]> {
        (self.remember_items && !self.reduce_item_counts).then_some(self.tenchu2_items)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn darkness_items(&self) -> Option<tenchu_rfd::Loadout> {
        self.remember_items.then_some(self.darkness_items)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn kurenai_items(
        &self,
        hero: tenchu_assets::kurenai::player::Hero,
    ) -> Option<tenchu_kurenai::practice::Counts> {
        self.remember_items
            .then_some(self.kurenai_items[hero as usize])
    }

    pub fn capture(&mut self, runtime: Runtime, debug: &mut Debug, item: Item, reset: bool) {
        if runtime == Runtime::Kurenai && item == Item::RememberItems && self.remember_items {
            for (saved, pending) in self
                .kurenai_items
                .iter_mut()
                .zip(&mut debug.kurenai.pending)
            {
                for (slot, edit) in saved.iter_mut().zip(pending) {
                    if let Some(count) = edit.take() {
                        *slot = Some(count);
                    }
                }
            }
            return;
        }
        let saved: &mut [Option<u8>] = match runtime {
            Runtime::Gaisen => &mut self.gaisen_items,
            Runtime::Tenchu2 => &mut self.tenchu2_items,
            Runtime::Darkness => &mut self.darkness_items,
            Runtime::Kurenai => &mut self.kurenai_items[debug.kurenai.hero],
            Runtime::Taizen => {
                if matches!(
                    item,
                    Item::Inventory(_) | Item::GiveItems | Item::ClearItems
                ) {
                    return;
                }
                self.taizen_items.as_flattened_mut()
            }
        };
        match item {
            Item::Inventory(_) | Item::GiveItems | Item::ClearItems => {
                let edits: &mut [Option<u8>] = if self.remember_items {
                    saved
                } else if runtime == Runtime::Kurenai {
                    &mut debug.kurenai.pending[debug.kurenai.hero]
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
            Item::RememberItems if self.remember_items => {
                for (slot, pending) in saved.iter_mut().zip(&mut debug.pending_items) {
                    if let Some(count) = pending.take() {
                        *slot = Some(count);
                    }
                }
                return;
            }
            Item::RememberItems => {
                self.forget_items();
                debug.pending_items.fill(None);
                debug.kurenai.pending = Default::default();
                return;
            }
            Item::ResetTweaks | Item::Reset => {
                *self = Self::default();
                debug.pending_items.fill(None);
                debug.kurenai.pending = Default::default();
                return;
            }
            Item::RememberExperiment
            | Item::GodMode
            | Item::Stealth
            | Item::Armor
            | Item::ClickTeleport
            | Item::ClickKill
            | Item::GameplayPreset => {}
            _ => return,
        }
        self.god_mode = self.remember && debug.god_mode;
        self.stealth = self.remember && debug.stealth;
        // Equipment in Kurenai can set the same bit as the practice option.
        let equipped =
            runtime == Runtime::Kurenai && debug.kurenai.initial_armor[debug.kurenai.player];
        self.armor = self.remember && debug.armor && (!equipped || self.armor);
        self.click_teleport = self.remember && debug.click_teleport;
        self.click_kill = self.remember && debug.click_kill;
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
        if self.remember_items {
            game.apply_inventory_overrides(&self.gaisen_items);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn apply_native(self, world: &mut tenchu_core::tenchu2::world::World) {
        self.apply_native_toggles(world);
        if self.remember_items {
            world.actors[world.player]
                .actor
                .inventory
                .apply_overrides(&self.tenchu2_items);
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
fn legacy_experiment_settings_keep_armor_and_separate_game_inventories() {
    use crate::debug::InventorySlot;

    let mut saved: Experiment = serde_json::from_str(r#"{"remember":true,"armor":true}"#).unwrap();
    assert!(saved.remember && saved.armor && !saved.remember_items);
    assert!(saved.reduce_item_counts);
    assert!(saved.gaisen_items.iter().all(Option::is_none));
    assert!(saved.tenchu2_items.iter().all(Option::is_none));

    saved.remember_items = true;
    for (runtime, name, count) in [
        (Runtime::Gaisen, "Shuriken", 255),
        (Runtime::Tenchu2, "Healing potion", 0),
        (Runtime::Darkness, "Retrieving hook", 25),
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
    assert_eq!(restored.darkness_items[1], Some(25));
}

#[test]
fn upgrading_a_combined_preference_keeps_disabled_items_but_respects_explicit_opt_out() {
    let mut items = [None; 21];
    items[1] = Some(0);
    let mut old = serde_json::json!({"remember":true, "armor":true, "tenchu2_items":items});
    let upgraded: Experiment = serde_json::from_value(old.clone()).unwrap();
    assert!(upgraded.remember_items && upgraded.remember && upgraded.armor);
    assert!(upgraded.reduce_item_counts);
    assert_eq!(upgraded.tenchu2_items[1], Some(0));
    old["remember_items"] = false.into();
    let opted_out: Experiment = serde_json::from_value(old).unwrap();
    assert!(!opted_out.remember_items && opted_out.armor);
    assert!(opted_out.tenchu2_items.iter().all(Option::is_none));
}

#[test]
fn resetting_either_checkbox_only_forgets_its_own_edits() {
    use crate::debug::InventorySlot;
    let mut saved = Experiment {
        remember: true,
        remember_items: true,
        reduce_item_counts: false,
        armor: true,
        ..Default::default()
    };
    let mut debug = Debug::default();
    debug.armor = true;
    debug.inventory.push(InventorySlot {
        id: 1,
        name: "Shuriken",
        count: 7,
    });
    saved.capture(Runtime::Gaisen, &mut debug, Item::Inventory(1), false);
    debug.inventory[0].count = 3;
    saved.capture(Runtime::Tenchu2, &mut debug, Item::Inventory(1), false);
    saved.remember = false;
    saved.capture(Runtime::Tenchu2, &mut debug, Item::RememberExperiment, true);
    assert!(!saved.armor && debug.armor);
    assert!(!saved.reduce_item_counts);
    assert_eq!(saved.gaisen_items[1], Some(7));
    assert_eq!(saved.tenchu2_items[1], Some(3));
    saved.remember = true;
    saved.capture(
        Runtime::Tenchu2,
        &mut debug,
        Item::RememberExperiment,
        false,
    );
    saved.remember_items = false;
    saved.capture(Runtime::Tenchu2, &mut debug, Item::RememberItems, true);
    assert!(saved.armor && saved.remember);
    assert!(saved.reduce_item_counts);
    assert!(
        saved
            .gaisen_items
            .iter()
            .chain(&saved.tenchu2_items)
            .all(Option::is_none)
    );
    assert_eq!(debug.inventory[0].count, 3);
}
