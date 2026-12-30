//! F1 edits the offline world. Network sessions run with empty practice
//! options and the normal inventory. A seeded run starts with its own bag.
use super::{Result, Session};
use crate::{
    debug::{Debug, InventorySlot},
    randomizer::Source,
    settings::{gameplay, menu::Item, overlay::Edit, runtime::Runtime},
};
use tenchu_assets::kurenai::{items::BASE, player::Hero};
use tenchu_kurenai::{
    character::Character,
    player::unlocked_abilities,
    practice::{Counts, SUPPLIES, allows},
    world::World,
};

fn units(world: &mut World) -> impl Iterator<Item = (Hero, &mut tenchu_kurenai::player::Player)> {
    std::iter::once((world.data.definition.hero, &mut world.player)).chain(
        world
            .partner
            .as_deref_mut()
            .map(|p| (p.data.definition.hero, &mut p.player)),
    )
}

fn players(world: &mut World) -> impl Iterator<Item = (Hero, &mut Character)> {
    units(world).map(|(hero, player)| (hero, &mut player.actor))
}

fn current<'a>(world: &'a mut World, debug: &Debug) -> Result<(Hero, &'a mut Character)> {
    players(world)
        .nth(debug.kurenai.player)
        .ok_or_else(|| "Select a local Kurenai player.".into())
}

fn equipment(world: &mut World, debug: &Debug, item: Item, delta: i32) -> Result<()> {
    let (hero, c) = current(world, debug)?;
    if c.action == 0x61 {
        return Err("Wait for the current item action to finish before editing the bag.".into());
    }
    let bag = &mut c.inventory;
    let mut counts = Counts::default();
    if let Item::Inventory(index) = item {
        let slot = debug
            .inventory
            .iter()
            .find(|slot| slot.id == index)
            .ok_or("Unknown Kurenai supply.")?;
        counts[index] = Some((i32::from(slot.count) + delta).clamp(0, 25) as u8);
    } else {
        let protected = bag
            .active()
            .iter()
            .filter(|slot| {
                !SUPPLIES
                    .iter()
                    .any(|&id| BASE + i16::from(id) == slot.item && allows(hero, id))
            })
            .count();
        let kit = [1, 3, 4, 5, 9, if hero == Hero::Rin { 16 } else { 19 }];
        let kit = &kit[..kit.len().min(bag.slots.len() - protected)];
        for (n, code) in counts.iter_mut().zip(SUPPLIES) {
            *n = Some(if item == Item::GiveItems && kit.contains(&code) {
                10
            } else {
                0
            });
        }
    }
    bag.edit_supplies(hero, &counts)
}

impl Session {
    fn refresh_equipment(&mut self) {
        let debug = &mut self.debug;
        debug.inventory.clear();
        debug.actor_behavior = None;
        debug.actor_combat = None;
        debug.bandages = None;
        debug.inventory_unlimited = false;
        let Some(world) = self.campaign.world_mut() else {
            return;
        };
        if let Some((overrides, combat)) = world.guard_behavior(debug.selected_actor) {
            debug.actor_behavior = Some(overrides);
            debug.actor_combat = combat;
        }
        debug.kurenai.coop = world.partner.is_some();
        if !debug.kurenai.coop {
            debug.kurenai.player = 0
        }
        let Ok((hero, c)) = current(world, debug) else {
            return;
        };
        debug.kurenai.hero = hero as usize;
        debug.bandages = c.wound.state().map(|s| s.bandages);
        let mask = unlocked_abilities(hero, 0x1fff);
        debug.kurenai.skills = c.abilities & mask == mask;
        debug.armor = c.status & 1 != 0;
        for (id, code) in SUPPLIES.into_iter().enumerate() {
            if allows(hero, code) {
                debug.inventory.push(InventorySlot {
                    id,
                    name: Source::Kurenai.item_names()[code as usize],
                    count: c.inventory.count(BASE + i16::from(code)),
                });
            }
        }
    }

    fn apply_practice(&mut self, restore_counts: bool) {
        let Some(world) = self.campaign.world_mut() else {
            return;
        };
        let debug = &self.debug;
        let saved = self.settings.experiment;
        world
            .mission
            .set_practice(gameplay::kurenai_options(&self.settings, debug));
        let bleeding = gameplay::kurenai_bleeding(&self.settings, debug);
        let seed = world.mission.episode as u32;
        for (hero, player) in units(world) {
            player
                .actor
                .wound
                .configure(bleeding, seed << 8 | hero as u32);
            let counts = saved
                .kurenai_items(hero)
                .filter(|_| !self.randomizer.active());
            if restore_counts
                && let Some(counts) = &counts
                && let Err(error) = player.restore_supplies(hero, counts)
            {
                self.notice = Some(error);
                player.actor.inventory.hold_supplies(None);
                continue;
            }
            player
                .actor
                .inventory
                .hold_supplies(counts.as_ref().filter(|_| !saved.reduce_item_counts));
        }
    }

    pub(super) fn restore_round_supplies(&mut self) {
        // Survival setup and Boss Practice retries install fresh bags on
        // the battle reset field, after the host has switched generations.
        if self.settings.experiment.remember_items
            && !self.randomizer.active()
            && self.campaign.world().is_some_and(|w| {
                w.round.is_some()
                    && w.mission
                        .game
                        .requests
                        .contains(&tenchu_kurenai::game::Request::ClearBattleEffects)
            })
        {
            self.apply_practice(true);
        }
    }

    pub(super) fn bandage_input(&mut self, held: [bool; 4]) {
        if let Some(world) = self.campaign.world_mut() {
            for ((_, c), pressed) in players(world).zip(held) {
                c.wound.input(pressed);
            }
        }
    }

    pub(super) fn sync_practice(&mut self, restored: bool) {
        if self.multiplayer.active() {
            return;
        }
        let generation = self.campaign.generation;
        let fresh = self.debug.kurenai.generation != Some(generation);
        if fresh || restored {
            self.recent = Default::default();
        }
        let unlocks =
            (restored && !self.randomizer.active()).then(|| self.campaign.skill_unlocks());
        if fresh || self.campaign.world().is_none() {
            self.end_shadow_preview();
        }
        let Some(world) = self.campaign.world_mut() else {
            self.debug.kurenai = Default::default();
            self.debug.bandages = None;
            self.debug.inventory.clear();
            self.debug.sight_percent = self.settings.sight_percent;
            return;
        };
        if fresh {
            let saved = self.settings.experiment;
            let debug = &mut self.debug;
            debug.kurenai = Default::default();
            debug.kurenai.generation = Some(generation);
            let seeded = self.randomizer.active();
            debug.kurenai.seeded = seeded;
            debug.god_mode = !seeded && saved.remember && saved.god_mode;
            debug.stealth = !seeded && saved.remember && saved.stealth;
            debug.sight_percent = if seeded {
                100
            } else {
                self.settings.sight_percent
            };
            debug.click_kill = false;
            debug.click_teleport = false;
            if !seeded {
                saved.restore_tools(debug);
            }
            for (i, (_, c)) in players(world).enumerate() {
                debug.kurenai.initial_armor[i] = c.status & 1 != 0;
                debug.kurenai.initial_skills[i] = c.abilities;
                if saved.remember && saved.armor && !restored && !seeded {
                    c.status |= 1;
                }
            }
        }
        // A state can switch leads or contain temporary F1 grants. Rebuild
        // Reset from the recorded campaign and the two original costumes.
        if let Some(unlocks) = unlocks {
            let reset = &mut self.debug.kurenai;
            reset.initial_armor = [
                world.mission.selection.current_costume == 2,
                world
                    .partner
                    .as_ref()
                    .is_some_and(|p| p.selection.current_costume == 2),
            ];
            for (slot, (hero, _)) in players(world).enumerate() {
                reset.initial_skills[slot] = unlocked_abilities(hero, unlocks[hero as usize]);
            }
        }
        // TutorialGame clears saved abilities after the selector has loaded.
        if world.tutorial.is_some() && world.mission.game.judgment != 0 {
            self.debug.kurenai.initial_skills.fill(0);
        }
        if fresh || restored {
            self.apply_practice(fresh && !restored);
        }
        if fresh || restored || self.panel.open {
            self.refresh_equipment();
        }
    }

    fn gameplay_preset(&mut self, index: usize) -> Result<()> {
        let preset = gameplay::PRESETS
            .get(index)
            .ok_or("Unknown gameplay preset.")?;
        if preset.practice && self.campaign.world().is_none() {
            return Err("Start a local mission to use the Practice preset.".into());
        }
        self.cancel_pick();
        let d = &mut self.debug;
        d.speed = 100;
        d.sight_percent = preset.sight;
        d.click_teleport = preset.practice;
        d.god_mode = preset.practice;
        d.stealth = preset.practice;
        if let Some(world) = self.campaign.world_mut() {
            for (slot, (_, c)) in players(world).enumerate() {
                c.status = (c.status & !1) | u16::from(d.kurenai.initial_armor[slot]);
            }
        }
        if d.kurenai.seeded {
            d.kurenai.keep_active = preset.active;
            d.kurenai.multi_target = false;
            d.kurenai.attack_assist = false;
            d.kurenai.independent_attacks = false;
            d.kurenai.quick_shuriken_dodge = false;
            d.kurenai.strict_corpse_sight = false;
            d.kurenai.damage_escalation = Default::default();
            d.kurenai.bleeding = Default::default();
            d.kurenai.walking = Default::default();
            d.kurenai.actions = Default::default();
            d.kurenai.behavior = Default::default();
            d.kurenai.reinforcement_call = Default::default();
            d.kurenai.reinforcement_limit = 0;
        } else {
            self.settings.keep_enemies_active = preset.active;
            self.settings.kurenai_multi_target_attacks = false;
            self.settings.kurenai_attack_assist = false;
            self.settings.kurenai_independent_attacks = false;
            self.settings.kurenai_quick_shuriken_dodge = false;
            self.settings.kurenai_strict_corpse_sight = false;
            self.settings.kurenai_damage_escalation = Default::default();
            self.settings.kurenai_bleeding = Default::default();
            self.settings.kurenai_walking = Default::default();
            self.settings.kurenai_actions = Default::default();
            self.settings.kurenai_behavior = Default::default();
            self.settings.kurenai_reinforcement_call = Default::default();
            self.settings.kurenai_reinforcement_limit = 0;
            self.settings.sight_percent = preset.sight;
            self.settings.cutscene_speed = preset.cutscene_speed(&self.settings);
            self.settings
                .experiment
                .capture(Runtime::Kurenai, d, Item::GameplayPreset, false);
            self.settings.experiment.armor = false;
        }
        self.apply_practice(false);
        self.refresh_equipment();
        if !self.randomizer.active() {
            self.save_settings()?;
        }
        Ok(())
    }

    pub(super) fn practice_edit(&mut self, edit: &Edit) -> Result<bool> {
        use Item::*;
        let (item, delta, reset) = match *edit {
            Edit::GameplayPreset(_) => (GameplayPreset, 0, false),
            Edit::Change(item, d) => (item, d, false),
            Edit::Reset(item) => (item, 0, true),
            _ => return Ok(false),
        };
        if !matches!(
            item,
            GameplayPreset
                | ResetTweaks
                | RememberExperiment
                | RememberItems
                | ReduceItemCounts
                | GodMode
                | Stealth
                | Armor
                | Inventory(_)
                | GiveItems
                | ClearItems
                | KurenaiPlayer
                | KurenaiHealth
                | KurenaiSkills
                | KeepEnemiesActive
                | AttackAssist
                | MultiTargetAttacks
                | IndependentAttacks
                | QuickShurikenDodge
                | StrictCorpseSight
                | AnalogWalking
                | WalkThreshold
                | CircleAction
                | GuardControls
                | BackSpecial
                | KurenaiRepeatJumps
                | AlignAim
                | StealthChoice
                | Sheathing
                | UnarmedAttacks
                | DoubleGuard
                | GuardDraw
                | UnarmedGuard
                | SheathedSpeed
                | SheathedVisibility
                | SheathedDamage
                | SheathedOneHit
                | StaySheathed
                | StayUnarmed
                | BehaviorProfiles
                | BehaviorCombat
                | BehaviorIdle
                | BehaviorQuickTurns
                | BehaviorShuriken
                | BehaviorProgression
                | BehaviorSeed
                | ReinforcementsPerCall
                | ReinforcementLimit
                | RandomReinforcements
                | WitnessedKillReinforcements
                | ActorCombat
                | ActorIdle
                | Bleeding
                | BleedingDetails
                | BleedChance
                | BleedSeconds
                | BleedDamage
                | BandageLoadout
                | Bandages
                | UseBandage
                | MedicineBleeding
                | DetectionDamage
                | DetectionDamageLimit
                | SightDistance
                | ClickTeleport
                | ClickKill
        ) {
            return Ok(false);
        }
        if self.multiplayer.active() {
            return Err("Practice controls are disabled in network rooms.".into());
        }
        self.sync_practice(false);
        self.refresh_equipment();
        if matches!(item, GameplayPreset | ResetTweaks) {
            let count = gameplay::PRESETS.len() as i32;
            let index = if let Edit::GameplayPreset(index) = *edit {
                index
            } else if reset || item == ResetTweaks {
                0
            } else {
                gameplay::current_for(Runtime::Kurenai, &self.settings, &self.debug)
                    .map_or(if delta < 0 { count - 1 } else { 0 }, |i| {
                        (i as i32 + delta).rem_euclid(count)
                    }) as usize
            };
            self.gameplay_preset(index)?;
            return Ok(true);
        }
        let previous = self.settings.experiment;
        let seeded = self.randomizer.active();
        if seeded && matches!(item, RememberExperiment | RememberItems | ReduceItemCounts) {
            return Err("End the seeded run before changing remembered practice settings.".into());
        }
        match item {
            RememberExperiment | RememberItems | ReduceItemCounts => {
                if reset {
                    item.reset_setting(&mut self.settings);
                } else {
                    item.change_setting(&mut self.settings, delta);
                }
            }
            QuickShurikenDodge | StrictCorpseSight => {
                let value = match (item, seeded) {
                    (QuickShurikenDodge, true) => &mut self.debug.kurenai.quick_shuriken_dodge,
                    (QuickShurikenDodge, false) => &mut self.settings.kurenai_quick_shuriken_dodge,
                    (_, true) => &mut self.debug.kurenai.strict_corpse_sight,
                    (_, false) => &mut self.settings.kurenai_strict_corpse_sight,
                };
                *value = !reset && !*value;
            }
            ReinforcementsPerCall
            | ReinforcementLimit
            | RandomReinforcements
            | WitnessedKillReinforcements => {
                let (call, limit) = if seeded {
                    let k = &mut self.debug.kurenai;
                    (&mut k.reinforcement_call, &mut k.reinforcement_limit)
                } else {
                    (
                        &mut self.settings.kurenai_reinforcement_call,
                        &mut self.settings.kurenai_reinforcement_limit,
                    )
                };
                item.change_reinforcements(
                    call,
                    limit,
                    tenchu_kurenai::enemy::REINFORCEMENT_LIMIT,
                    delta,
                    reset,
                );
            }
            BehaviorProfiles | BehaviorCombat | BehaviorShuriken | BehaviorIdle
            | BehaviorQuickTurns | BehaviorProgression | BehaviorSeed => {
                let behavior = if seeded {
                    &mut self.debug.kurenai.behavior
                } else {
                    &mut self.settings.kurenai_behavior
                };
                crate::settings::behavior::change(behavior, item, delta, reset);
            }
            ActorCombat | ActorIdle => {
                let mut overrides = self
                    .debug
                    .actor_behavior
                    .ok_or("Select a living patrol guard in a local mission.")?;
                crate::settings::behavior::change_actor(&mut overrides, item, delta, reset);
                self.campaign
                    .world_mut()
                    .ok_or("Start a local mission.")?
                    .set_guard_behavior(self.debug.selected_actor, overrides)?;
            }
            CircleAction | GuardControls | BackSpecial | KurenaiRepeatJumps | AlignAim
            | StealthChoice | Sheathing | UnarmedAttacks | DoubleGuard | GuardDraw
            | UnarmedGuard | SheathedSpeed | SheathedVisibility | SheathedDamage
            | SheathedOneHit | StaySheathed | StayUnarmed => {
                let actions = if seeded {
                    &mut self.debug.kurenai.actions
                } else {
                    &mut self.settings.kurenai_actions
                };
                match item {
                    CircleAction => {
                        actions.circle = if reset {
                            Default::default()
                        } else {
                            actions.circle.cycle(delta)
                        }
                    }
                    GuardControls => actions.r1_guard = !reset && !actions.r1_guard,
                    BackSpecial => actions.back_special = !reset && !actions.back_special,
                    KurenaiRepeatJumps => actions.repeat_jumps = !reset && !actions.repeat_jumps,
                    AlignAim => actions.align_aim = !reset && !actions.align_aim,
                    StealthChoice => {
                        use tenchu_kurenai::practice::StealthStyle::*;
                        actions.stealth_style = if reset {
                            Approach
                        } else {
                            crate::settings::edit::cycle(
                                actions.stealth_style,
                                &[Approach, Front, Back, Right, Left, FromAbove, Uneven],
                                delta,
                            )
                        };
                    }
                    GuardDraw => {
                        actions.sheathing.guard_draw = !reset && !actions.sheathing.guard_draw
                    }
                    UnarmedGuard => {
                        actions.sheathing.unarmed_guard = reset || !actions.sheathing.unarmed_guard
                    }
                    _ => item.change_sheathing(&mut actions.sheathing.controls, delta, reset),
                }
            }
            AnalogWalking | WalkThreshold => {
                let walking = if seeded {
                    &mut self.debug.kurenai.walking
                } else {
                    &mut self.settings.kurenai_walking
                };
                item.change_walking(walking, delta, reset);
            }
            Bleeding | MedicineBleeding | BleedChance | BleedSeconds | BleedDamage
            | BandageLoadout => {
                let options = if seeded {
                    &mut self.debug.kurenai.bleeding
                } else {
                    &mut self.settings.kurenai_bleeding
                };
                item.change_bleeding(options, delta, reset);
            }
            BleedingDetails => {
                self.settings.bleeding_details = !reset && !self.settings.bleeding_details;
                self.save_settings()?;
            }
            DetectionDamage | DetectionDamageLimit => {
                let options = if seeded {
                    &mut self.debug.kurenai.damage_escalation
                } else {
                    &mut self.settings.kurenai_damage_escalation
                };
                item.change_escalation(options, delta, reset);
            }
            IndependentAttacks if seeded => {
                self.debug.kurenai.independent_attacks =
                    !reset && !self.debug.kurenai.independent_attacks;
            }
            IndependentAttacks => {
                self.settings.kurenai_independent_attacks =
                    !reset && !self.settings.kurenai_independent_attacks;
            }
            AttackAssist if seeded => {
                self.debug.kurenai.attack_assist = !reset && !self.debug.kurenai.attack_assist;
            }
            AttackAssist => {
                self.settings.kurenai_attack_assist =
                    !reset && !self.settings.kurenai_attack_assist;
            }
            MultiTargetAttacks if seeded => {
                self.debug.kurenai.multi_target = !reset && !self.debug.kurenai.multi_target;
            }
            MultiTargetAttacks => {
                self.settings.kurenai_multi_target_attacks =
                    !reset && !self.settings.kurenai_multi_target_attacks;
            }
            KeepEnemiesActive if seeded => {
                self.debug.kurenai.keep_active = !reset && !self.debug.kurenai.keep_active;
            }
            KeepEnemiesActive => {
                self.settings.keep_enemies_active = !reset && !self.settings.keep_enemies_active
            }
            SightDistance => {
                self.debug.sight_percent = if reset {
                    100
                } else {
                    (i32::from(self.debug.sight_percent) + delta * 25).clamp(0, 400) as u16
                };
                if !seeded {
                    self.settings.sight_percent = self.debug.sight_percent;
                }
            }
            ClickTeleport | ClickKill => {
                if reset {
                    self.cancel_pick();
                } else {
                    self.arm_pick(item)?;
                }
            }
            GodMode => self.debug.god_mode = !reset && !self.debug.god_mode,
            Stealth => self.debug.stealth = !reset && !self.debug.stealth,
            _ => {
                let world = self
                    .campaign
                    .world_mut()
                    .ok_or("Start a local mission to edit the player.")?;
                let player = self.debug.kurenai.player;
                match item {
                    KurenaiPlayer => {
                        self.debug.kurenai.player =
                            usize::from(!reset && self.debug.kurenai.coop && player == 0)
                    }
                    Bandages | UseBandage => {
                        let (_, c) = current(world, &self.debug)?;
                        if item == Bandages {
                            let current =
                                self.debug.bandages.ok_or("Enable Player bleeding first.")?;
                            let count = if reset {
                                gameplay::kurenai_bleeding(&self.settings, &self.debug).bandages
                            } else {
                                (i32::from(current) + delta).clamp(0, 99) as u16
                            };
                            c.wound.set_bandages(count)?;
                        } else if !reset {
                            c.wound.request_bandage()?;
                        }
                    }
                    KurenaiHealth => {
                        if !reset {
                            world.refill_health(player)?;
                        }
                    }
                    KurenaiSkills => {
                        let (hero, c) = current(world, &self.debug)?;
                        c.abilities = if reset || self.debug.kurenai.skills {
                            self.debug.kurenai.initial_skills[player]
                        } else {
                            unlocked_abilities(hero, 0x1fff)
                        };
                    }
                    Armor => {
                        let (_, c) = current(world, &self.debug)?;
                        let enabled = if reset {
                            self.debug.kurenai.initial_armor[player]
                        } else {
                            !self.debug.armor
                        };
                        c.status = (c.status & !1) | u16::from(enabled);
                    }
                    Inventory(_) | GiveItems | ClearItems => {
                        if !reset {
                            equipment(world, &self.debug, item, delta)?;
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
        // Capture the edited bag before reapplying any held supply counts.
        self.refresh_equipment();
        if !seeded {
            self.settings
                .experiment
                .capture(Runtime::Kurenai, &mut self.debug, item, reset);
        }
        let saved = self.settings.experiment;
        let restore = matches!(item, RememberItems | ReduceItemCounts)
            && saved.remember_items
            && !saved.reduce_item_counts;
        self.apply_practice(restore);
        if restore
            || matches!(
                item,
                Bleeding
                    | BehaviorProfiles
                    | BehaviorCombat
                    | BehaviorProgression
                    | BehaviorSeed
                    | ActorCombat
                    | ActorIdle
            )
        {
            self.refresh_equipment();
        }
        if !seeded
            && (previous != saved
                || matches!(
                    item,
                    KeepEnemiesActive
                        | SightDistance
                        | MultiTargetAttacks
                        | IndependentAttacks
                        | QuickShurikenDodge
                        | StrictCorpseSight
                        | DetectionDamage
                        | DetectionDamageLimit
                        | AnalogWalking
                        | WalkThreshold
                        | CircleAction
                        | GuardControls
                        | BackSpecial
                        | KurenaiRepeatJumps
                        | AlignAim
                        | StealthChoice
                        | Sheathing
                        | UnarmedAttacks
                        | DoubleGuard
                        | GuardDraw
                        | UnarmedGuard
                        | SheathedSpeed
                        | SheathedVisibility
                        | SheathedDamage
                        | SheathedOneHit
                        | StaySheathed
                        | StayUnarmed
                        | BehaviorProfiles
                        | BehaviorCombat
                        | BehaviorShuriken
                        | BehaviorIdle
                        | BehaviorQuickTurns
                        | BehaviorProgression
                        | BehaviorSeed
                        | ReinforcementsPerCall
                        | ReinforcementLimit
                        | RandomReinforcements
                        | WitnessedKillReinforcements
                        | Bleeding
                        | MedicineBleeding
                        | BleedChance
                        | BleedSeconds
                        | BleedDamage
                        | BandageLoadout
                        | AttackAssist
                ))
        {
            self.save_settings()?;
        }
        Ok(true)
    }
}

#[cfg(test)]
#[path = "practice_tests.rs"]
mod tests;
