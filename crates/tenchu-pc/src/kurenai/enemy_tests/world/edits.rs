use super::*;
use glam::Vec3;
use tenchu_kurenai::world::ActorEdit;

fn advance(w: &mut World, ticks: usize) {
    for _ in 0..ticks {
        w.tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap();
    }
}

fn timed_round(episode: u8, mode: GameMode) -> World {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut m = Mission::new(episode.into(), 1);
    m.mode = mode;
    World::load(&assets, Hero::Rin, 0, m, 0, &Rack::from_save([-1; 100])).unwrap()
}

fn spawn_extra(w: &mut World) -> tenchu_assets::Result<usize> {
    let template = w.actor_templates().next().unwrap().0;
    let position = w.player.actor.position + Vec3::X * 160.;
    w.spawn_actor(template, position, 0, &mut || 7)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_spawn_elimination_setup() {
    let mut w = load(2);
    advance(&mut w, 3);
    assert_eq!(w.phase(), Phase::Running);
    assert_eq!(w.mission.game.episode_step, 1);
    assert!(spawn_extra(&mut w).is_err());
    advance(&mut w, 1);
    assert_eq!(w.mission.game.episode_step, 2);
    spawn_extra(&mut w).unwrap();
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_spawn_boss_checkpoints() {
    let mut w = timed_round(33, GameMode::Survival);
    advance(&mut w, 100);
    assert_eq!(w.mission.game.episode_step, 13);
    for _ in 0..4 {
        spawn_extra(&mut w).unwrap();
    }
    assert!(spawn_extra(&mut w).is_err());
    advance(&mut w, 140);
    assert_eq!(w.mission.game.episode_step, 15);
    assert!(w.mission.game.slots[1..].iter().all(|s| s.active));
    spawn_extra(&mut w).unwrap();
    assert_eq!(w.roster.active_count(), 6);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_spawn_survival_handoff() {
    use tenchu_kurenai::results::RoundStatus;
    let mut w = timed_round(33, GameMode::Survival);
    advance(&mut w, 425);
    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
    w.edit_actor(0x100, ActorEdit::Defeat).unwrap();
    for _ in 0..240 {
        advance(&mut w, 1);
        if w.mission.game.episode_step == 23 {
            break;
        }
    }
    assert_eq!(w.mission.game.episode_step, 23);
    assert!(spawn_extra(&mut w).is_err());
    advance(&mut w, 240);
    let round = w.round.as_ref().unwrap();
    assert_eq!(round.boss_index, 1);
    assert_eq!(round.status, RoundStatus::Fighting);
    assert_eq!(w.roster.active_count(), 1);
    spawn_extra(&mut w).unwrap();
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_remove_three_bosses() {
    let mut w = load(12);
    advance(&mut w, 3);
    assert_eq!(w.phase(), Phase::Running);
    assert!(w.mission.game.targets[1].is_none());
    assert!(w.edit_actor(0x101, ActorEdit::Remove).is_err());
    advance(&mut w, 4);
    assert_eq!(w.mission.game.targets[1], Some(1));
    assert!(w.edit_actor(0x101, ActorEdit::Remove).is_err());
    for id in 0x100..=0x102 {
        w.edit_actor(id, ActorEdit::Defeat).unwrap();
    }
    advance(&mut w, 240);
    assert_eq!(w.mission.game.episode_step, 100);
    assert!(w.mission.game.slots[1..4].iter().all(|s| !s.active));
    // Only the first slot still decides the episode branch.
    assert!(w.edit_actor(0x100, ActorEdit::Remove).is_err());
    for id in 0x101..=0x102 {
        w.edit_actor(id, ActorEdit::Remove).unwrap();
    }
    advance(&mut w, 5);
    assert!(w.roster.get(1).is_none() && w.roster.get(2).is_none());
    assert_eq!(
        w.mission
            .next_episode(&w.roster, &w.player.actor, None)
            .unwrap(),
        13
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_remove_pursuit_target() {
    let mut w = load(3);
    advance(&mut w, 4);
    w.mission.game.judgment = 1;
    w.player.actor.inventory.add(10008, 1);
    advance(&mut w, 3);
    let slot = w.mission.game.targets[1].unwrap();
    let id = w.roster.get(slot).unwrap().unit.actor.id;
    assert!(
        w.mission
            .game
            .slots
            .iter()
            .all(|s| !s.active || s.actor != id)
    );
    assert!(w.edit_actor(id, ActorEdit::Remove).is_err());
    w.edit_actor(id, ActorEdit::Defeat).unwrap();
    advance(&mut w, 60);
    assert!(w.mission.game.special_end);
    assert_eq!(
        w.mission.game.screen,
        tenchu_kurenai::game::Screen::GameOver
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_remove_practice_target() {
    use tenchu_kurenai::results::RoundStatus;

    let mut w = timed_round(21, GameMode::BossPractice);
    advance(&mut w, 3);
    assert_eq!(w.phase(), Phase::Running);
    assert!(w.edit_actor(0x100, ActorEdit::Remove).is_err());
    advance(&mut w, 220);
    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
    assert!(w.edit_actor(0x100, ActorEdit::Remove).is_err());
    w.edit_actor(0x100, ActorEdit::Defeat).unwrap();
    advance(&mut w, 215);
    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Clear);
    w.edit_actor(0x100, ActorEdit::Remove).unwrap();
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_actor_edits() {
    let mut w = load(12);
    let id = w.player.actor.id;
    let step = |w: &mut World| {
        w.tick(&Default::default(), Default::default(), &mut || 4)
            .unwrap();
    };
    assert!(
        w.edit_actor(id, ActorEdit::Move(w.player.actor.position))
            .is_err()
    );
    for _ in 0..15 {
        step(&mut w);
    }
    assert!(w.edit_actor(id, ActorEdit::Defeat).is_err());
    assert!(
        w.edit_actor(id, ActorEdit::Move(Vec3::splat(300000.)))
            .is_err()
    );
    let from = w.player.actor.stage_position;
    let destination = w.floor_below(from + Vec3::X * 40.).unwrap();
    assert!((destination.y - from.y).abs() < 10.);
    w.edit_actor(id, ActorEdit::Move(destination)).unwrap();
    assert_eq!(w.player.model.position, destination);
    assert_eq!(
        w.mission.combat.object(Some(id)).unwrap().stage_position,
        destination
    );
    let e = (0..w.roster.slot_count())
        .filter_map(|i| w.roster.get(i))
        .find(|e| !e.state.sleep && e.unit.actor.life >= 1.)
        .unwrap();
    let id = e.unit.actor.id;
    let location = e.unit.actor.stage_position + Vec3::Z * 20.;
    let path = e.state.patrol.command;
    w.edit_actor(id, ActorEdit::Move(location)).unwrap();
    let moved = w.roster.get(id - 0x100).unwrap();
    assert_eq!(moved.unit.actor.stage_position, location);
    assert_eq!(moved.state.patrol.command, path);
    let weapon = &moved.unit.weapons.primary;
    assert_eq!(
        weapon.matrix.w_axis,
        moved.unit.model.bone(weapon.bone).w_axis
    );
    assert_eq!(weapon.current.end, weapon.previous.end);
    let before = w.mission.enemies.dead;
    w.edit_actor(id, ActorEdit::Defeat).unwrap();
    assert!(w.edit_actor(id, ActorEdit::Defeat).is_err());
    for _ in 0..6 {
        step(&mut w);
    }
    assert_eq!(w.mission.enemies.dead, before + 1);
    assert!(w.edit_actor(usize::MAX, ActorEdit::Remove).is_err());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_teleports_without_load_events() {
    // Region 18 lies two banks past the initial courtyard. On STG01
    // the second route instead uses three files with block IDs 10–12.
    for (episode, position, models) in [
        (
            0,
            [12637., -1500., -3637.],
            &[(2, 7), (4, 6), (8, 7), (9, 7)][..],
        ),
        (
            3,
            [10300., 0., -10900.],
            &[(1, 4), (2, 5), (8, 4), (19, 5)][..],
        ),
        (16, [12150., 0., -1900.], &[(0, 12), (8, 12)][..]),
        (17, [12150., 0., -1900.], &[(0, 13), (8, 13)][..]),
    ] {
        let mut w = load(episode);
        advance(&mut w, 15);
        let start = w.player.actor.position;
        let initial = w.streaming.resident;
        assert_eq!(w.stage.events[1].lookup(position), 0);
        w.edit_actor(0, ActorEdit::Move(position.into())).unwrap();
        for &(slot, file) in models {
            assert_ne!(initial.file(slot), Some(file));
            assert_eq!(
                w.streaming.resident.file(slot),
                Some(file),
                "{episode}:{slot}"
            );
        }
        assert!(w.streaming.layout.accepts(&w.streaming.resident));
        w.edit_actor(0, ActorEdit::Move(start)).unwrap();
        let room = w
            .streaming
            .layout
            .visibility(&w.stage, start.into(), 0, 0, 0);
        for model in w.streaming.layout.visible_models(&initial, room.background) {
            assert_eq!(w.streaming.resident.file(model.model), Some(model.file));
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_teleports_across_prefetch_strips() {
    // Each destination is behind a dynamic-load strip on a different map.
    for (ep, position, bank, block) in [
        (0, [6850., -500., -4350.], 3, 5),
        (5, [7950., 0., -3250.], 0, 6),
        (9, [4950., -500., -1450.], 0, 4),
        (13, [6050., -500., -6450.], 0, 5),
    ] {
        let mut w = load(ep);
        for _ in 0..15 {
            w.tick(&Default::default(), Default::default(), &mut || 4)
                .unwrap();
        }
        assert_ne!(w.streaming.resident.block(bank), Some(block), "{ep}");
        let start = w.player.actor.position;
        let edit = ActorEdit::Move(Vec3::from(position));
        w.edit_actor(w.player.actor.id, edit).unwrap();
        assert_eq!(w.player.actor.position.to_array(), position);
        assert_ne!(w.player.actor.position, start);
        for _ in 0..3 {
            w.streaming
                .tick(&w.stage, &w.data, &mut w.player, &mut w.mission, false)
                .unwrap();
            assert!(w.streaming.event >= 100, "{ep}");
            assert_eq!(w.streaming.resident.block(bank), Some(block), "{ep}");
            assert!(!w.streaming.load_pause && !w.mission.game.paused, "{ep}");
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_offscreen_defeat_finishes_elimination() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::{
        game::Exit,
        input::{Port, START},
        save::Save,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut w = save.loadout(Hero::for_episode(2).unwrap()).load_world(
        &assets,
        0,
        Mission::new(2, 1),
        &save,
    )?;
    let mut port = Port::default();
    port.digital.held = START;
    for _ in 0..26 {
        w.tick(&port, Default::default(), &mut || 7)?;
    }
    let goal = w.floor_below(Vec3::new(12750., -1600., -3000.)).unwrap();
    assert_eq!(w.stage.events[1].lookup(goal.into()), b'G');
    w.edit_actor(w.player.actor.id, ActorEdit::Move(goal))?;
    w.tick(&port, Default::default(), &mut || 7)?;
    let mut distant = 0;
    for i in 0..w.roster.slot_count() {
        let Some(guard) = w.roster.get(i) else {
            continue;
        };
        let c = &guard.unit.actor;
        if !w.stage.object_visible(goal.into(), c.stage_position.into()) {
            distant += 1;
        }
        w.edit_actor(c.id, ActorEdit::Defeat)?;
    }
    assert!(distant > 0 && !w.mission.practice.keep_active);
    assert_eq!(w.mission.game.episode_step, 2);
    for _ in 0..600 {
        w.tick(&port, Default::default(), &mut || 7)?;
        if w.mission.game.completed_exit().is_some() {
            break;
        }
    }
    assert_eq!(w.mission.game.completed_exit(), Some(Exit::Results));
    assert_eq!(w.mission.game.next_episode, Some(4));
    Ok(())
}
