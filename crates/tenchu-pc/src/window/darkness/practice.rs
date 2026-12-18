use super::{Debug, Game, Result, Settings};
use crate::{
    debug::InventorySlot,
    settings::{menu::Item, runtime::Runtime},
};
use tenchu_rfd::{EQUIPMENT, Tweaks};

#[derive(Default)]
pub(super) struct Practice {
    loaded: bool,
    applied: bool,
    armor: Option<bool>,
}

impl Practice {
    pub fn reset(&mut self, game: &mut Game, settings: &Settings, debug: &mut Debug) {
        *self = Self::default();
        let saved = settings.experiment;
        debug.god_mode = saved.remember && saved.god_mode;
        debug.stealth = saved.remember && saved.stealth;
        debug.click_teleport = false;
        debug.click_kill = false;
        saved.restore_tools(debug);
        self.armor = saved.remember.then_some(saved.armor);
        debug.sight_percent = settings.sight_percent;
        debug.pending_items.fill(None);
        debug.inventory.clear();
        debug.inventory_unlimited = false;
        self.configure(game, settings, debug);
    }

    fn configure(&self, game: &mut Game, settings: &Settings, debug: &mut Debug) {
        debug.armor = self.armor.unwrap_or(game.state().players[0].armor != 0);
        game.set_tweaks(Tweaks {
            armor: self.armor,
            fixed_items: settings
                .experiment
                .darkness_items()
                .filter(|_| !settings.experiment.reduce_item_counts),
            god_mode: debug.god_mode,
            stealth: debug.stealth,
            keep_active: settings.keep_enemies_active,
            sight_percent: debug.sight_percent,
        });
    }

    fn refresh(&self, game: &Game, debug: &mut Debug) {
        debug.inventory.clear();
        if !game.state().playing() {
            return;
        }
        let player = &game.state().players[0];
        debug
            .inventory
            .extend(
                EQUIPMENT
                    .iter()
                    .enumerate()
                    .map(|(id, &(code, name))| InventorySlot {
                        id,
                        name,
                        count: player.items[code],
                    }),
            );
    }

    pub fn sync(&mut self, game: &mut Game, settings: &Settings, debug: &mut Debug) -> Result<()> {
        if game.state().players[0].maximum <= 0. {
            if self.loaded {
                self.reset(game, settings, debug);
            }
            return Ok(());
        }
        if !self.loaded {
            self.loaded = true;
            self.configure(game, settings, debug);
        }
        let mut result = Ok(());
        if game.state().playing() {
            let first = !self.applied;
            self.applied = true;
            if let Some(counts) = settings.experiment.darkness_items()
                && (first || !settings.experiment.reduce_item_counts)
                && counts.iter().zip(EQUIPMENT).any(|(&count, (code, _))| {
                    count.is_some_and(|n| n != game.state().players[0].items[code])
                })
            {
                let applied = game.set_inventory(0, &counts);
                if first {
                    result = applied;
                }
            }
        }
        self.refresh(game, debug);
        result
    }

    pub fn change(
        &mut self,
        game: &mut Game,
        settings: &mut Settings,
        debug: &mut Debug,
        item: Item,
        delta: Option<i32>,
    ) -> Result<bool> {
        use Item::*;
        let reset = delta.is_none();
        let step = delta.unwrap_or(0);
        match item {
            RememberExperiment | RememberItems | ReduceItemCounts => {
                if reset {
                    item.reset_setting(settings);
                } else {
                    item.change_setting(settings, step);
                }
            }
            ClickTeleport => {
                debug.click_teleport = !reset && !debug.click_teleport;
                if debug.click_teleport {
                    debug.click_kill = false;
                }
            }
            ClickKill => {
                debug.click_kill = !reset && !debug.click_kill;
                if debug.click_kill {
                    debug.click_teleport = false;
                }
            }
            GodMode => debug.god_mode = !reset && !debug.god_mode,
            Stealth => debug.stealth = !reset && !debug.stealth,
            Armor => self.armor = (!reset).then_some(!debug.armor),
            KeepEnemiesActive => {
                settings.keep_enemies_active = !reset && !settings.keep_enemies_active
            }
            SightDistance => {
                debug.sight_percent = if reset {
                    100
                } else {
                    (i32::from(debug.sight_percent) + step * 25).clamp(0, 400) as u16
                };
                settings.sight_percent = debug.sight_percent;
            }
            GiveItems | ClearItems | Inventory(_) => {
                if debug.inventory.is_empty() {
                    return Err("Start a mission to edit equipment.".into());
                }
                if !reset {
                    let mut counts = [None; EQUIPMENT.len()];
                    if let Inventory(id) = item {
                        let slot = debug.inventory.get(id).ok_or("Unknown inventory slot.")?;
                        counts[id] = Some((i32::from(slot.count) + step).clamp(0, 25) as u8);
                    } else {
                        for (i, (code, _)) in EQUIPMENT.iter().enumerate() {
                            counts[i] = Some(
                                if item == GiveItems && [3, 5, 8, 11, 12, 18].contains(code) {
                                    10
                                } else {
                                    0
                                },
                            );
                        }
                    }
                    game.set_inventory(0, &counts)?;
                    self.refresh(game, debug);
                }
            }
            _ => return Ok(false),
        }
        debug.armor = self.armor.unwrap_or(game.state().players[0].armor != 0);
        settings
            .experiment
            .capture(Runtime::Darkness, debug, item, reset);
        self.configure(game, settings, debug);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_rfd::{Pad, fixtures};

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn saved_experiment_and_live_bag() -> Result<()> {
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let start = || -> Result<Game> {
            let mut game = Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?;
            fixtures::story(&mut game, true, |_| Ok(()))?;
            Ok(game)
        };
        let mut settings = Settings::default();
        let mut debug = Debug::default();
        let mut tools = Practice::default();
        let mut game = start()?;
        tools.reset(&mut game, &settings, &mut debug);
        tools.sync(&mut game, &settings, &mut debug)?;
        let tick = game.state().total;
        for item in [
            Item::GodMode,
            Item::RememberExperiment,
            Item::GiveItems,
            Item::RememberItems,
            Item::ReduceItemCounts,
        ] {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
            assert!(tools.change(&mut game, &mut settings, &mut debug, item, Some(1))?);
        }
        assert!(debug.god_mode);
        assert_eq!(game.state().players[0].items[5], 10);
        assert_eq!(game.state().total, tick);
        let saved = serde_json::to_vec(&settings).unwrap();
        let mut settings: Settings = serde_json::from_slice(&saved).unwrap();
        assert!(settings.experiment.remember_items && !settings.experiment.reduce_item_counts);
        game = start()?;
        tools.reset(&mut game, &settings, &mut debug);
        assert!(debug.god_mode);
        tools.sync(&mut game, &settings, &mut debug)?;
        assert_eq!(game.state().players[0].items[5], 10);
        let mut used = false;
        for i in 0..240 {
            let buttons = match i {
                0 => Pad::DOWN,
                40 => Pad::Y,
                _ => 0,
            };
            game.tick([
                Some(Pad {
                    buttons,
                    ..Pad::default()
                }),
                None,
                None,
                None,
            ])?;
            used |= game.state().players[0].action == 90;
            assert_eq!(game.state().players[0].items[3], 10);
            tools.sync(&mut game, &settings, &mut debug)?;
        }
        assert!(used);
        let before = *game.state();
        tools.change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::RememberItems,
            Some(-1),
        )?;
        assert!(settings.experiment.darkness_items().is_none());
        assert_eq!(*game.state(), before);
        tools.change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::ClearItems,
            Some(1),
        )?;
        assert_eq!(game.state().players[0].items[0], 1);
        assert!(debug.inventory.iter().all(|s| s.count == 0));
        Ok(())
    }
}
