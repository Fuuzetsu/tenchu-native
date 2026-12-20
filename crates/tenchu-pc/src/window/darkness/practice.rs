use super::{Debug, Game, Result, Settings};
use crate::{
    debug::InventorySlot,
    settings::{RFD_STEALTH_HEADS, gameplay, menu::Item, runtime::Runtime},
};
use tenchu_rfd::{EQUIPMENT, Tweaks};

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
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
        debug.bandages = None;
        self.configure(game, settings, debug);
    }

    pub(super) fn restore_defaults(
        &mut self,
        game: &mut Game,
        settings: &Settings,
        debug: &mut Debug,
    ) {
        let previous = std::mem::take(debug);
        debug.actors_edited = previous.actors_edited;
        debug.rewind = previous.rewind;
        debug.rewind_bytes = previous.rewind_bytes;
        self.reset(game, settings, debug);
        self.refresh(game, debug);
    }

    fn saved_items(game: &Game, settings: &Settings) -> Option<tenchu_rfd::Loadout> {
        let mut items = settings.experiment.darkness_items()?;
        for (count, (code, _)) in items.iter_mut().zip(EQUIPMENT) {
            if !game.allows_extra(0, code) {
                *count = None;
            }
        }
        Some(items)
    }

    fn configure(&self, game: &mut Game, settings: &Settings, debug: &mut Debug) {
        debug.armor = self.armor.unwrap_or(game.state().players[0].armor != 0);
        game.set_tweaks(Tweaks {
            movesets: settings.rfd_movesets.map(|i| {
                i.checked_sub(1)
                    .and_then(|n| tenchu_rfd::campaign::Hero::ALL.get(n).copied())
            }),
            armor: self.armor,
            circle_action: settings.rfd_circle_action,
            guard_controls: settings.rfd_guard_controls,
            guard_draw: settings.rfd_guard_draw,
            unarmed_guard: settings.rfd_unarmed_guard,
            back_special: settings.rfd_back_special,
            subtitles: settings.rfd_subtitles,
            walk_threshold: settings
                .rfd_walking
                .enabled
                .then_some(settings.rfd_walking.threshold),
            fixed_items: Self::saved_items(game, settings)
                .filter(|_| !settings.experiment.reduce_item_counts),
            god_mode: debug.god_mode,
            stealth: debug.stealth,
            keep_active: settings.keep_enemies_active,
            strict_corpse_sight: settings.rfd_strict_corpse_sight,
            attack_assist: settings.rfd_attack_assist,
            multi_target_attacks: settings.rfd_multi_target_attacks,
            independent_attacks: settings.rfd_independent_attacks,
            quick_shuriken_dodge: settings.rfd_quick_shuriken_dodge,
            executions: settings.rfd_executions,
            execution_animations: settings
                .rfd_execution_animations
                .checked_sub(1)
                .and_then(|n| tenchu_rfd::campaign::Hero::ALL.get(n).copied()),
            alternate_death_chance: settings.rfd_death_chance,
            dismemberment: settings.rfd_dismemberment,
            bleeding: settings.rfd_bleeding,
            sheathing: settings.rfd_sheathing,
            behavior: settings.rfd_behavior,
            reinforcement_call: settings.rfd_reinforcement_call,
            reinforcement_limit: settings.rfd_reinforcement_limit,
            damage_escalation: settings.rfd_damage_escalation,
            sight_percent: debug.sight_percent,
            stealth_heads: (settings.rfd_stealth_heads != RFD_STEALTH_HEADS)
                .then_some(settings.rfd_stealth_heads),
        });
        debug.bandages = game.bleeding(0).map(|s| s.bandages);
    }

    pub(super) fn refresh(&self, game: &Game, debug: &mut Debug) {
        debug.bandages = game.bleeding(0).map(|s| s.bandages);
        debug.inventory.clear();
        if !game.state().playing() {
            return;
        }
        let player = &game.state().players[0];
        debug.inventory.extend(
            EQUIPMENT
                .iter()
                .enumerate()
                .filter(|(_, (code, _))| game.allows_extra(0, *code))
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
            if let Some(counts) = Self::saved_items(game, settings)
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

    pub fn preset(
        &mut self,
        game: &mut Game,
        settings: &mut Settings,
        debug: &mut Debug,
        index: usize,
    ) -> Result<()> {
        let preset = gameplay::PRESETS
            .get(index)
            .ok_or("Unknown gameplay preset.")?;
        if !game.state().playing() || game.state().players[0].health <= 0. {
            return Err("Choose a gameplay preset during a mission with a living player.".into());
        }
        self.armor = Some(false);
        self.apply(game, settings, debug, preset);
        Ok(())
    }

    fn apply(
        &self,
        game: &mut Game,
        settings: &mut Settings,
        debug: &mut Debug,
        preset: &gameplay::Preset,
    ) {
        settings.keep_enemies_active = preset.active;
        settings.rfd_movesets = [0; 2];
        settings.rfd_executions = Default::default();
        settings.rfd_execution_animations = 0;
        settings.rfd_dismemberment = Default::default();
        settings.rfd_stealth_heads = RFD_STEALTH_HEADS;
        settings.rfd_walking.enabled = false;
        settings.rfd_circle_action = Default::default();
        settings.rfd_guard_controls = false;
        settings.rfd_guard_draw = false;
        settings.rfd_unarmed_guard = true;
        settings.rfd_back_special = false;
        settings.rfd_camera_relative = false;
        settings.rfd_align_aim = true;
        settings.rfd_strict_corpse_sight = false;
        settings.rfd_attack_assist = false;
        settings.rfd_multi_target_attacks = false;
        settings.rfd_independent_attacks = false;
        settings.rfd_quick_shuriken_dodge = false;
        settings.rfd_behavior = Default::default();
        settings.rfd_bleeding = Default::default();
        settings.rfd_sheathing = Default::default();
        settings.rfd_reinforcement_call = Default::default();
        settings.rfd_reinforcement_limit = 0;
        game.clear_guard_overrides();
        settings.rfd_damage_escalation = Default::default();
        settings.cutscene_speed = preset.cutscenes;
        settings.sight_percent = preset.sight;
        debug.sight_percent = preset.sight;
        debug.speed = 100;
        debug.click_teleport = preset.practice;
        debug.click_kill = false;
        debug.teleport_armed = false;
        debug.pick_actor_position = false;
        debug.god_mode = preset.practice;
        debug.stealth = preset.practice;
        self.configure(game, settings, debug);
        settings
            .experiment
            .capture(Runtime::Darkness, debug, Item::GameplayPreset, false);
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
            GameplayPreset => {
                let count = gameplay::PRESETS.len() as i32;
                let index = if reset {
                    0
                } else {
                    let current = gameplay::current_for(Runtime::Darkness, settings, debug);
                    current.map_or(if step < 0 { count - 1 } else { 0 }, |i| {
                        (i as i32 + step).rem_euclid(count)
                    })
                };
                self.preset(game, settings, debug, index as usize)?;
                return Ok(true);
            }
            ResetTweaks => {
                self.apply(game, settings, debug, &gameplay::PRESETS[0]);
                return Ok(true);
            }
            Dismemberment | PlayerDismemberment | SeverDive | SeverArms | SeverSide
            | PlayerSeverHead | PlayerSeverArms | PlayerSeverSide | HeadRest => {
                use tenchu_core::game::dismemberment::{HeadRest as Rest, Settings as Cuts};
                let s = &mut settings.rfd_dismemberment;
                let default = Cuts::default();
                match item {
                    Dismemberment => s.enabled = !reset && !s.enabled,
                    PlayerDismemberment => s.player = !reset && !s.player,
                    HeadRest => {
                        let i = Rest::ALL.iter().position(|v| *v == s.head_rest).unwrap();
                        s.head_rest = if reset {
                            default.head_rest
                        } else {
                            Rest::ALL[(i as i32 + step).rem_euclid(Rest::ALL.len() as i32) as usize]
                        };
                    }
                    _ => {
                        let (v, orig) = match item {
                            SeverDive => (&mut s.dive_head, default.dive_head),
                            SeverArms => (&mut s.arms, default.arms),
                            SeverSide => (&mut s.right_arm, default.right_arm),
                            PlayerSeverHead => (&mut s.player_head, default.player_head),
                            PlayerSeverArms => (&mut s.player_arms, default.player_arms),
                            PlayerSeverSide => (&mut s.player_right_arm, default.player_right_arm),
                            _ => unreachable!(),
                        };
                        *v = if reset {
                            orig
                        } else {
                            (i32::from(*v) + step).clamp(0, 100) as u16
                        };
                    }
                }
            }
            EnemyExecutions
            | ExecutionRange
            | ExecutionVariants
            | ExecutionPolearmDemon
            | ExecutionDecapitation
            | ExecutionAnimations => {
                let s = &mut settings.rfd_executions;
                let default = tenchu_core::game::executions::Settings::default();
                match item {
                    ExecutionVariants => s.variants = !reset && !s.variants,
                    ExecutionPolearmDemon => s.polearm_demon = !reset && !s.polearm_demon,
                    ExecutionAnimations => {
                        let index = &mut settings.rfd_execution_animations;
                        *index = if reset {
                            0
                        } else {
                            (*index as i32 + step)
                                .rem_euclid(crate::settings::RFD_EXECUTIONS.len() as i32)
                                as usize
                        };
                    }
                    ExecutionRange => {
                        s.range_percent = if reset {
                            default.range_percent
                        } else {
                            (i32::from(s.range_percent) + 25 * step).clamp(25, 500) as u16
                        }
                    }
                    EnemyExecutions => {
                        s.chance = if reset {
                            default.chance
                        } else {
                            (i32::from(s.chance) + 5 * step).clamp(0, 100) as u16
                        }
                    }
                    ExecutionDecapitation => {
                        s.decapitation = if reset {
                            default.decapitation
                        } else {
                            (i32::from(s.decapitation) + step).clamp(0, 100) as u16
                        }
                    }
                    _ => unreachable!(),
                }
            }
            RfdDeathChance | RfdStealthHead(_) | RememberExperiment | RememberItems
            | ReduceItemCounts => {
                if reset {
                    item.reset_setting(settings);
                } else {
                    item.change_setting(settings, step);
                }
            }
            DetectionDamage | DetectionDamageLimit => {
                let slider = item.slider().unwrap();
                let escalation = &mut settings.rfd_damage_escalation;
                let defaults = tenchu_core::ai::escalation::Settings::default();
                let (value, default) = if item == DetectionDamage {
                    (&mut escalation.increment, defaults.increment)
                } else {
                    (&mut escalation.maximum, defaults.maximum)
                };
                *value = if reset {
                    default
                } else {
                    (i32::from(*value) + step * slider.step).clamp(slider.min, slider.max) as u16
                };
            }
            Sheathing | DoubleGuard | UnarmedAttacks | SheathedOneHit | StaySheathed => {
                let s = &mut settings.rfd_sheathing;
                let enabled = match item {
                    Sheathing => &mut s.enabled,
                    DoubleGuard => &mut s.double_guard,
                    UnarmedAttacks => &mut s.unarmed,
                    SheathedOneHit => &mut s.one_hit,
                    _ => &mut s.stay_sheathed,
                };
                *enabled = !reset && !*enabled;
            }
            SheathedSpeed | SheathedVisibility | SheathedDamage => {
                let slider = item.slider().unwrap();
                let s = &mut settings.rfd_sheathing;
                let value = match item {
                    SheathedSpeed => &mut s.speed,
                    SheathedVisibility => &mut s.visibility,
                    _ => &mut s.damage,
                };
                *value = if reset {
                    100
                } else {
                    (i32::from(*value) + step * slider.step).clamp(slider.min, slider.max) as u16
                };
            }
            Bleeding => settings.rfd_bleeding.enabled = !reset && !settings.rfd_bleeding.enabled,
            BleedingDetails => settings.bleeding_details = !reset && !settings.bleeding_details,
            MedicineBleeding => {
                settings.rfd_bleeding.medicine = reset || !settings.rfd_bleeding.medicine
            }
            BleedChance | BleedSeconds | BleedDamage | BandageLoadout => {
                let s = &mut settings.rfd_bleeding;
                let initial = tenchu_core::game::bleeding::Settings::default();
                let (value, default) = match item {
                    BleedChance => (&mut s.chance, initial.chance),
                    BleedSeconds => (&mut s.seconds, initial.seconds),
                    BleedDamage => (&mut s.damage, initial.damage),
                    _ => (&mut s.bandages, initial.bandages),
                };
                let slider = item.slider().unwrap();
                *value = if reset {
                    default
                } else {
                    (i32::from(*value) + step * slider.step).clamp(slider.min, slider.max) as u16
                };
            }
            Bandages => {
                let count = game
                    .bleeding(0)
                    .ok_or("Enable Player bleeding in a mission first.")?
                    .bandages;
                game.set_bandages(if reset {
                    settings.rfd_bleeding.bandages
                } else {
                    (i32::from(count) + step).clamp(0, 99) as u16
                })?;
            }
            UseBandage => {
                if !reset {
                    game.use_bandage()?;
                }
            }
            ReinforcementsPerCall | ReinforcementLimit => {
                use tenchu_core::roster::ReinforcementCall;
                let (value, default, max) = if item == ReinforcementLimit {
                    (
                        &mut settings.rfd_reinforcement_limit,
                        0,
                        tenchu_rfd::ACTOR_SLOTS,
                    )
                } else {
                    (
                        &mut settings.rfd_reinforcement_call.count,
                        ReinforcementCall::default().count,
                        ReinforcementCall::MAX_COUNT,
                    )
                };
                *value = if reset {
                    default
                } else {
                    (i32::from(*value) + step).clamp(0, i32::from(max)) as u16
                };
            }
            RandomReinforcements => {
                settings.rfd_reinforcement_call.random =
                    !reset && !settings.rfd_reinforcement_call.random
            }
            WitnessedKillReinforcements => {
                settings.rfd_reinforcement_call.witnessed_kills =
                    !reset && !settings.rfd_reinforcement_call.witnessed_kills
            }
            BehaviorProfiles | BehaviorCombat | BehaviorShuriken | BehaviorIdle
            | BehaviorQuickTurns | BehaviorProgression | BehaviorSeed => {
                crate::settings::behavior::change(&mut settings.rfd_behavior, item, step, reset);
            }
            ActorCombat | ActorIdle => {
                let slot = super::inspection::slot(debug.selected_actor)?;
                let (mut overrides, _) = game
                    .guard_behavior(slot)
                    .ok_or("Select a living patrol guard.")?;
                crate::settings::behavior::change_actor(&mut overrides, item, step, reset);
                game.set_guard_behavior(slot, overrides)?;
                debug.actors_edited = true;
                super::inspection::behavior(game, debug);
            }
            IndependentAttacks => {
                settings.rfd_independent_attacks = !reset && !settings.rfd_independent_attacks
            }
            QuickShurikenDodge => {
                settings.rfd_quick_shuriken_dodge = !reset && !settings.rfd_quick_shuriken_dodge
            }
            MultiTargetAttacks => {
                settings.rfd_multi_target_attacks = !reset && !settings.rfd_multi_target_attacks
            }
            AttackAssist => settings.rfd_attack_assist = !reset && !settings.rfd_attack_assist,
            StrictCorpseSight => {
                settings.rfd_strict_corpse_sight = !reset && !settings.rfd_strict_corpse_sight
            }
            CircleAction => {
                settings.rfd_circle_action = if reset {
                    Default::default()
                } else {
                    settings.rfd_circle_action.cycle(step)
                }
            }
            RfdMoveset(i @ 0..2) => {
                let value = &mut settings.rfd_movesets[i];
                *value = if reset {
                    0
                } else {
                    (*value as i32 + step).rem_euclid(crate::settings::RFD_MOVESETS.len() as i32)
                        as usize
                };
            }
            GuardDraw => settings.rfd_guard_draw = !reset && !settings.rfd_guard_draw,
            UnarmedGuard => settings.rfd_unarmed_guard = reset || !settings.rfd_unarmed_guard,
            GuardControls => settings.rfd_guard_controls = !reset && !settings.rfd_guard_controls,
            SubtitleLanguage => {
                settings.rfd_subtitles = if reset {
                    Default::default()
                } else {
                    crate::settings::edit::cycle(
                        settings.rfd_subtitles,
                        &tenchu_assets::darkness::events::Subtitles::ALL,
                        step,
                    )
                };
            }
            CameraRelative => {
                settings.rfd_camera_relative = !reset && !settings.rfd_camera_relative
            }
            AlignAim => settings.rfd_align_aim = reset || !settings.rfd_align_aim,
            BackSpecial => settings.rfd_back_special = !reset && !settings.rfd_back_special,
            AnalogWalking => settings.rfd_walking.enabled = !reset && !settings.rfd_walking.enabled,
            WalkThreshold => {
                let slider = item.slider().unwrap();
                let threshold = &mut settings.rfd_walking.threshold;
                *threshold = if reset {
                    crate::settings::Walking::default().threshold
                } else {
                    (i32::from(*threshold) + step * slider.step).clamp(slider.min, slider.max)
                        as u16
                };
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
                        let slot = debug
                            .inventory
                            .iter()
                            .find(|slot| slot.id == id)
                            .ok_or("Unknown inventory slot.")?;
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
        super::inspection::behavior(game, debug);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_rfd::{Pad, fixtures};
    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn subtitle_selection_persists_independently_of_ps1_and_gameplay_presets() -> Result<()> {
        use crate::settings::menu::{Page, rows_for};
        use tenchu_assets::{darkness::events::Subtitles, script::Language};
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        let mut s = Settings {
            subtitle_language: Some(Language::Japanese),
            ..Settings::default()
        };
        let mut debug = Debug::default();
        let mut practice = Practice::default();
        practice.reset(&mut game, &s, &mut debug);
        let item = Item::SubtitleLanguage;
        assert!(Runtime::Darkness.unavailable(item).is_none());
        assert!(practice.change(&mut game, &mut s, &mut debug, item, Some(3))?);
        assert_eq!(s.rfd_subtitles, Subtitles::German);
        practice.apply(&mut game, &mut s, &mut debug, &gameplay::PRESETS[0]);
        let data = serde_json::to_vec(&s).unwrap();
        let saved: Settings = serde_json::from_slice(&data).unwrap();
        assert_eq!(saved.rfd_subtitles, Subtitles::German);
        let row = |runtime| {
            rows_for(runtime, Page::General, &saved, &debug, true)
                .into_iter()
                .find(|r| r.item == item)
                .unwrap()
                .value
        };
        assert_eq!(row(Runtime::Gaisen), "Japanese");
        assert_eq!(row(Runtime::Darkness), "German");
        assert!(practice.change(&mut game, &mut s, &mut debug, item, None)?);
        assert_eq!(s.rfd_subtitles, Subtitles::Original);
        assert_eq!(s.subtitle_language, Some(Language::Japanese));
        Ok(())
    }

    #[test]
    fn rfd_death_pose_chance_is_independent_of_ps1_preferences() {
        use crate::settings::menu::{Page, rows_for};
        let mut settings = Settings {
            alternate_death_chance: 65,
            ..Settings::default()
        };
        let item = Item::RfdDeathChance;
        assert!(item.change_setting(&mut settings, 7));
        for runtime in [Runtime::Gaisen, Runtime::Tenchu2, Runtime::Darkness] {
            let rows = rows_for(
                runtime,
                Page::PlayerModel,
                &settings,
                &Debug::default(),
                true,
            );
            let value = rows
                .iter()
                .find(|row| row.item == item)
                .map(|row| row.value.as_str());
            assert_eq!(value, (runtime == Runtime::Darkness).then_some("35%"));
        }
        assert!(item.reset_setting(&mut settings));
        assert_eq!(settings.rfd_death_chance, 0);
        assert_eq!(settings.alternate_death_chance, 65);
    }
    #[test]
    fn side_chances_appear_only_in_rfd_and_use_the_gameplay_defaults() {
        use crate::settings::menu::{Page, rows_for};
        let mut settings = Settings::default();
        let debug = Debug::default();
        for runtime in [Runtime::Gaisen, Runtime::Tenchu2, Runtime::Darkness] {
            let rows = rows_for(runtime, Page::PersistentEffects, &settings, &debug, true);
            let chances = rows
                .iter()
                .filter_map(|row| match row.item {
                    Item::RfdStealthHead(i) => Some((i, row.value.as_str())),
                    _ => None,
                })
                .collect::<Vec<_>>();
            if runtime == Runtime::Darkness {
                assert_eq!(
                    chances,
                    [
                        (0, "15%"),
                        (1, "15%"),
                        (2, "15%"),
                        (3, "20%"),
                        (4, "30%"),
                        (5, "30%")
                    ]
                );
            } else {
                assert!(chances.is_empty());
            }
            assert_eq!(
                runtime.unavailable(Item::RfdStealthHead(5)).is_none(),
                runtime == Runtime::Darkness
            );
        }
        assert!(Item::RfdStealthHead(0).change_setting(&mut settings, 100));
        assert_eq!(settings.rfd_stealth_heads[0], 100);
        assert_eq!(
            gameplay::current_for(Runtime::Darkness, &settings, &debug),
            None
        );
        assert_eq!(gameplay::current(&settings, &debug), Some(0));
        assert!(Item::RfdStealthHead(0).reset_setting(&mut settings));
        assert_eq!(settings.rfd_stealth_heads, RFD_STEALTH_HEADS);
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn side_attack_chance_applies_live_with_retro_enabled() -> Result<()> {
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        for (chance, expected) in [(0, None), (100, Some(74))] {
            let mut game = Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?;
            fixtures::enter_mission(
                &mut game,
                Mission {
                    hero: Hero::Ayame,
                    stage: 1,
                    layout: 0,
                    difficulty: 1,
                },
            )?;
            let [x, y, z] = game.actors().iter().find(|a| a.id == 23).unwrap().position;
            game.move_player(0, [x, y, z - 100.])?;
            let mut settings = Settings {
                retro: true,
                ..Default::default()
            };
            let mut debug = Debug::default();
            let mut practice = Practice::default();
            practice.reset(&mut game, &settings, &mut debug);
            let mut first = None;
            for tick in 0..110 {
                if tick == 73 {
                    let before = *game.state();
                    assert!(practice.change(
                        &mut game,
                        &mut settings,
                        &mut debug,
                        Item::RfdStealthHead(4),
                        Some(chance - 30)
                    )?);
                    assert_eq!(*game.state(), before);
                    assert_eq!(settings.rfd_stealth_heads[4], chance as u16);
                    assert_eq!(
                        gameplay::current_for(Runtime::Darkness, &settings, &debug),
                        None
                    );
                }
                let pad = Pad {
                    buttons: if tick % 20 == 10 { Pad::X } else { 0 },
                    ..Default::default()
                };
                game.tick([Some(pad), None, None, None])?;
                if !game.separations().is_empty() {
                    first.get_or_insert(tick);
                }
            }
            assert_eq!(first, expected);
            practice.change(
                &mut game,
                &mut settings,
                &mut debug,
                Item::RfdStealthHead(4),
                None,
            )?;
            assert_eq!(settings.rfd_stealth_heads, RFD_STEALTH_HEADS);
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn gameplay_presets_do_not_edit_the_world_or_other_games() -> Result<()> {
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        let mut settings = Settings {
            quick_shuriken_dodge: true,
            ..Default::default()
        };
        let mut debug = Debug::default();
        let mut practice = Practice::default();
        practice.reset(&mut game, &settings, &mut debug);
        let initial = settings.clone();
        assert!(
            practice
                .preset(&mut game, &mut settings, &mut debug, 4)
                .is_err()
        );
        assert_eq!(settings, initial);
        fixtures::story(&mut game, true, |_| Ok(()))?;
        practice.sync(&mut game, &settings, &mut debug)?;
        let state = *game.state();
        for (item, steps) in [
            (Item::EnemyExecutions, 7),
            (Item::ExecutionRange, -4),
            (Item::ExecutionAnimations, -1),
            (Item::ExecutionVariants, 1),
            (Item::ExecutionPolearmDemon, 1),
            (Item::ExecutionDecapitation, 15),
            (Item::Dismemberment, 1),
            (Item::PlayerDismemberment, 1),
            (Item::PlayerSeverHead, 16),
            (Item::SeverSide, -50),
            (Item::HeadRest, 1),
            (Item::Bleeding, 1),
            (Item::BandageLoadout, 4),
            (Item::BleedChance, 2),
            (Item::Bandages, -1),
            (Item::MedicineBleeding, 1),
        ] {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
            assert!(practice.change(&mut game, &mut settings, &mut debug, item, Some(steps))?);
        }
        let enemy = crate::settings::menu::rows_for(
            Runtime::Darkness,
            crate::settings::menu::Page::EnemyBehavior,
            &settings,
            &debug,
            false,
        );
        for (item, expected) in [
            (Item::EnemyExecutions, "35%"),
            (Item::ExecutionRange, "200%"),
            (Item::ExecutionAnimations, "Tesshu"),
            (Item::ExecutionVariants, "All animations"),
            (Item::ExecutionDecapitation, "15%"),
        ] {
            assert_eq!(
                enemy.iter().find(|row| row.item == item).unwrap().value,
                expected
            );
        }
        assert_eq!(settings.enemy_executions, initial.enemy_executions);
        let cuts = crate::settings::menu::rows_for(
            Runtime::Darkness,
            crate::settings::menu::Page::PersistentEffects,
            &settings,
            &debug,
            false,
        );
        for (item, expected) in [
            (Item::PlayerSeverHead, "20%"),
            (Item::SeverSide, "0%"),
            (Item::HeadRest, "Tumbled pose"),
        ] {
            assert_eq!(
                cuts.iter().find(|row| row.item == item).unwrap().value,
                expected
            );
        }
        assert_eq!(settings.dismemberment, initial.dismemberment);
        let rows = crate::settings::menu::rows_for(
            Runtime::Darkness,
            crate::settings::menu::Page::Bleeding,
            &settings,
            &debug,
            false,
        );
        for (item, expected) in [
            (Item::BandageLoadout, "7"),
            (Item::Bandages, "2"),
            (Item::BleedChance, "35%"),
        ] {
            assert_eq!(
                rows.iter().find(|row| row.item == item).unwrap().value,
                expected
            );
        }
        assert!(!game.bleeding(0).unwrap().settings.medicine);
        assert!(
            practice
                .change(
                    &mut game,
                    &mut settings,
                    &mut debug,
                    Item::UseBandage,
                    Some(1)
                )
                .is_err()
        );
        assert_eq!(debug.bandages, Some(2));
        assert_eq!(settings.bleeding, initial.bleeding);
        for (i, preset) in gameplay::PRESETS.iter().enumerate() {
            settings.rfd_strict_corpse_sight = true;
            settings.rfd_attack_assist = true;
            settings.rfd_multi_target_attacks = true;
            settings.rfd_independent_attacks = true;
            settings.rfd_quick_shuriken_dodge = true;
            settings.rfd_damage_escalation.increment = 90;
            settings.rfd_stealth_heads = [100; 6];
            practice.preset(&mut game, &mut settings, &mut debug, i)?;
            assert!(game.bleeding(0).is_none() && debug.bandages.is_none());
            assert_eq!(settings.rfd_stealth_heads, RFD_STEALTH_HEADS);
            assert_eq!(
                gameplay::current_for(Runtime::Darkness, &settings, &debug),
                Some(i)
            );
            assert!(gameplay::current(&settings, &debug).is_none());
            assert_eq!(debug.god_mode, preset.practice);
            assert_eq!(settings.graphics, initial.graphics);
            assert_eq!(*game.state(), state);
        }
        practice.change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::GameplayPreset,
            Some(1),
        )?;
        assert_eq!(
            gameplay::current_for(Runtime::Darkness, &settings, &debug),
            Some(0)
        );
        use crate::settings::menu::{Page, rows_for};
        for (item, steps, value) in [
            (Item::DetectionDamage, 5, "+50%"),
            (Item::DetectionDamageLimit, 2, "+150%"),
        ] {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
            assert!(practice.change(&mut game, &mut settings, &mut debug, item, Some(steps))?);
            let rows = rows_for(
                Runtime::Darkness,
                Page::Simulation,
                &settings,
                &debug,
                false,
            );
            assert_eq!(
                rows.iter().find(|row| row.item == item).unwrap().value,
                value
            );
        }
        assert!(gameplay::current_for(Runtime::Darkness, &settings, &debug).is_none());
        assert_eq!(settings.damage_escalation, initial.damage_escalation);
        assert_eq!(game.detections(0), Some((0, 0)));
        for option in [Item::IndependentAttacks, Item::QuickShurikenDodge] {
            assert_eq!(Runtime::Darkness.unavailable(option), None);
            assert!(practice.change(&mut game, &mut settings, &mut debug, option, Some(1))?);
        }
        assert!(settings.rfd_independent_attacks && settings.rfd_quick_shuriken_dodge);
        assert_eq!(settings.independent_attacks, initial.independent_attacks);
        assert_eq!(settings.quick_shuriken_dodge, initial.quick_shuriken_dodge);
        let item = Item::MultiTargetAttacks;
        assert_eq!(Runtime::Darkness.unavailable(item), None);
        assert!(practice.change(&mut game, &mut settings, &mut debug, item, Some(1))?);
        assert!(settings.rfd_multi_target_attacks);
        assert_eq!(settings.multi_target_attacks, initial.multi_target_attacks);
        let item = Item::AttackAssist;
        assert_eq!(Runtime::Darkness.unavailable(item), None);
        assert!(practice.change(&mut game, &mut settings, &mut debug, item, Some(1))?);
        assert!(settings.rfd_attack_assist);
        assert_eq!(settings.attack_assist, initial.attack_assist);
        let item = Item::StrictCorpseSight;
        assert_eq!(Runtime::Darkness.unavailable(item), None);
        assert!(practice.change(&mut game, &mut settings, &mut debug, item, Some(1))?);
        assert_eq!(
            gameplay::current_for(Runtime::Darkness, &settings, &debug),
            None
        );
        let saved = serde_json::to_vec(&settings).unwrap();
        let mut settings: Settings = serde_json::from_slice(&saved).unwrap();
        assert_eq!(settings.rfd_damage_escalation.maximum, 150);
        assert_eq!(settings.rfd_damage_escalation.increment, 50);
        for (runtime, value) in [
            (Runtime::Darkness, "On"),
            (Runtime::Gaisen, "Off"),
            (Runtime::Tenchu2, "Off"),
        ] {
            let rows = rows_for(runtime, Page::Simulation, &settings, &debug, false);
            let dodge = rows
                .iter()
                .find(|r| r.item == Item::QuickShurikenDodge)
                .unwrap();
            assert_eq!(dodge.value, "On");
            for control in [
                item,
                Item::AttackAssist,
                Item::MultiTargetAttacks,
                Item::IndependentAttacks,
            ] {
                assert_eq!(
                    rows.iter().find(|r| r.item == control).unwrap().value,
                    value
                );
            }
        }
        practice.change(&mut game, &mut settings, &mut debug, Item::Armor, Some(1))?;
        debug.speed = 25;
        practice.change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::ResetTweaks,
            Some(1),
        )?;
        assert!(!settings.rfd_strict_corpse_sight);
        assert!(!settings.rfd_attack_assist);
        assert!(!settings.rfd_multi_target_attacks);
        assert!(!settings.rfd_quick_shuriken_dodge);
        assert!(settings.quick_shuriken_dodge);
        for (runtime, value) in [
            (Runtime::Darkness, "Off"),
            (Runtime::Gaisen, "On"),
            (Runtime::Tenchu2, "On"),
        ] {
            let rows = rows_for(runtime, Page::Simulation, &settings, &debug, false);
            let dodge = rows
                .iter()
                .find(|r| r.item == Item::QuickShurikenDodge)
                .unwrap();
            assert_eq!(dodge.value, value);
        }
        assert!(!settings.rfd_independent_attacks);
        assert_eq!(settings.rfd_damage_escalation, Default::default());
        assert_eq!(game.detections(0), None);
        assert!(debug.armor && !debug.god_mode && !debug.click_teleport);
        assert_eq!(debug.speed, 100);
        assert_eq!(*game.state(), state);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn movesets_survive_retro_and_change_at_stage_load() -> Result<()> {
        use crate::settings::menu::{Page, rows_for};
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        let mut settings = Settings {
            retro: true,
            ..Default::default()
        };
        let mut debug = Debug::default();
        let mut tools = Practice::default();
        tools.reset(&mut game, &settings, &mut debug);
        for (slot, step, name) in [(0, -1, "Tesshu"), (1, 1, "Rikimaru")] {
            let item = Item::RfdMoveset(slot);
            assert!(Runtime::Darkness.unavailable(item).is_none());
            assert!(Runtime::Gaisen.unavailable(item).is_some());
            assert!(tools.change(&mut game, &mut settings, &mut debug, item, Some(step))?);
            assert!(
                rows_for(
                    Runtime::Darkness,
                    Page::PlayerModel,
                    &settings,
                    &debug,
                    true
                )
                .iter()
                .any(|row| row.item == item && row.value == name)
            );
        }
        let saved: Settings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert_eq!(saved.rendering().rfd_movesets, [3, 1]);
        assert!(gameplay::current_for(Runtime::Darkness, &settings, &debug).is_none());
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Ayame,
                stage: 0,
                ..Default::default()
            },
        )?;
        assert_eq!(game.state().players[0].model, 9);
        assert!(game.allows_extra(0, 26));
        tools.apply(&mut game, &mut settings, &mut debug, &gameplay::PRESETS[0]);
        assert_eq!(settings.rfd_movesets, [0; 2]);
        game.tick([Some(Pad::default()), None, None, None])?;
        assert_eq!(game.state().players[0].model, 9);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn saved_bamboo_gun_stays_with_tesshu() -> Result<()> {
        use tenchu_rfd::campaign::{Hero, Mission};
        let gun = EQUIPMENT.iter().position(|(id, _)| *id == 26).unwrap();
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut settings = Settings::default();
        settings.experiment.remember_items = true;
        settings.experiment.reduce_item_counts = false;
        for hero in [Hero::Tesshu, Hero::Ayame, Hero::Rikimaru, Hero::Tesshu] {
            let mut game = Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?;
            fixtures::enter_mission(
                &mut game,
                Mission {
                    hero,
                    stage: 3,
                    layout: 0,
                    difficulty: 1,
                },
            )?;
            let mut debug = Debug::default();
            let mut tools = Practice::default();
            tools.reset(&mut game, &settings, &mut debug);
            tools.sync(&mut game, &settings, &mut debug)?;
            if hero == Hero::Tesshu {
                assert!(debug.inventory.iter().any(|s| s.id == gun));
                if game.state().players[0].items[26] == 0 {
                    assert_eq!(settings.experiment.darkness_items().unwrap()[gun], None);
                    tools.change(
                        &mut game,
                        &mut settings,
                        &mut debug,
                        Item::Inventory(gun),
                        Some(1),
                    )?;
                }
                assert_eq!(game.state().players[0].items[26], 1);
            } else {
                assert!(!debug.inventory.iter().any(|s| s.id == gun));
                assert_eq!(game.state().players[0].items[26], 0);
                let counts = settings.experiment.darkness_items().unwrap();
                assert_eq!(counts[gun], Some(1));
                assert!(game.set_inventory(0, &counts).is_err());
                tools.change(
                    &mut game,
                    &mut settings,
                    &mut debug,
                    Item::Inventory(gun + 1),
                    Some(1),
                )?;
                assert_eq!(game.state().players[0].items[27], 1);
                tools.change(
                    &mut game,
                    &mut settings,
                    &mut debug,
                    Item::Inventory(gun + 1),
                    Some(-1),
                )?;
            }
        }
        Ok(())
    }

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

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn movement_panel_selects_native_gaits_without_changing_the_stick_packet() -> Result<()> {
        use crate::settings::menu::{Page, rows_for};
        use tenchu_rfd::campaign::{Hero, Mission};
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero: Hero::Ayame,
                stage: 1,
                layout: 0,
                difficulty: 1,
            },
        )?;
        let mut settings = Settings {
            retro: true,
            ..Default::default()
        };
        settings.walking.enabled = true;
        let mut debug = Debug::default();
        let mut practice = Practice::default();
        practice.reset(&mut game, &settings, &mut debug);
        let run = |game: &mut Game, buttons: u16, tilt: i16| -> Result<i32> {
            for _ in 0..16 {
                game.tick([
                    Some(Pad {
                        buttons,
                        left: [0, tilt],
                        ..Default::default()
                    }),
                    None,
                    None,
                    None,
                ])?;
            }
            let player = game.state().players[0];
            assert_eq!(player.stick_speed, 2);
            assert_eq!(player.action, 5);
            Ok(player.animation)
        };
        let sheath = settings.sheathing;
        for (item, step, value) in [
            (Item::Sheathing, 1, "On"),
            (Item::DoubleGuard, 1, "On"),
            (Item::UnarmedAttacks, 1, "On"),
            (Item::GuardDraw, 1, "On"),
            (Item::UnarmedGuard, 1, "Off"),
            (Item::SheathedSpeed, 4, "120%"),
            (Item::SheathedVisibility, -4, "80%"),
            (Item::SheathedDamage, 4, "200%"),
            (Item::StaySheathed, 1, "On"),
            (Item::SheathedOneHit, 1, "On"),
        ] {
            assert!(practice.change(&mut game, &mut settings, &mut debug, item, Some(step))?);
            let rows = rows_for(Runtime::Darkness, Page::Movement, &settings, &debug, false);
            assert_eq!(rows.iter().find(|r| r.item == item).unwrap().value, value);
        }
        assert_eq!(settings.sheathing, sheath);
        assert_eq!(
            gameplay::current_for(Runtime::Darkness, &settings, &debug),
            None
        );
        game.tick([
            Some(Pad {
                buttons: Pad::RIGHT_THUMB,
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
        assert!(game.weapon_stowed(0));
        assert!(practice.change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::ResetTweaks,
            Some(1)
        )?);
        assert!(!game.weapon_stowed(0));
        assert_eq!(settings.rfd_sheathing, Default::default());
        assert!(!settings.rfd_guard_draw && settings.rfd_unarmed_guard);
        assert_eq!(run(&mut game, 0, 21000)?, 6);
        let before = *game.state();
        assert!(practice.change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::AnalogWalking,
            Some(1)
        )?);
        assert_eq!(*game.state(), before);
        assert_eq!(
            gameplay::current_for(Runtime::Darkness, &settings, &debug),
            None
        );
        assert_eq!(run(&mut game, 0, 21000)?, 2);
        assert!(practice.change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::WalkThreshold,
            Some(-8)
        )?);
        let rows = rows_for(Runtime::Darkness, Page::Movement, &settings, &debug, false);
        for (item, value) in [(Item::AnalogWalking, "On"), (Item::WalkThreshold, "25%")] {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
            assert_eq!(rows.iter().find(|r| r.item == item).unwrap().value, value);
        }
        assert_eq!(run(&mut game, 0, 21000)?, 6);
        assert_eq!(run(&mut game, Pad::LEFT_THUMB, i16::MAX)?, 2);
        for item in [
            Item::CircleAction,
            Item::GuardControls,
            Item::BackSpecial,
            Item::CameraRelative,
            Item::AlignAim,
        ] {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
            assert!(practice.change(&mut game, &mut settings, &mut debug, item, Some(1))?);
        }
        let rows = rows_for(Runtime::Darkness, Page::Movement, &settings, &debug, false);
        for (item, value) in [
            (Item::CircleAction, "Crouch"),
            (Item::GuardControls, "On"),
            (Item::BackSpecial, "On"),
            (Item::CameraRelative, "On"),
            (Item::AlignAim, "Off"),
        ] {
            assert_eq!(
                rows.iter().find(|row| row.item == item).unwrap().value,
                value
            );
        }
        assert!(!settings.navigation.camera_relative && settings.navigation.align_aim);
        let check = |game: &mut Game, keys: u16| -> Result<u32> {
            game.tick([
                Some(Pad {
                    buttons: keys,
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
            Ok(game.state().players[0].buttons & 0xff00)
        };
        assert_eq!(check(&mut game, Pad::B)?, u32::from(Pad::LEFT_TRIGGER));
        assert_eq!(check(&mut game, Pad::BLACK)?, u32::from(Pad::B));
        assert_eq!(check(&mut game, Pad::LEFT_TRIGGER)?, u32::from(Pad::BLACK));
        for _ in 0..28 {
            check(&mut game, 0)?;
        }
        assert!(practice.change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::ResetTweaks,
            Some(1)
        )?);
        assert_eq!(run(&mut game, Pad::LEFT_THUMB, i16::MAX)?, 6);
        assert_eq!(settings.rfd_circle_action, Default::default());
        assert!(!settings.rfd_guard_controls && !settings.rfd_back_special);
        assert!(!settings.rfd_camera_relative && settings.rfd_align_aim);
        assert_eq!(settings.circle_action, Default::default());
        assert!(!settings.guard_controls && !settings.back_special);
        assert!(settings.walking.enabled);
        assert_eq!(settings.walking.threshold, 65);
        Ok(())
    }
    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn behavior_profiles_protect_scripted_guards_and_keep_an_individual_assignment() -> Result<()> {
        use crate::settings::menu::{Page, rows_for};
        use tenchu_core::ai::profiles::{Combat, Idle, Overrides};
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::story(&mut game, true, |_| Ok(()))?;
        let mut settings = Settings::default();
        let mut debug = Debug::default();
        let mut practice = Practice::default();
        practice.reset(&mut game, &settings, &mut debug);
        practice.sync(&mut game, &settings, &mut debug)?;
        let before = *game.state();
        let mut change = |game: &mut Game,
                          settings: &mut Settings,
                          debug: &mut Debug,
                          item,
                          delta|
         -> Result<()> {
            assert_eq!(Runtime::Darkness.unavailable(item), None);
            assert!(practice.change(game, settings, debug, item, delta)?);
            Ok(())
        };
        for item in [
            Item::BehaviorProfiles,
            Item::BehaviorShuriken,
            Item::BehaviorCombat,
            Item::BehaviorIdle,
            Item::BehaviorQuickTurns,
            Item::BehaviorSeed,
            Item::ReinforcementsPerCall,
            Item::RandomReinforcements,
            Item::WitnessedKillReinforcements,
        ] {
            change(&mut game, &mut settings, &mut debug, item, Some(1))?;
        }
        change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::ReinforcementLimit,
            Some(150),
        )?;
        assert_eq!(settings.reinforcement_call, Default::default());
        assert_eq!(settings.reinforcement_limit, 0);
        let rows = rows_for(
            Runtime::Darkness,
            Page::Simulation,
            &settings,
            &debug,
            false,
        );
        let display = |item| {
            rows.iter()
                .find(|row| row.item == item)
                .unwrap()
                .value
                .as_str()
        };
        assert_eq!(display(Item::ReinforcementsPerCall), "2");
        assert_eq!(display(Item::ReinforcementLimit), "128");
        assert_eq!(display(Item::RandomReinforcements), "On");
        assert_eq!(display(Item::WitnessedKillReinforcements), "On");
        assert_eq!(settings.behavior_profiles, Default::default());
        assert!(settings.rfd_behavior.enabled && settings.rfd_behavior.watchman_shuriken);
        let scripted = game.actors().iter().find(|a| a.id == 70).unwrap().slot;
        debug.selected_actor = scripted as usize + 2;
        assert!(
            change(
                &mut game,
                &mut settings,
                &mut debug,
                Item::ActorCombat,
                Some(1)
            )
            .is_err()
        );
        let guard = *game.actors().iter().find(|a| a.id == 23).unwrap();
        debug.selected_actor = guard.slot as usize + 2;
        let index = |role| Combat::ALL.iter().position(|p| *p == role).unwrap() as i32 + 1;
        change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::ActorCombat,
            Some(index(Combat::Watchman)),
        )?;
        change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::ActorIdle,
            Some(3),
        )?;
        let overrides = Overrides {
            combat: Some(Combat::Watchman),
            idle: Some(Idle::Lookout),
        };
        assert_eq!(
            game.guard_behavior(guard.slot),
            Some((overrides, Some(Combat::Watchman)))
        );
        let rows = rows_for(
            Runtime::Darkness,
            Page::EnemyBehavior,
            &settings,
            &debug,
            false,
        );
        assert_eq!(
            rows.iter()
                .find(|row| row.item == Item::ActorCombat)
                .unwrap()
                .value,
            Combat::Watchman.name()
        );
        change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::BehaviorProgression,
            Some(1),
        )?;
        assert_eq!(game.guard_behavior(guard.slot), Some((overrides, None)));
        change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::BehaviorProgression,
            None,
        )?;
        assert_eq!(*game.state(), before);
        let saved = serde_json::to_vec(&settings).unwrap();
        let mut settings: Settings = serde_json::from_slice(&saved).unwrap();
        assert!(settings.rfd_behavior.enabled);
        assert!(!settings.rfd_behavior.quick_turns);
        assert_eq!(settings.rfd_behavior.seed, 2);
        change(
            &mut game,
            &mut settings,
            &mut debug,
            Item::ResetTweaks,
            Some(1),
        )?;
        assert_eq!(
            game.guard_behavior(guard.slot),
            Some((Overrides::default(), None))
        );
        assert_eq!(settings.rfd_behavior, Default::default());
        assert_eq!(settings.rfd_reinforcement_call, Default::default());
        assert_eq!(settings.rfd_reinforcement_limit, 0);
        Ok(())
    }
}
