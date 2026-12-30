use super::super::{Campaign, Disc, Players, Settings, Storage, Store};
use super::*;
use crate::{
    rewind::Recorder,
    settings::menu::{Page, rows_for},
};
use tenchu_kurenai::{enemy::Noise, mission::GameMode, practice::Options};

fn campaign(coop: bool) -> Result<Campaign> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
    Campaign::open(disc, Storage::volatile(), Some((0, 0)), coop)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_practice_bags_and_switches() -> Result<()> {
    use Item::*;
    let root = std::env::temp_dir().join(format!("tenchu-krn-practice-{}", std::process::id()));
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let mut s = Session::with_campaign(
        campaign(true)?,
        Settings::default(),
        Store {
            path: root.join("settings.json"),
        },
        Players::Keyboard,
        None,
        crate::settings::library::Manager::new(root.join("presets.json")),
    );
    s.sync_practice(false);
    let change = |s: &mut Session, item, step| -> Result<()> {
        assert!(s.practice_edit(&Edit::Change(item, step))?);
        Ok(())
    };
    assert!(Runtime::Kurenai.pages().contains(&Page::Bleeding));
    let wounds = rows_for(
        Runtime::Kurenai,
        Page::Bleeding,
        &s.settings,
        &s.debug,
        false,
    );
    assert!(wounds.iter().any(|r| r.item == UseBandage));
    change(&mut s, Bleeding, 1)?;
    change(&mut s, BleedChance, 15)?;
    change(&mut s, BleedDamage, 2)?;
    change(&mut s, BandageLoadout, 1)?;
    let opts = s.store.load()?;
    assert!(opts.kurenai_bleeding.enabled);
    assert_eq!(
        (opts.kurenai_bleeding.chance, opts.kurenai_bleeding.damage),
        (100, 3)
    );
    assert!(!opts.bleeding.enabled && !opts.rfd_bleeding.enabled);
    assert_eq!(s.debug.bandages, Some(3));
    change(&mut s, KurenaiPlayer, 1)?;
    change(&mut s, Bandages, -1)?;
    assert_eq!(s.debug.bandages, Some(2));
    assert!(s.practice_edit(&Edit::Change(UseBandage, 1)).is_err());
    change(&mut s, KurenaiPlayer, 1)?;
    assert_eq!(s.debug.bandages, Some(3));
    s.practice_edit(&Edit::Reset(Bleeding))?;
    assert_eq!(s.debug.bandages, None);
    assert!(Runtime::Kurenai.pages().contains(&Page::Experiment));
    let rows = rows_for(
        Runtime::Kurenai,
        Page::Experiment,
        &s.settings,
        &s.debug,
        false,
    );
    assert!(rows.iter().any(|r| r.item == KurenaiPlayer));
    let w = s.campaign.world_mut().unwrap();
    assert_eq!(w.mission.practice, Options::default());
    assert!(w.partner.is_some());
    let mut heroes = Vec::new();
    for (hero, c) in players(w) {
        heroes.push(hero);
        c.life = 15.;
    }
    assert!(
        rows_for(
            Runtime::Kurenai,
            Page::Simulation,
            &s.settings,
            &s.debug,
            false
        )
        .iter()
        .any(|r| r.item == MultiTargetAttacks)
    );
    assert!(Runtime::Kurenai.pages().contains(&Page::Movement));
    change(&mut s, AnalogWalking, 1)?;
    change(&mut s, WalkThreshold, -2)?;
    for item in [
        CircleAction,
        GuardControls,
        BackSpecial,
        KurenaiRepeatJumps,
        AlignAim,
        StealthChoice,
    ] {
        change(&mut s, item, 1)?;
    }
    for item in [
        Sheathing,
        UnarmedAttacks,
        DoubleGuard,
        GuardDraw,
        UnarmedGuard,
        StaySheathed,
        StayUnarmed,
        SheathedOneHit,
    ] {
        change(&mut s, item, 1)?;
    }
    change(&mut s, SheathedSpeed, 1)?;
    change(&mut s, SheathedVisibility, -1)?;
    change(&mut s, SheathedDamage, 2)?;
    let saved = s.store.load()?;
    let stance = saved.kurenai_actions.sheathing;
    assert!(stance.guard_draw && !stance.unarmed_guard);
    let stow = stance.controls;
    assert!(stow.unarmed);
    assert!(
        stow.enabled
            && stow.double_guard
            && stow.stay_unarmed
            && stow.stay_sheathed
            && stow.one_hit
    );
    assert!(stow.speed > 100 && stow.visibility < 100 && stow.damage > 100);
    assert_eq!(saved.kurenai_walking.threshold, 55);
    assert_eq!(
        saved.kurenai_actions.circle,
        tenchu_core::input::CircleAction::Crouch
    );
    assert!(saved.kurenai_actions.r1_guard && saved.kurenai_actions.back_special);
    assert!(saved.kurenai_actions.align_aim);
    assert!(saved.kurenai_actions.repeat_jumps);
    assert!(
        s.campaign
            .world()
            .unwrap()
            .mission
            .practice
            .actions
            .repeat_jumps
    );
    assert_eq!(
        saved.kurenai_actions.stealth_style,
        tenchu_kurenai::practice::StealthStyle::Front
    );
    assert_eq!(saved.stealth_choice, Default::default());
    assert_eq!(saved.circle_action, Default::default());
    assert_eq!(saved.rfd_circle_action, Default::default());
    assert!(!saved.rfd_back_special && !saved.back_special);
    let movement = rows_for(Runtime::Kurenai, Page::Movement, &saved, &s.debug, false);
    for (item, value) in [
        (CircleAction, "Crouch"),
        (GuardControls, "On"),
        (BackSpecial, "On"),
        (KurenaiRepeatJumps, "On"),
        (AlignAim, "On"),
        (StealthChoice, "Front"),
        (Sheathing, "On"),
        (UnarmedAttacks, "On"),
        (DoubleGuard, "On"),
        (UnarmedGuard, "Off"),
    ] {
        assert!(
            movement
                .iter()
                .any(|row| row.item == item && row.value == value)
        );
    }
    assert!(!saved.walking.enabled && !saved.rfd_walking.enabled);
    for item in [
        GodMode,
        Stealth,
        KeepEnemiesActive,
        MultiTargetAttacks,
        AttackAssist,
        IndependentAttacks,
        StrictCorpseSight,
        QuickShurikenDodge,
        RememberExperiment,
    ] {
        change(&mut s, item, 1)?;
    }
    change(&mut s, DetectionDamage, 3)?;
    change(&mut s, DetectionDamageLimit, -1)?;
    change(&mut s, SightDistance, -2)?;
    let w = s.campaign.world_mut().unwrap();
    assert_eq!(
        w.mission.practice,
        Options {
            god_mode: true,
            stealth: true,
            keep_active: true,
            multi_target: true,
            attack_assist: true,
            walk_threshold: Some(55),
            actions: saved.kurenai_actions,
            behavior: Default::default(),
            reinforcement_call: Default::default(),
            reinforcement_limit: 0,
            independent_attacks: true,
            quick_shuriken_dodge: true,
            strict_corpse_sight: true,
            damage_escalation: tenchu_core::ai::escalation::Settings {
                increment: 30,
                maximum: 75
            },
            sight_percent: 50
        }
    );
    let other = &mut w.partner.as_deref_mut().unwrap().player.actor;
    assert!(!w.mission.lose_life(other, 200., None, 0, &mut || 0));
    assert_eq!(other.life, 15.);
    let settings = s.store.load()?;
    assert_eq!(
        settings.kurenai_damage_escalation,
        w.mission.practice.damage_escalation
    );
    assert!(!settings.damage_escalation.enabled() && !settings.rfd_damage_escalation.enabled());
    s.practice_edit(&Edit::Reset(DetectionDamage))?;
    s.practice_edit(&Edit::Reset(DetectionDamageLimit))?;
    assert_eq!(
        s.store.load()?.kurenai_damage_escalation,
        Default::default()
    );
    assert!(settings.kurenai_strict_corpse_sight && settings.kurenai_quick_shuriken_dodge);
    assert!(!settings.strict_corpse_sight && !settings.rfd_strict_corpse_sight);
    assert!(!settings.quick_shuriken_dodge && !settings.rfd_quick_shuriken_dodge);
    s.practice_edit(&Edit::Reset(QuickShurikenDodge))?;
    s.practice_edit(&Edit::Reset(StrictCorpseSight))?;
    assert!(settings.kurenai_independent_attacks);
    assert!(!settings.independent_attacks && !settings.rfd_independent_attacks);
    s.practice_edit(&Edit::Reset(IndependentAttacks))?;
    assert!(
        !s.campaign
            .world()
            .unwrap()
            .mission
            .practice
            .independent_attacks
    );
    assert!(settings.kurenai_attack_assist);
    assert!(!settings.attack_assist && !settings.rfd_attack_assist);
    s.practice_edit(&Edit::Reset(AttackAssist))?;
    assert!(!s.campaign.world().unwrap().mission.practice.attack_assist);
    assert!(settings.kurenai_multi_target_attacks);
    assert!(!settings.multi_target_attacks && !settings.rfd_multi_target_attacks);
    s.practice_edit(&Edit::Reset(MultiTargetAttacks))?;
    assert!(!s.campaign.world().unwrap().mission.practice.multi_target);
    assert!(!s.store.load()?.kurenai_multi_target_attacks);
    change(&mut s, Armor, 1)?;
    assert_ne!(s.campaign.world().unwrap().player.actor.status & 1, 0);
    s.practice_edit(&Edit::Reset(Armor))?;
    assert_eq!(s.campaign.world().unwrap().player.actor.status & 1, 0);
    let actor = &mut s.campaign.world_mut().unwrap().player.actor;
    let action = actor.action;
    actor.action = 0x61;
    assert!(s.practice_edit(&Edit::Change(GiveItems, 1)).is_err());
    s.campaign.world_mut().unwrap().player.actor.action = action;
    for (slot, delta) in [4, -3].into_iter().enumerate() {
        if slot == 1 {
            change(&mut s, KurenaiPlayer, 1)?;
        }
        for item in [KurenaiHealth, KurenaiSkills, GiveItems] {
            change(&mut s, item, 1)?;
        }
        change(&mut s, Inventory(0), delta)?;
        let w = s.campaign.world_mut().unwrap();
        let (hero, c) = current(w, &s.debug)?;
        assert_eq!(hero, heroes[slot]);
        assert_eq!(c.life, c.maximum_life);
        assert_eq!(c.abilities, unlocked_abilities(hero, 0x1fff));
        assert_eq!(c.inventory.active().len(), 7);
        assert_eq!(c.inventory.count(10000), 1);
        assert_eq!(c.inventory.count(10001), [14, 7][slot]);
        assert_eq!(
            c.inventory
                .count(if hero == Hero::Rin { 10016 } else { 10019 }),
            10
        );
    }
    change(&mut s, RememberItems, 1)?;
    change(&mut s, ReduceItemCounts, 1)?;
    change(&mut s, ClickKill, 1)?;
    let preferences = s.store.load()?;
    assert_eq!(preferences.experiment, s.settings.experiment);
    assert!(preferences.experiment.click_kill);
    s.campaign.retry()?;
    s.sync_practice(false);
    assert!(s.debug.god_mode && s.debug.stealth && s.debug.click_kill);
    let w = s.campaign.world_mut().unwrap();
    for (slot, (_, c)) in players(w).enumerate() {
        assert!(c.inventory.scatter(10001));
        assert_eq!(c.inventory.count(10001), [14, 7][slot]);
        assert_eq!(c.abilities, s.debug.kurenai.initial_skills[slot]);
    }
    let state = s
        .campaign
        .checkpoint(&s.pads, &s.settings, &mut Recorder::default())?;
    s.campaign.restore(state.decode()?, false, false)?;
    s.sync_practice(true);
    let bag = &mut s.campaign.world_mut().unwrap().player.actor.inventory;
    assert!(bag.scatter(10001));
    assert_eq!(bag.count(10001), 14);
    change(&mut s, ReduceItemCounts, 1)?;
    let bag = &mut s.campaign.world_mut().unwrap().player.actor.inventory;
    assert!(bag.scatter(10001));
    assert_eq!(bag.count(10001), 13);
    change(&mut s, ClearItems, 1)?;
    assert_eq!(
        s.campaign
            .world()
            .unwrap()
            .player
            .actor
            .inventory
            .active()
            .len(),
        1
    );
    change(&mut s, RememberItems, 1)?;
    assert!(preferences.experiment.kurenai_items(heroes[0]).is_some());
    assert!(s.settings.experiment.kurenai_items(heroes[0]).is_none());
    let mut request = s.campaign.quick_request();
    request.mode = GameMode::AllMissions;
    let mut room = s.campaign.for_network(request, Default::default())?;
    let w = room.world_mut().unwrap();
    assert_eq!(w.mission.practice, Options::default());
    for (_, c) in players(w) {
        assert_eq!(c.inventory.active().len(), 1);
    }
    // A remembered switch must neither disable the equipped outfit
    // nor copy its protection to other characters on retry.
    assert!(s.settings.experiment.remember && !s.settings.experiment.armor);
    let mut costumes = [None; 2];
    costumes[request.hero as usize] = Some(2);
    s.campaign.launch_with_costumes(request, true, costumes)?;
    s.sync_practice(false);
    assert_eq!(s.debug.kurenai.initial_armor, [true, false]);
    assert!(s.debug.armor);
    change(&mut s, GodMode, 1)?;
    assert!(!s.store.load()?.experiment.armor);
    change(&mut s, Armor, 1)?;
    assert!(!s.debug.armor);
    s.practice_edit(&Edit::Reset(Armor))?;
    assert!(s.debug.armor);
    s.campaign.retry()?;
    s.sync_practice(false);
    let w = s.campaign.world_mut().unwrap();
    assert_eq!(w.player.actor.status & 1, 1);
    assert_eq!(w.partner.as_ref().unwrap().player.actor.status & 1, 0);
    let bag = w.player.actor.inventory.active().len();
    s.settings.fast_preset_cutscenes = true;
    change(&mut s, DetectionDamage, 1)?;
    change(&mut s, StrictCorpseSight, 1)?;
    change(&mut s, QuickShurikenDodge, 1)?;
    change(&mut s, IndependentAttacks, 1)?;
    change(&mut s, MultiTargetAttacks, 1)?;
    change(&mut s, Armor, 1)?;
    for index in [2, 3, 4, 0, 1] {
        let edit = Edit::GameplayPreset(index);
        assert_eq!(Runtime::Kurenai.unavailable_edit(&edit), None);
        assert!(s.practice_edit(&edit)?);
        assert_eq!(
            gameplay::current_for(Runtime::Kurenai, &s.settings, &s.debug),
            Some(index)
        );
        let w = s.campaign.world().unwrap();
        assert_eq!(w.player.actor.status & 1, 1);
        assert_eq!(w.partner.as_ref().unwrap().player.actor.status & 1, 0);
        assert_eq!(w.player.actor.inventory.active().len(), bag);
        assert_eq!(w.mission.practice.god_mode, index == 4);
        assert_eq!(w.mission.practice.stealth, index == 4);
        assert_eq!(s.debug.click_teleport, index == 4);
        assert_eq!(
            s.settings.cutscene_speed,
            if matches!(index, 1..=3) { 4 } else { 1 }
        );
        assert_eq!(
            w.mission.practice.sight_percent,
            [100, 100, 125, 75, 100][index]
        );
    }
    change(&mut s, GameplayPreset, -1)?;
    assert_eq!(
        s.campaign.world().unwrap().mission.practice,
        Options::default()
    );
    s.practice_edit(&Edit::GameplayPreset(4))?;
    change(&mut s, ResetTweaks, 1)?;
    assert_eq!(
        s.campaign.world().unwrap().mission.practice,
        Options::default()
    );
    let settings = s.store.load()?;
    assert!(!settings.experiment.click_teleport && !settings.experiment.god_mode);
    assert!(settings.experiment.remember && !settings.experiment.armor);
    std::fs::remove_dir_all(root).map_err(|e| e.to_string())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_practice_guard_perception() -> Result<()> {
    let mut game = campaign(false)?;
    let mut pads = super::super::Pads::default();
    for _ in 0..16 {
        game.tick(&mut pads.ports, &mut || 0)?;
    }
    let w = game.world_mut().unwrap();
    let id = (0..w.roster.slot_count())
        .find(|&i| {
            w.roster
                .get(i)
                .is_some_and(|e| (1000..5000).contains(&e.unit.actor.category))
        })
        .ok_or("No Kurenai patrol")?;
    let guard = w.roster.get_mut(id).unwrap();
    let t = &w.player;
    let m = &mut w.mission;
    let visible = |e: &mut tenchu_kurenai::enemy::Enemy, m: &tenchu_kurenai::mission::Mission| {
        e.sees_player(&w.data, &w.stage, m, t)
    };
    m.master.precaution = 17;
    m.game.fade.alpha = 0.;
    guard.unit.actor.stage_position = t.actor.stage_position + glam::Vec3::Z * 50.;
    m.master.noises[0] = Noise {
        kind: 1,
        position: t.actor.stage_position,
        range_squared: 1000000.,
        frames: 5,
    };
    assert!(visible(guard, m));
    assert!(guard.noise(m).is_some());
    m.practice.sight_percent = 0;
    assert!(!visible(guard, m));
    assert!(guard.noise(m).is_some());
    m.practice.sight_percent = 100;
    m.practice.stealth = true;
    assert!(!visible(guard, m));
    assert!(guard.noise(m).is_none());
    m.game.cutscene_status = 4;
    assert!(visible(guard, m));
    m.practice.keep_active = true;
    guard.state.sleep = true;
    assert!(!guard.begin_tick(&w.data, &w.stage, m, &t.actor));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_practice_guard_roles() -> Result<()> {
    use crate::window::rewind::native::Target;
    use Item::*;
    use tenchu_core::ai::profiles::{Combat, Idle};
    let root = std::env::temp_dir().join(format!("tenchu-krn-roles-{}", std::process::id()));
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let mut s = Session::with_campaign(
        campaign(true)?,
        Settings::default(),
        Store {
            path: root.join("settings.json"),
        },
        Players::Keyboard,
        None,
        crate::settings::library::Manager::new(root.join("presets.json")),
    );
    for _ in 0..16 {
        s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    }
    s.sync_practice(false);
    let change = |s: &mut Session, item, delta| -> Result<()> {
        assert!(s.practice_edit(&Edit::Change(item, delta))?);
        Ok(())
    };
    assert!(Runtime::Kurenai.pages().contains(&Page::EnemyBehavior));
    let rows = rows_for(
        Runtime::Kurenai,
        Page::EnemyBehavior,
        &s.settings,
        &s.debug,
        false,
    );
    assert!(rows.iter().any(|r| r.item == BehaviorSeed));
    assert!(rows.iter().all(|r| r.item != EnemyExecutions));
    s.debug.selected_actor = 0;
    assert!(s.practice_edit(&Edit::Change(ActorCombat, 1)).is_err());
    let w = s.campaign.world_mut().unwrap();
    let id = (0..w.roster.slot_count())
        .map(|slot| slot + 0x100)
        .find(|&id| w.guard_behavior(id).is_some())
        .ok_or("No ordinary guard")?;
    let placement = w.roster.get(id - 0x100).unwrap().state.placement;
    let extra = w.spawn_actor(
        placement,
        w.player.actor.position - glam::Vec3::Z * 180.,
        0,
        &mut || 7,
    )?;
    assert!(w.guard_behavior(extra).is_none());
    s.debug.selected_actor = id;
    for item in [
        BehaviorProfiles,
        BehaviorSeed,
        ReinforcementsPerCall,
        RandomReinforcements,
        WitnessedKillReinforcements,
        BehaviorShuriken,
        BehaviorIdle,
        BehaviorQuickTurns,
    ] {
        change(&mut s, item, 1)?;
    }
    change(&mut s, ReinforcementLimit, 1000)?;
    let saved = s.store.load()?;
    assert_eq!(saved.kurenai_reinforcement_call.count, 2);
    assert!(
        saved.kurenai_reinforcement_call.random && saved.kurenai_reinforcement_call.witnessed_kills
    );
    assert_eq!(saved.kurenai_reinforcement_limit, 127);
    let simulation = rows_for(Runtime::Kurenai, Page::Simulation, &saved, &s.debug, false);
    for (item, value) in [
        (ReinforcementsPerCall, "2"),
        (RandomReinforcements, "On"),
        (WitnessedKillReinforcements, "On"),
        (ReinforcementLimit, "127"),
    ] {
        assert!(
            simulation
                .iter()
                .any(|row| row.item == item && row.value == value),
            "Expected a reinforcement control with value {value}"
        );
    }
    assert_eq!(saved.rfd_reinforcement_call, Default::default());
    assert_eq!(saved.reinforcement_call, Default::default());
    let opts = s.campaign.world().unwrap().mission.practice;
    assert_eq!(opts.reinforcement_call, saved.kurenai_reinforcement_call);
    assert_eq!(opts.reinforcement_limit, saved.kurenai_reinforcement_limit);
    assert!(saved.kurenai_behavior.enabled && saved.kurenai_behavior.watchman_shuriken);
    assert_eq!(saved.kurenai_behavior.seed, 2);
    assert_eq!(saved.kurenai_behavior.idle, Idle::Patrol);
    assert!(!saved.kurenai_behavior.quick_turns);
    assert_eq!(saved.rfd_behavior, Default::default());
    assert_eq!(saved.behavior_profiles, Default::default());
    assert!(gameplay::current_for(Runtime::Kurenai, &saved, &s.debug).is_none());
    change(&mut s, ActorCombat, 3)?;
    change(&mut s, ActorIdle, 3)?;
    let expected = s.debug.actor_behavior.unwrap();
    assert_eq!(expected.combat, Some(Combat::Reckless));
    assert_eq!(expected.idle, Some(Idle::Lookout));
    assert_eq!(s.debug.actor_combat, Some(Combat::Reckless));
    change(&mut s, BehaviorProgression, 1)?;
    assert_eq!(s.debug.actor_combat, None);
    s.practice_edit(&Edit::Reset(BehaviorProgression))?;
    let snapshot = s
        .campaign
        .checkpoint(&s.pads, &s.settings, &mut Recorder::default())?;
    s.practice_edit(&Edit::Reset(ActorCombat))?;
    s.practice_edit(&Edit::Reset(ActorIdle))?;
    assert_eq!(s.debug.actor_behavior, Some(Default::default()));
    s.restore_frame(&snapshot, false, false)?;
    assert_eq!(
        s.campaign.world().unwrap().guard_behavior(id),
        Some((expected, Some(Combat::Reckless)))
    );
    s.campaign.retry()?;
    for _ in 0..16 {
        s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    }
    s.sync_practice(false);
    assert_eq!(
        s.campaign.world().unwrap().guard_behavior(id).unwrap().0,
        Default::default()
    );
    s.practice_edit(&Edit::GameplayPreset(0))?;
    let restored = s.store.load()?;
    assert_eq!(restored.kurenai_behavior, Default::default());
    assert_eq!(restored.kurenai_reinforcement_call, Default::default());
    assert_eq!(restored.kurenai_reinforcement_limit, 0);
    std::fs::remove_dir_all(root).map_err(|e| e.to_string())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_wait_after_death() -> Result<()> {
    use tenchu_kurenai::{
        game::Screen,
        input::{CROSS, Pad},
    };
    let root = std::env::temp_dir().join(format!("tenchu-krn-death-{}", std::process::id()));
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    for easy in [true, false] {
        let mut s = Session::with_campaign(
            campaign(!easy)?,
            Settings::default(),
            Store {
                path: root.join("settings.json"),
            },
            Players::Keyboard,
            None,
            crate::settings::library::Manager::new(root.join("presets.json")),
        );
        s.sync_practice(false);
        s.edit(Edit::Change(Item::LiveDeathScene, 1));
        s.practice_edit(&Edit::Change(Item::MultiTargetAttacks, 1))?;
        assert!(s.settings.wait_after_death && s.settings.live_death_scene);
        let tick = |s: &mut Session, buttons| -> Result<()> {
            s.pads.ports[0].update(Pad {
                buttons,
                ..Default::default()
            });
            s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
            s.death_tick();
            Ok(())
        };
        for _ in 0..12 {
            tick(&mut s, 0)?;
        }
        let w = s.campaign.world_mut().unwrap();
        w.mission.difficulty = if easy { 0 } else { 1 };
        let victim = if let Some(p) = w.partner.as_mut() {
            &mut p.player
        } else {
            &mut w.player
        };
        victim.actor.life = 0.;
        victim.actor.change_action(0x20);
        let mut declined = false;
        for _ in 0..600 {
            let g = &s.campaign.world().unwrap().mission.game;
            let decline = g.screen == Screen::Continue && g.prompt_alpha >= 128.;
            if decline {
                assert!(easy && !s.holding_death());
                declined = true;
            }
            tick(&mut s, if decline { CROSS } else { 0 })?;
            if s.holding_death() {
                break;
            }
        }
        assert_eq!(declined, easy);
        assert!(s.holding_death());
        assert_eq!(
            s.campaign.world().unwrap().mission.game.screen,
            Screen::Playing
        );
        let capture = |s: &Session| {
            s.campaign
                .checkpoint(&s.pads, &s.settings, &mut Recorder::default())
        };
        let before = capture(&s)?;
        let count = s.campaign.world().unwrap().mission.total_count;
        for _ in 0..90 {
            s.observe_death(false)?;
            assert!(s.holding_death());
        }
        assert_eq!(s.campaign.world().unwrap().mission.total_count, count + 90);
        if easy {
            s.death_pad(tenchu_core::input::START);
        } else {
            s.key(winit::keyboard::KeyCode::Enter, true);
        }
        assert!(!s.holding_death());
        s.restore_death()?;
        assert_eq!(s.campaign.world().unwrap().mission.total_count, count);
        assert!(capture(&s)?.bytes()? == before.bytes()?);
        assert!(s.campaign.world().unwrap().mission.practice.multi_target);
        for _ in 0..90 {
            tick(&mut s, 0)?;
            assert!(!s.holding_death());
            if s.campaign.world().unwrap().mission.game.screen == Screen::GameOver {
                break;
            }
        }
        assert_eq!(
            s.campaign.world().unwrap().mission.game.screen,
            Screen::GameOver
        );
    }
    std::fs::remove_dir_all(root).map_err(|e| e.to_string())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stow_and_resume() -> Result<()> {
    use tenchu_kurenai::input::{CIRCLE, Pad, R3, SQUARE};
    let mut c = campaign(true)?;
    let mut pads = super::super::Pads::default();
    let mut opts = Options::default();
    opts.actions.sheathing.controls.enabled = true;
    opts.actions.sheathing.controls.double_guard = true;
    opts.actions.sheathing.controls.damage = 200;
    let w = c.world_mut().unwrap();
    w.mission.set_practice(opts);
    let step = |c: &mut Campaign, pads: &mut super::super::Pads, keys: [u16; 2]| -> Result<_> {
        c.read(
            pads,
            keys.map(|buttons| {
                Some(Pad {
                    buttons,
                    ..Default::default()
                })
            }),
        );
        c.tick(&mut pads.ports, &mut || 7)?;
        let w = c.world().unwrap();
        Ok([
            w.player.actor.id,
            w.partner.as_ref().unwrap().player.actor.id,
        ]
        .map(|id| w.mission.weapon_display(id)))
    };
    for _ in 0..12 {
        step(&mut c, &mut pads, [0; 2])?;
    }
    let pair = [Some(false), Some(true)];
    assert_eq!(step(&mut c, &mut pads, [R3; 2])?, pair);
    let state = c.checkpoint(&pads, &Settings::default(), &mut Recorder::default())?;
    step(&mut c, &mut pads, [0; 2])?;
    assert_eq!(step(&mut c, &mut pads, [SQUARE; 2])?, [None; 2]);
    let mut snapshot = c.decode_checkpoint(&state.bytes()?)?;
    pads = std::mem::take(&mut snapshot.pads);
    c.restore(snapshot, false, false)?;
    let w = c.world_mut().unwrap();
    w.mission.set_practice(opts);
    assert_eq!(w.mission.weapon_display(w.player.actor.id), Some(false));
    assert_eq!(step(&mut c, &mut pads, [0; 2])?, pair);

    let w = c.world_mut().unwrap();
    let id = w.player.actor.id;
    let before = w.player.actor.life;
    w.mission
        .lose_life(&mut w.player.actor, 10., None, 0, &mut || 1);
    assert!((14.0..=20.0).contains(&(before - w.player.actor.life)));
    assert_eq!(w.mission.weapon_display(id), None);

    step(&mut c, &mut pads, [CIRCLE, 0])?;
    step(&mut c, &mut pads, [0; 2])?;
    assert_eq!(step(&mut c, &mut pads, [CIRCLE, R3])?, [Some(false); 2]);
    step(&mut c, &mut pads, [0; 2])?;
    opts.actions.sheathing.guard_draw = true;
    opts.actions.sheathing.controls.one_hit = true;
    opts.god_mode = true;
    c.world_mut().unwrap().mission.set_practice(opts);
    assert_eq!(step(&mut c, &mut pads, [0, CIRCLE])?, pair);
    let w = c.world_mut().unwrap();
    let life = w.player.actor.life;
    w.mission
        .lose_life(&mut w.player.actor, 1., None, 0, &mut || 0);
    assert_eq!(w.player.actor.life, life);
    assert!(w.mission.weapon_stowed(id));
    w.mission.practice.god_mode = false;
    w.mission
        .lose_life(&mut w.player.actor, 1., None, 0, &mut || 0);
    assert_eq!(w.player.actor.life, 0.);
    w.mission.set_practice(Options::default());
    assert_eq!(
        w.mission
            .weapon_display(w.partner.as_ref().unwrap().player.actor.id),
        None
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_practice_survival_supplies() -> Result<()> {
    use tenchu_kurenai::{
        input::Port,
        mission::Mission,
        player::Control,
        results::{RoundResult, RoundStatus},
        save::Save,
    };

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
    for (hero, coop) in [
        (Hero::Rin, false),
        (Hero::Ayame, false),
        (Hero::Ayame, true),
    ] {
        let mut save = Save::default();
        // A Normal Story clear and the other five Survival stages.
        for ep in [0, 2, 4, 5, 6, 8, 10, 11, 12, 14, 15, 17] {
            let player = Hero::for_episode(ep).unwrap();
            save.game.missions[ep as usize].rank[player as usize][0][1] = 0;
        }
        for stage in &mut save.game.survival[2..] {
            stage.status = 1;
        }
        assert!(save.game.check_survival());
        let before = save.game.survival[1].scores;
        assert_eq!(save.game.survival[0].status, -1);

        let mut m = Mission::new(34, 1);
        m.mode = GameMode::Survival;
        let bag = save.loadout(hero);
        let mut w = bag.load_world(&disc, 0, m, &save)?;
        if coop {
            bag.enable_partner(&disc, &mut w, &save)?;
        }
        let step = |w: &mut World| w.tick(&Port::default(), Control::default(), &mut || 7);
        for _ in 0..640 {
            step(&mut w)?;
            if w.round.as_ref().unwrap().status == RoundStatus::Fighting {
                break;
            }
        }
        assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);

        // Spend one medicine before the edit, then pick up two more.
        assert!(w.player.actor.inventory.scatter(10001));
        let mut debug = Debug::default();
        equipment(&mut w, &debug, Item::GiveItems, 1)?;
        assert!(w.player.actor.inventory.add(10001, 2));
        if coop {
            debug.kurenai.player = 1;
            equipment(&mut w, &debug, Item::GiveItems, 1)?;
            assert!(
                w.partner
                    .as_mut()
                    .unwrap()
                    .player
                    .actor
                    .inventory
                    .add(10005, 2)
            );
        }
        for (hero, c) in players(&mut w) {
            assert_eq!(c.inventory.count(10004), 10);
            if hero == Hero::Rin {
                // Stage A supplies an Ayame item outside Rin's edit list.
                assert_eq!(c.inventory.count(10019), 3);
            }
        }

        w.mission.game.mode_timer.start(1);
        for _ in 0..300 {
            step(&mut w)?;
            if w.round.as_ref().unwrap().record_ready() {
                break;
            }
        }
        let round = w.round.as_ref().unwrap();
        assert!(round.record_ready());
        let result = RoundResult::new(round, &w, &mut save)?;
        assert_eq!(result.items, if coop { 3600 + 3300 } else { 3600 });
        assert!(result.unused);
        assert_eq!(result.total, if coop { 10350 } else { 5400 });
        let scores = save.game.survival[1].scores;
        if coop {
            assert_eq!(result.rank, None);
            assert_eq!(scores, before);
        } else {
            assert_eq!(result.rank, Some(0));
            assert_eq!(scores[hero as usize][0], 5400);
            assert_eq!(scores[hero.other() as usize], before[hero.other() as usize]);
        }
        assert!(save.game.check_survival());
        let saved = Save::decode(&save.encode())?;
        assert_eq!(saved.game.survival[1].scores, scores);
        assert_eq!(saved.game.survival[1].status, 1);
        assert_eq!(saved.game.survival[0].status, 0);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_practice_remembered_round_bags() -> Result<()> {
    use tenchu_kurenai::{
        input::{CIRCLE, DOWN, Pad, START},
        results::RoundStatus,
    };

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let root = std::env::temp_dir().join(format!("tenchu-krn-round-bags-{}", std::process::id()));
    std::fs::create_dir(&root).map_err(|e| e.to_string())?;
    for episode in [21, 33, 34] {
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let mut s = Session::with_campaign(
            Campaign::open(disc, Storage::volatile(), Some((episode, 0)), true)?,
            Settings {
                rewind_seconds: 0,
                ..Default::default()
            },
            Store {
                path: root.join("settings.json"),
            },
            Players::Keyboard,
            None,
            crate::settings::library::Manager::new(root.join("presets.json")),
        );
        let saved = &mut s.settings.experiment;
        saved.remember_items = true;
        saved.reduce_item_counts = episode != 33;
        for (i, n) in [7, 12].into_iter().enumerate() {
            s.debug.kurenai.pending[i][0] = Some(n);
        }
        saved.capture(Runtime::Kurenai, &mut s.debug, Item::RememberItems, false);
        for attempt in 0..2 {
            for _ in 0..800 {
                s.debug.frame_step = true;
                s.advance()?;
                if s.campaign.world().unwrap().round.as_ref().unwrap().status
                    == RoundStatus::Fighting
                {
                    break;
                }
            }
            let w = s.campaign.world_mut().unwrap();
            assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
            for (hero, c) in players(w) {
                let n = [7, 12][hero as usize];
                assert_eq!(c.inventory.count(10001), n, "{episode} {attempt} {hero:?}");
                assert!(c.inventory.scatter(10001));
                assert_eq!(c.inventory.count(10001), n - u8::from(episode != 33));
            }
            if attempt == 0 {
                // The ordinary pause action retries the same world in place.
                let generation = s.campaign.generation;
                for buttons in [START, DOWN, CIRCLE, 0, CIRCLE, 0] {
                    s.campaign.read(
                        &mut s.pads,
                        [
                            Some(Pad {
                                buttons,
                                ..Default::default()
                            }),
                            Some(Pad::default()),
                        ],
                    );
                    s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
                }
                assert_ne!(s.campaign.generation, generation);
                assert_eq!(s.campaign.world().unwrap().mission.game.episode_step, 600);
            }
        }
    }
    std::fs::remove_dir_all(root).map_err(|e| e.to_string())?;
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_practice_aim_refund() -> Result<()> {
    use tenchu_kurenai::input::{Pad, SQUARE, TRIANGLE};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let root = std::env::temp_dir().join(format!("tenchu-krn-aim-{}", std::process::id()));
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let step = |s: &mut Session, buttons| -> Result<()> {
        s.campaign.read(
            &mut s.pads,
            [Some(Pad {
                buttons,
                ..Default::default()
            }); 2],
        );
        s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
        Ok(())
    };
    for fixed in [false, true] {
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let mut s = Session::with_campaign(
            Campaign::open(disc, Storage::volatile(), Some((3, 0)), true)?,
            Settings::default(),
            Store {
                path: root.join("settings.json"),
            },
            Players::Keyboard,
            None,
            crate::settings::library::Manager::new(root.join("presets.json")),
        );
        for _ in 0..90 {
            step(&mut s, 0)?;
        }
        s.sync_practice(false);
        let counts = [1, 25];
        for n in counts {
            let index = SUPPLIES.binary_search(&3).unwrap();
            s.practice_edit(&Edit::Change(Item::Inventory(index), n))?;
            s.practice_edit(&Edit::Change(Item::KurenaiPlayer, 1))?;
        }
        s.practice_edit(&Edit::Change(Item::RememberItems, 1))?;
        let toggle = Edit::Change(Item::ReduceItemCounts, 1);
        if fixed {
            s.practice_edit(&toggle)?;
        }
        let w = s.campaign.world_mut().unwrap();
        for (_, c) in players(w) {
            let bag = &mut c.inventory;
            bag.selected = bag.active().iter().position(|s| s.item == 10003).unwrap() as i8;
            bag.cursor = bag.selected;
        }
        for _ in 0..30 {
            step(&mut s, TRIANGLE)?;
        }
        for ((_, c), n) in players(s.campaign.world_mut().unwrap()).zip(counts) {
            assert_eq!(c.action, 0x61);
            assert_eq!(c.inventory.count(10003), n as u8 - u8::from(!fixed));
        }
        let save = |s: &Session| {
            s.campaign
                .checkpoint(&s.pads, &s.settings, &mut Recorder::default())
        };
        let aiming = save(&s)?;
        s.practice_edit(&toggle)?;
        let switched = save(&s)?;
        for (state, rewind) in [(aiming, true), (switched, false)] {
            let mut checkpoint = s.campaign.decode_checkpoint(&state.bytes()?)?;
            s.pads = std::mem::take(&mut checkpoint.pads);
            s.campaign.restore(checkpoint, false, rewind)?;
            s.sync_practice(true);
            step(&mut s, TRIANGLE | SQUARE)?;
            for _ in 0..18 {
                step(&mut s, 0)?;
            }
            for ((_, c), n) in players(s.campaign.world_mut().unwrap()).zip(counts) {
                assert_ne!(c.action, 0x61);
                assert_eq!(
                    c.inventory.count(10003),
                    n as u8,
                    "fixed {fixed}, rewind {rewind}"
                );
            }
        }
    }
    std::fs::remove_dir_all(root).map_err(|e| e.to_string())?;
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_practice_training_skills() -> Result<()> {
    use tenchu_kurenai::{
        input::{CIRCLE, L3, Pad, R1, START},
        save::Save,
    };
    let root =
        std::env::temp_dir().join(format!("tenchu-krn-lesson-skills-{}", std::process::id()));
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let storage = Storage::volatile();
    let mut save = Save::default();
    save.game.characters[0].unlocks = 1 << 12;
    save.game.characters[1].unlocks = 1 << 11;
    storage.write(&mut save)?;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
    let mut s = Session::with_campaign(
        Campaign::open(disc, storage, Some((32, 0)), true)?,
        Settings::default(),
        Store {
            path: root.join("settings.json"),
        },
        Players::Keyboard,
        None,
        crate::settings::library::Manager::new(root.join("presets.json")),
    );
    s.sync_practice(false);
    let skills = |s: &Session| {
        let w = s.campaign.world().unwrap();
        [
            w.player.actor.abilities,
            w.partner.as_ref().unwrap().player.actor.abilities,
        ]
    };
    assert_eq!(skills(&s), [0x10000, 0x40]);
    let tick = |s: &mut Session, buttons: u16| -> Result<()> {
        s.campaign.read(
            &mut s.pads,
            [Some(Pad {
                buttons,
                ..Default::default()
            }); 2],
        );
        s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
        s.sync_practice(false);
        Ok(())
    };
    for button in [0, CIRCLE, START] {
        for field in 0..48 {
            tick(&mut s, if field == 0 { button } else { 0 })?;
        }
    }
    assert!(
        s.campaign
            .world()
            .unwrap()
            .tutorial
            .as_ref()
            .unwrap()
            .playing()
    );
    assert_eq!(skills(&s), [0, 0]);
    for _ in 0..2 {
        s.practice_edit(&Edit::Change(Item::KurenaiSkills, 1))?;
        s.practice_edit(&Edit::Change(Item::KurenaiPlayer, 1))?;
    }
    let saved = s
        .campaign
        .checkpoint(&s.pads, &s.settings, &mut Recorder::default())?;
    let special = |s: &mut Session| -> Result<[bool; 2]> {
        let mut triggered = [false; 2];
        for field in 0..16 {
            tick(s, if field == 9 { R1 | L3 } else { R1 })?;
            let w = s.campaign.world().unwrap();
            triggered[0] |= w.player.actor.action == 0x38;
            triggered[1] |= w.partner.as_ref().unwrap().player.actor.action == 0x39;
        }
        Ok(triggered)
    };
    assert_eq!(special(&mut s)?, [true, true]);
    let mut checkpoint: crate::window::kurenai::campaign::Checkpoint = saved.decode()?;
    s.pads = std::mem::take(&mut checkpoint.pads);
    s.campaign.restore(checkpoint, false, false)?;
    s.sync_practice(true);
    s.practice_edit(&Edit::Change(Item::KurenaiSkills, 1))?;
    s.practice_edit(&Edit::Change(Item::KurenaiPlayer, 1))?;
    s.practice_edit(&Edit::Reset(Item::KurenaiSkills))?;
    assert_eq!(special(&mut s)?, [false, false]);
    assert_eq!(skills(&s), [0, 0]);
    s.campaign.retry()?;
    assert_eq!(skills(&s), [0x10000, 0x40]);
    std::fs::remove_dir_all(root).map_err(|e| e.to_string())?;
    Ok(())
}
