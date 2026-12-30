use super::{
    Control, Pad, Port, Vec3, World, place_hero,
    traps::{actor, setup},
    traversal::equip_hook,
};
use crate::kurenai::checkpoint_tests::{compare, world_state};
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::Result;
use tenchu_kurenai::{
    checkpoint::WorldSnapshot,
    input::{CIRCLE, R1, R2, SQUARE, TRIANGLE},
};

fn crawl(forward: bool) -> Pad {
    Pad {
        buttons: R1,
        left: [127, if forward { 1 } else { 254 }],
        ..Pad::default()
    }
}

fn tick(w: &mut World, ports: &mut [Port; 2], input: [Pad; 2]) -> Result<()> {
    for (port, pad) in ports.iter_mut().zip(input) {
        port.update(pad);
    }
    w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
}

fn lock_guard(w: &mut World, hero: usize, offset: Vec3) -> Result<usize> {
    let position = actor(w, hero).0.actor.position + offset;
    let guard = w.spawn_actor(0, position, 180, &mut || 7)?;
    w.mission.master.precaution = 17;
    w.mission.pending_precaution = 17;
    Ok(guard)
}

fn arrival(w: &World, rider: usize, route: usize) {
    let (player, camera) = actor(w, rider);
    let point = w.streaming.plan.routes[route].warp;
    let p = &player.actor;
    let here = format!("ep{} route {route} rider {rider}", w.stage.episode);
    assert_eq!(p.position, Vec3::from(point.position), "{here}");
    assert!((p.rotation.y - point.yaw).cos() > 0.99999, "{here}");
    assert_eq!(p.rotation, player.model.rotation);
    let water = matches!((w.stage.episode, route), (7 | 8, 8 | 9));
    if water {
        assert!(matches!(p.action, 0x5b | 0x5c), "{here}");
        assert!(p.deep_water(&w.stage));
        assert_ne!(player.camera_action, 18);
        assert!(camera.view().eye.distance(p.position) < 600., "{here}");
    } else {
        assert_eq!((p.action, p.step), (10, 12), "{here}");
        assert_eq!(player.camera_action, 18);
        assert!(camera.view().eye.distance(p.position) < 50., "{here}");
    }
    let contact = w.mission.combat.players[rider].as_ref().unwrap();
    assert_eq!(contact.position, p.position);
    assert_eq!(contact.stage_position, p.position);
    let pose = &w.mission.combat.poses[&p.id];
    assert_eq!(pose.world_bounds, player.model.world_bounds);
    assert!(
        pose.world_bounds
            .iter()
            .all(|v| v.distance(p.position) < 175.)
    );
    assert!(
        pose.bones
            .iter()
            .all(|bone| bone.w_axis.truncate().distance(p.position) < 175.)
    );
    assert_eq!(player.model.skipped_request, !water);
    assert!(player.lock_target.is_none());
    let (slots, mask) = w.split_rooms().unwrap()[rider];
    let visible = w.streaming.layout.visible_models(&slots, mask);
    if w.stage.episode == 15 {
        let files = visible.map(|m| m.file).collect::<Vec<_>>();
        for block in &w.streaming.plan.routes[route].blocks {
            assert!(files.contains(&block.file), "{here} {files:?}");
        }
    } else if water {
        let files = visible.map(|m| m.file).collect::<Vec<_>>();
        let blocks = &w.streaming.plan.routes[route].blocks;
        assert!(
            blocks.iter().any(|b| files.contains(&b.file)),
            "{here} {files:?}"
        );
    } else {
        assert!(visible.count() > 0, "{here}");
    }
}

fn solo_duct(mut w: World, route: usize, entry: [f32; 3], yaw: f32) -> Result<()> {
    use super::traps::{advance, face};
    use tenchu_kurenai::world::ActorEdit;

    let episode = w.stage.episode;
    let point = w.streaming.plan.routes[route].warp;
    let exit = Vec3::from(point.position);
    let here = format!("episode {episode} route {route}");
    w.mission.enemy_control = 1;
    // Set up the approach and its banks, then use the normal character
    // update for the entire entry, cross-room read and exit.
    face(&mut w, 0, yaw);
    w.edit_actor(0, ActorEdit::Move(entry.into()))?;
    let mut port = Port::default();
    for _ in 0..23 {
        advance(&mut w, 0, &port)?;
    }
    assert_eq!(w.player.actor.action, 1, "{here}");
    assert!((w.player.actor.position.y - entry[1]).abs() < 2., "{here}");
    for _ in 0..128 {
        port.update(crawl(true));
        advance(&mut w, 0, &port)?;
        let a = &w.player.actor;
        if a.action == 10 && a.step == 11 {
            break;
        }
    }
    let a = &w.player.actor;
    assert_eq!((a.action, a.step), (10, 11), "{here}");
    assert!(a.position.distance(Vec3::from(entry)) < 400., "{here}");
    assert_eq!(w.mission.game.stage_read_status, 0x4000, "{here}");
    let pending = world_state(&w)?;
    let mut saved = port.clone();
    let finish = |w: &mut World, port: &mut Port| -> Result<()> {
        port.update(crawl(true));
        advance(w, 0, port)?;
        let a = &w.player.actor;
        assert_eq!((a.action, a.step), (10, 12), "{here}");
        assert_eq!(a.position, exit, "{here}");
        assert_eq!(a.stage_position, exit, "{here}");
        assert!((a.rotation.y - point.yaw).cos() > 0.99999);
        assert_eq!(w.player.camera_action, 0);
        assert!(w.projection_for(0).eye.distance(exit) < 120.);
        for _ in 0..128 {
            port.update(crawl(true));
            advance(w, 0, port)?;
            assert_ne!(w.player.actor.action, 0x1a, "{here}");
            if w.player.actor.action == 9 {
                break;
            }
        }
        assert_eq!(w.player.actor.action, 9, "{here}");
        assert_eq!(w.mission.game.stage_read_status, 1);
        Ok(())
    };
    finish(&mut w, &mut port)?;
    let expected = world_state(&w)?;
    w.restore(pending.decode::<WorldSnapshot>()?)?;
    finish(&mut w, &mut saved)?;
    compare(&w, &expected, i16::from(episode), route)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_solo_crawl_approaches() -> Result<()> {
    // STG03 turns through a right angle. Start outside the entrance
    // bounds on BOH roof 194 and approach at an angle in a crouch.
    for skip in [false, true] {
        let mut w = super::party(7, true, 0, super::Hero::for_episode(7).unwrap(), false);
        let mut port = Port::default();
        for field in 0..if skip { 63 } else { 1600 } {
            port.update(Pad {
                buttons: if skip && field % 4 == 1 {
                    tenchu_kurenai::input::START
                } else {
                    0
                },
                ..Default::default()
            });
            super::traps::advance(&mut w, 0, &port)?;
        }
        assert_eq!(w.mission.game.cutscene_status, 0);
        solo_duct(w, 6, [6422., -1822., -2492.], 2.2)?;
    }
    // The two-sided STG00 seam, the return trip and all STG07 entrances.
    for (ep, route, start, yaw) in [
        (0, 3, [4979., -1907., -1450.], FRAC_PI_2),
        (1, 2, [4500., -1907., -1440.], -FRAC_PI_2),
        (2, 2, [4500., -1907., -1440.], -FRAC_PI_2),
        (8, 7, [17640., -3000., -2120.], 0.),
        (15, 1, [9950., -1400., -15440.], PI),
        (15, 3, [9950., -1400., -14265.], 0.),
        (15, 4, [6850., -2100., -11664.], PI),
        (15, 5, [7950., -2100., -11664.], PI),
        (15, 6, [19350., -2200., -7645.], 0.),
        (15, 7, [22240., -2200., -7645.], 0.),
    ] {
        solo_duct(setup(ep, false)?, route, start, yaw)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_crawl_destinations() -> Result<()> {
    // The STG03 ducts turn through a right angle, the STG07 ducts
    // change elevation. The two split views must not share a warp.
    for (ep, route, entry, yaw) in [
        (0, 3, [4979., -1907., -1450.], FRAC_PI_2),
        (1, 2, [4500., -1900., -1440.], -FRAC_PI_2),
        (7, 6, [6380., -1822., -2445.], FRAC_PI_2),
        (8, 7, [17640., -3000., -2220.], 0.),
        (15, 1, [9950., -1400., -15260.], PI),
        (15, 3, [9950., -1400., -14445.], 0.),
        (15, 4, [6850., -2100., -11484.], PI),
        (15, 5, [7950., -2100., -11484.], PI),
        (15, 6, [19350., -2200., -7825.], 0.),
        (15, 7, [22240., -2200., -7825.], 0.),
    ] {
        for rider in 0..2 {
            let mut w = setup(ep, true)?;
            w.mission.enemy_control = 1;
            let other = 1 - rider;
            let mut ports = [Port::default(), Port::default()];
            let mut input = [Pad::default(); 2];
            let held = match (ep, route) {
                (15, 4) => {
                    equip_hook(&mut w, other);
                    TRIANGLE
                }
                (15, 5) => R2,
                _ => CIRCLE,
            };
            let target = (held == R2)
                .then(|| lock_guard(&mut w, other, -Vec3::Z * 240.))
                .transpose()?;
            input[other].buttons = held;
            for _ in 0..12 {
                tick(&mut w, &mut ports, input)?;
            }
            let before = actor(&w, other).0.actor.position;
            let resident = w.streaming.resident;
            place_hero(&mut w, rider, entry.into(), yaw);
            input[rider] = crawl(true);
            let old_target = if held == R2 {
                input[rider].buttons |= R2;
                Some(lock_guard(&mut w, rider, Vec3::X * 240.)?)
            } else {
                None
            };
            for field in 0..=155 {
                if rider == 0 && held != TRIANGLE {
                    input[other].buttons = if field == 24 { held | SQUARE } else { held };
                }
                tick(&mut w, &mut ports, input)?;
                if field == 24 && rider == 0 && held != TRIANGLE {
                    assert_eq!(actor(&w, other).0.input.buttons.held & SQUARE, 0);
                }
                if field == 34 && rider == 1 && held == R2 {
                    assert_eq!(actor(&w, rider).0.lock_target.map(|t| t.id), old_target);
                }
                if field == 35 {
                    arrival(&w, rider, route);
                    let remote = actor(&w, other).0;
                    assert_ne!(remote.input.buttons.held & held, 0);
                    match held {
                        TRIANGLE => assert_eq!((remote.actor.action, remote.actor.step), (0x61, 3)),
                        CIRCLE => assert_eq!(remote.actor.action, 0),
                        R2 => assert_eq!(remote.lock_target.map(|t| t.id), target),
                        _ => (),
                    }
                    assert!(remote.actor.position.distance(before) < 2.);
                    if ep == 15 && rider == 1 {
                        assert_eq!(w.streaming.resident, resident);
                        assert_eq!(w.mission.game.stage_read_status, 1);
                    }
                }
            }
            let p = &actor(&w, rider).0.actor;
            assert_eq!(p.action, 9, "ep{ep} route {route} rider {rider}");
            let exit = w.streaming.plan.routes[route].warp.position;
            assert!((p.position.y - exit[1]).abs() < 30.);
            assert_eq!(w.mission.game.stage_read_status, 1);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_crawl_simultaneous_and_restored() -> Result<()> {
    let mut w = setup(15, true)?;
    w.mission.enemy_control = 1;
    // Entry 33 and entry 36 send the heroes to different rooms in one field.
    place_hero(&mut w, 0, Vec3::new(6850., -2100., -11484.), PI);
    place_hero(&mut w, 1, Vec3::new(22240., -2200., -7825.), 0.);
    let mut ports = [Port::default(), Port::default()];
    for _ in 0..35 {
        tick(&mut w, &mut ports, [crawl(true); 2])?;
    }
    let source = world_state(&w)?;
    let mut saved_ports = ports.clone();
    let play = |w: &mut World, ports: &mut [Port; 2]| -> Result<()> {
        tick(w, ports, [crawl(true); 2])?;
        arrival(w, 0, 4);
        arrival(w, 1, 7);
        for _ in 0..118 {
            tick(w, ports, [crawl(true); 2])?;
        }
        assert_eq!(actor(w, 0).0.actor.action, 9);
        assert_eq!(actor(w, 1).0.actor.action, 9);
        Ok(())
    };
    play(&mut w, &mut ports)?;
    let result = world_state(&w)?;
    w.restore(source.decode::<WorldSnapshot>()?)?;
    play(&mut w, &mut saved_ports)?;
    compare(&w, &result, 15, 153)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_crawl_locked_entry_and_reverse() -> Result<()> {
    for rider in 0..2 {
        let mut w = setup(15, true)?;
        w.mission.enemy_control = 1;
        w.mission.game.shift_locks = 1;
        place_hero(&mut w, rider, Vec3::new(6850., -2100., -11484.), PI);
        let mut ports = [Port::default(), Port::default()];
        let mut pads = [Pad::default(); 2];
        pads[rider] = crawl(true);
        for _ in 0..55 {
            tick(&mut w, &mut ports, pads)?;
        }
        assert_eq!(actor(&w, rider).0.actor.step, 11);
        assert_eq!(w.mission.game.stage_read_status, 1);
        w.mission.game.shift_locks = 0;
        let exit = |route: usize| Vec3::from(w.streaming.plan.routes[route].warp.position);
        let [forward, reverse] = [4, 6].map(exit);
        // A late lead request still needs the hardware background read.
        // Backing up before getting out uses raw event 86, not entry 35.
        for _ in 0..50 {
            tick(&mut w, &mut ports, pads)?;
            if actor(&w, rider).0.actor.position == forward {
                break;
            }
        }
        assert_eq!(actor(&w, rider).0.actor.position, forward);
        pads[rider] = crawl(false);
        for _ in 0..110 {
            tick(&mut w, &mut ports, pads)?;
            if actor(&w, rider).0.actor.position.distance(reverse) < 1. {
                break;
            }
        }
        let p = actor(&w, rider).0;
        assert_eq!((p.actor.action, p.actor.step), (10, 13));
        assert!(p.actor.position.distance(reverse) < 1.);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_swim_passages() -> Result<()> {
    for ep in [7, 8] {
        for rider in 0..2 {
            let mut w = setup(ep, true)?;
            w.mission.enemy_control = 1;
            let east_bank = w.streaming.plan.routes[9].warp;
            place_hero(&mut w, rider, east_bank.position.into(), FRAC_PI_2);
            let other = 1 - rider;
            let before = actor(&w, other).0.actor.position;
            let resident = w.streaming.resident;
            let mut ports = [Port::default(), Port::default()];
            // Start in deep water outside both triggers. Swim across the
            // boundary, then turn around and find the return transition.
            for route in [8, 9] {
                let goal = Vec3::from(w.streaming.plan.routes[route].warp.position);
                for _ in 0..180 {
                    let yaw = actor(&w, rider).1.view().yaw;
                    let mut input = [Pad::default(); 2];
                    input[other].buttons = CIRCLE;
                    input[rider] = super::east(if route == 8 { yaw - PI } else { yaw }, 0);
                    tick(&mut w, &mut ports, input)?;
                    if actor(&w, rider).0.actor.position == goal {
                        break;
                    }
                }
                arrival(&w, rider, route);
                let guard = &actor(&w, other).0.actor;
                assert_eq!(guard.action, 0);
                assert!(guard.position.distance(before) < 2.);
                if rider == 0 {
                    assert_eq!(w.mission.game.stage_read_status, 0x4000);
                } else {
                    assert_eq!(w.mission.game.stage_read_status, 1);
                    assert_eq!(w.streaming.resident, resident);
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_swim_opposite_directions() -> Result<()> {
    let mut w = setup(7, true)?;
    w.mission.enemy_control = 1;
    let mut ports = [Port::default(), Port::default()];
    // Both players are in valid cells but face against each direction mask.
    place_hero(&mut w, 0, Vec3::new(8450., -910., -7587.), -FRAC_PI_2);
    place_hero(&mut w, 1, Vec3::new(4150., -938., -7200.), FRAC_PI_2);
    for _ in 0..20 {
        tick(&mut w, &mut ports, [Pad::default(); 2])?;
    }
    for (rider, event) in [(0, 88), (1, 89)] {
        let p = &actor(&w, rider).0.actor;
        assert_eq!(p.action, 0x5b);
        assert_eq!(w.stage.events[1].lookup(p.position.into()), event);
    }
    assert_eq!(w.mission.game.stage_read_status, 1);
    super::traps::face(&mut w, 0, FRAC_PI_2);
    super::traps::face(&mut w, 1, -FRAC_PI_2);
    tick(&mut w, &mut ports, [Pad::default(); 2])?;
    arrival(&w, 1, 9);
    assert_eq!(w.mission.game.stage_read_status, 4);
    let source = world_state(&w)?;
    let mut saved_ports = ports.clone();
    let finish = |w: &mut World, ports: &mut [Port; 2]| -> Result<()> {
        for _ in 0..40 {
            tick(w, ports, [Pad::default(); 2])?;
        }
        assert_eq!(w.mission.game.stage_read_status, 1);
        for (rider, route) in [(0, 8), (1, 9)] {
            let goal = w.streaming.plan.routes[route].warp.position;
            assert_eq!(actor(w, rider).0.actor.position, Vec3::from(goal));
        }
        Ok(())
    };
    finish(&mut w, &mut ports)?;
    let result = world_state(&w)?;
    w.restore(source.decode::<WorldSnapshot>()?)?;
    finish(&mut w, &mut saved_ports)?;
    compare(&w, &result, 7, 60)
}
