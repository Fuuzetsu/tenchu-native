//! An actor edit can run between a saved attack field and the hit task.
use super::{Control, Hero, Pad, Port, Vec3, active_guard, party, place_hero, rounds, step};
use crate::kurenai::checkpoint_tests::world_state;
use tenchu_assets::Result;
use tenchu_kurenai::{checkpoint::WorldSnapshot, input::SQUARE, world::ActorEdit};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_reused_lock() -> Result<()> {
    use tenchu_kurenai::input::R2;

    for released in 0..2 {
        let (mut w, at, first, next) = super::lock_targets(released);
        let mut ports = [Port::default(), Port::default()];
        for field in 0..7 {
            if field == 4 {
                w.edit_actor(first, ActorEdit::Remove)?;
            }
            if matches!(field, 0 | 5) {
                w.mission.master.precaution = 17;
                w.mission.pending_precaution = 17;
            }
            for (i, port) in ports.iter_mut().enumerate() {
                port.update(Pad {
                    buttons: if field < 4 || i != released { R2 } else { 0 },
                    ..Default::default()
                });
            }
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
        }
        // Both HUD tasks still show the old lock. Only the player holding
        // R2 has requested a new target for the next HUD callback.
        assert!(w.roster.get(first - 0x100).is_none());
        let p = w.partner.as_ref().unwrap();
        let gauges = [&w.mission.lock_gauge, &p.lock_gauge];
        assert_eq!(
            gauges.map(|g| (g.target, g.alpha, g.life)),
            [(Some(first), 124, 100.); 2]
        );
        let saved = world_state(&w)?;
        w.restore(saved.decode::<WorldSnapshot>()?)?;
        let template = active_guard(&w).0;
        let new = w.spawn_actor(template, at + Vec3::new(80., 0., -420.), 180, &mut || 7)?;
        assert_eq!(new, first);
        assert_eq!(w.roster.get(new - 0x100).unwrap().unit.actor.life, 35.);
        w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
        let p = w.partner.as_ref().unwrap();
        let locks = [&w.player, &p.player].map(|h| h.lock_target.map(|t| t.id));
        let gauges = [&w.mission.lock_gauge, &p.lock_gauge].map(|g| (g.target, g.alpha));
        assert_eq!((locks[released], gauges[released]), (None, (None, 0)));
        assert_eq!(
            (locks[1 - released], gauges[1 - released]),
            (Some(next), (Some(next), 128))
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_actor_edits_at_guard_escape() -> Result<()> {
    for (owner, lead) in [(0, Hero::Ayame), (1, Hero::Rin)] {
        let mut w = party(0, false, 0, lead, true);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        let template = active_guard(&w).0;
        let at = w.player.actor.position + Vec3::X * 200.;
        let (mut w, id, mut controls) =
            super::pair_at(w, template, at, false, [owner == 0, owner == 1]);
        let tick = |w: &mut super::World, ports: &[Port; 2]| {
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 0)
        };
        tick(&mut w, &controls)?;
        controls[owner].update(Pad::default());
        tick(&mut w, &controls)?;
        let guard = &w.roster.get(id - 0x100).unwrap().unit.actor;
        assert_eq!(
            (guard.action, guard.step, guard.offset_partner),
            (0x48, 0, None)
        );
        let moved = ActorEdit::Move(guard.stage_position + Vec3::X * 260.);
        let before = world_state(&w)?;
        for remove in [false, true] {
            w.restore(before.decode::<WorldSnapshot>()?)?;
            if remove {
                w.edit_actor(id, ActorEdit::Remove)?;
            } else {
                assert!(w.edit_actor(id, moved).is_err());
                assert!(w.edit_actor(id, ActorEdit::Defeat).is_err());
            }
            tick(&mut w, &controls)?;
            let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            assert_eq!((heroes[owner].action, heroes[owner].step), (0x49, 0));
            if !remove {
                w.edit_actor(id, if owner == 0 { moved } else { ActorEdit::Defeat })?;
            }
            for _ in 0..72 {
                tick(&mut w, &controls)?;
            }
            for c in [&w.player.actor, &w.partner.as_ref().unwrap().player.actor] {
                assert_eq!((c.action, c.life, c.offset_partner), (1, 100., None));
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_actor_edits_during_pursuit() -> Result<()> {
    use tenchu_kurenai::game::Screen;

    for coop in [false, true] {
        let mut w = party(3, false, 0, Hero::for_episode(3).unwrap(), coop);
        let advance = |w: &mut super::World, count| -> Result<()> {
            for _ in 0..count {
                w.tick(&Port::default(), Control::default(), &mut || 7)?;
            }
            Ok(())
        };
        advance(&mut w, 4)?;
        w.mission.game.judgment = 1;
        w.player.actor.inventory.add(10008, 1);
        advance(&mut w, 3)?;
        let slot = w.mission.game.targets[1].unwrap();
        let tail = &w.roster.get(slot).unwrap();
        let template = tail.state.placement;
        let id = tail.unit.actor.id;
        let origin = tail.unit.actor.stage_position;
        w.edit_actor(0, ActorEdit::Move(origin + Vec3::Z * 270.))?;
        w.mission.practice.stealth = true;
        let spare = origin + Vec3::X * 450.;
        w.mission.enemy_control &= !0x40;
        let random = w.mission.random;
        assert!(w.spawn_actor(template, spare, 0, &mut || 7).is_err());
        assert_eq!(w.mission.enemy_control & 0x40, 0);
        assert_eq!(w.mission.random, random);
        let guard = w.spawn_actor(active_guard(&w).0, spare, 0, &mut || 7)?;
        w.edit_actor(guard, ActorEdit::Remove)?;

        w.edit_actor(id, ActorEdit::Move(origin))?;
        advance(&mut w, 57)?;
        let c = &w.roster.get(slot).unwrap().unit.actor;
        assert!(c.stage_position.distance(origin) > 100.);
        assert_eq!(c.behavior_state, 1);
        let before = (c.behavior_step, c.flags & 0x8000);
        w.edit_actor(id, ActorEdit::Move(c.stage_position + Vec3::X * 12.))?;
        let c = &w.roster.get(slot).unwrap().unit.actor;
        assert_eq!((c.behavior_step, c.flags & 0x8000), before);
        advance(&mut w, 73)?;
        assert!(!w.mission.game.special_end);
        let progress = world_state(&w)?;
        w.edit_actor(id, ActorEdit::Defeat)?;
        advance(&mut w, 60)?;
        assert_eq!(w.mission.game.screen, Screen::GameOver);

        w.restore(progress.decode::<WorldSnapshot>()?)?;
        let gate = Vec3::new(4351., -1010., -6370.);
        w.edit_actor(0, ActorEdit::Move(gate - Vec3::Z * 220.))?;
        w.edit_actor(id, ActorEdit::Move(gate))?;
        advance(&mut w, 2)?;
        assert!(w.mission.game.event_active && w.camera.scripted());
        advance(&mut w, 123)?;
        let g = &w.mission.game;
        assert_eq!((g.judgment, g.episode_step, g.special_end), (2, 8, false));
        assert!(w.roster.get(slot).unwrap().state.sleep);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_actor_edits_before_stealth() -> Result<()> {
    for coop in [false, true] {
        let mut w = party(0, false, 0, Hero::Ayame, coop);
        let idle = Port::default();
        for _ in 0..12 {
            w.tick(&idle, Control::default(), &mut || 7)?;
        }
        let (template, _, _) = active_guard(&w);
        let point = w.player.actor.position + Vec3::new(200., 0., -60.);
        let guard = point - Vec3::Z * 60.;
        let first = w.spawn_actor(template, guard, 0, &mut || 7)?;
        let edited = if coop {
            w.spawn_actor(template, guard + Vec3::X * 120., 0, &mut || 7)?
        } else {
            first
        };
        place_hero(&mut w, usize::from(coop), point, 0.);
        w.mission.master.precaution = 1;
        let start = world_state(&w)?;
        let mut port = Port::default();
        port.update(Pad {
            buttons: SQUARE,
            ..Default::default()
        });
        for edit in [ActorEdit::Remove, ActorEdit::Defeat] {
            w.restore(start.decode::<WorldSnapshot>()?)?;
            w.edit_actor(edited, edit)?;
            if coop {
                // Rin formerly claimed the edited guard as a second victim
                // and lost the pose on the turn to that victim at field 76.
                step(&mut w, &port);
                let p = w.partner.as_ref().unwrap();
                assert_eq!(p.stealth.event.as_ref().unwrap().victim, first);
                assert!(p.player.secondary_stealth_target.is_none());
            } else {
                w.tick(&port, Control::default(), &mut || 7)?;
                assert!(w.mission.stealth.event.is_none());
            }
            for _ in 0..580 {
                w.tick(&idle, Control::default(), &mut || 7)?;
                if w.mission.game.shift_locks == 0 {
                    break;
                }
            }
            assert_eq!(w.mission.game.shift_locks, 0);
            assert_eq!(w.mission.score.stealth_kills, i16::from(coop));
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_actor_edits_before_hit() -> Result<()> {
    let mut w = rounds::arena_with_hero(34, Hero::Ayame);
    rounds::face_opponent(&mut w, 1, 0, 64.);
    let mut port = Port::default();
    for field in 0..140 {
        port.update(Pad {
            buttons: if field % 18 == 0 { SQUARE } else { 0 },
            ..Default::default()
        });
        step(&mut w, &port);
    }
    let attacker = &w.roster.get(1).unwrap().unit.actor;
    assert!(attacker.strike.active());
    let id = attacker.id;
    let moved = ActorEdit::Move(attacker.position + Vec3::X * 420.);
    let before = world_state(&w)?;
    port.update(Pad::default());
    for edit in [
        None,
        Some(moved),
        Some(ActorEdit::Remove),
        Some(ActorEdit::Defeat),
    ] {
        w.restore(before.decode::<WorldSnapshot>()?)?;
        if let Some(edit) = edit {
            w.edit_actor(id, edit)?;
            let edited = world_state(&w)?;
            w.restore(edited.decode::<WorldSnapshot>()?)?;
        }
        step(&mut w, &port);
        let other = &w.partner.as_ref().unwrap().player.actor;
        assert_eq!(other.life < 100., edit.is_none());
        assert_eq!(other.damage.owner, edit.is_none().then_some(id));
        assert_eq!(w.player.actor.life, 100.);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_actor_edits_before_player_hit() -> Result<()> {
    for (owner, impact) in [(0, 14), (1, 16)] {
        let mut w = rounds::arena_with_hero(34, Hero::Ayame);
        rounds::face_opponent(&mut w, owner, 0, 64.);
        let mut ports = [Port::default(), Port::default()];
        for field in 0..impact {
            ports[owner].update(Pad {
                buttons: if field == 0 { SQUARE } else { 0 },
                ..Default::default()
            });
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
        }
        let player = w.mission.combat.players[owner].as_ref().unwrap();
        assert!(player.strike.active());
        let destination = player.position + Vec3::X * 320.;
        let before = world_state(&w)?;
        for moved in [false, true] {
            w.restore(before.decode::<WorldSnapshot>()?)?;
            if moved {
                w.edit_actor(owner, ActorEdit::Move(destination))?;
            }
            step(&mut w, &Port::default());
            let guard = &w.roster.get(0).unwrap().unit.actor;
            assert_eq!(guard.life == guard.maximum_life, moved);
            assert_eq!(guard.damage.owner, (!moved).then_some(owner));
        }
    }
    Ok(())
}
