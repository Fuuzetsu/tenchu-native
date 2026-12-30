#[path = "finale.rs"]
mod finale;

use super::{
    Control, Hero, Pad, Port, Vec3, World, place_hero,
    rounds::arena_with_hero,
    traps::{actor, advance, setup},
    traversal::equip_hook,
};
use crate::kurenai::checkpoint_tests::{compare, world_state};
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::Result;
use tenchu_kurenai::{
    checkpoint::WorldSnapshot,
    input::{R1, START, TRIANGLE},
    results::RoundStatus,
};

fn place(w: &mut World, hero: usize, event: u8) {
    let (p, yaw) = match event {
        80 => ([7430., -1900., -15050.], PI),
        82 => ([7445., -1900., -14700.], 0.),
        88 => ([20800., -2200., -5850.], PI),
        89 => ([850., -900., -6715.], PI),
        90 => ([2656., -800., -2861.], FRAC_PI_2),
        91 => ([953., -900., -6575.], 0.),
        92 => ([2450., -800., -2960.], -FRAC_PI_2),
        93 => ([1100., -600., -1900.], PI),
        _ => unreachable!(),
    };
    assert_eq!(w.stage.events[1].lookup(p), event);
    place_hero(w, hero, p.into(), yaw);
}

fn finish_read(w: &mut World, event: u8) -> Result<()> {
    assert_eq!(w.mission.game.stage_read_status, 4);
    assert_eq!(w.mission.game.flags & 9, 9);
    let base = if w.stage.episode <= 4 { 90 } else { 80 };
    let index = usize::from(event - base);
    let mut arrived = false;
    for _ in 0..60 {
        advance(w, 0, &Port::default())?;
        if !arrived && w.mission.game.stage_read_status == 0x4000 {
            let route = &w.streaming.plan.routes[index];
            let lead = &w.player.actor;
            let other = &actor(w, 1).0.actor;
            assert_eq!(lead.position, Vec3::from(route.warp.position));
            assert!((other.rotation.y - route.warp.yaw).cos() > 0.999);
            assert!((90.0..120.0).contains(&lead.position.distance(other.position)));
            assert!(
                w.stage
                    .object_visible(lead.position.into(), other.position.into())
            );
            assert!(
                w.mission.combat.poses[&other.id]
                    .world_bounds
                    .iter()
                    .all(|b| b.distance(other.position) < 250.)
            );
            for viewer in 0..2 {
                let (player, camera) = actor(w, viewer);
                assert!(!camera.scripted());
                assert!(camera.view().eye.distance(player.actor.position) < 600.);
                assert!(camera.view().target.distance(player.actor.position) < 200.);
            }
            for block in &route.blocks {
                assert_eq!(w.streaming.resident.block(block.bank), Some(block.block));
            }
            arrived = true;
        }
        if w.mission.game.stage_read_status == 1 {
            break;
        }
    }
    assert!(arrived);
    assert_eq!(w.mission.game.stage_read_status, 1);
    assert_eq!(w.mission.game.flags & 9, 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_return_reads() -> Result<()> {
    for ep in [15, 16, 17] {
        let mut w = setup(ep, true)?;
        w.mission.enemy_control = 1;
        let gates: &[u8] = if ep == 15 {
            &[80, 82]
        } else {
            // The lead owns the one-way approach and the arena. Even an
            // upper gate needs the right entry bank before P2 can lead.
            for event in [88, 90, 93] {
                place(&mut w, 1, event);
                advance(&mut w, 1, &Port::default())?;
                assert_eq!(w.mission.game.stage_read_status, 1);
                assert_eq!(w.streaming.landscape, 0);
            }
            place(&mut w, 0, 88);
            advance(&mut w, 0, &Port::default())?;
            finish_read(&mut w, 88)?;
            &[89, 91, 90, 92]
        };
        for &event in gates {
            place(&mut w, 1, event);
            advance(&mut w, 1, &Port::default())?;
            let lead = w.stage.events[1].lookup(w.player.actor.position.into());
            assert_eq!(w.streaming.event, lead as i8);
            if lead == event {
                // Route 89 can leave both players in the return cell.
                let facing = w.player.model.rotation.y - actor(&w, 1).0.model.rotation.y;
                assert!(facing.cos() < 0.);
            }
            assert_eq!(w.streaming.landscape, 0);
            if ep == 17 && event == 92 {
                let source = world_state(&w)?;
                finish_read(&mut w, event)?;
                let result = world_state(&w)?;
                w.restore(source.decode::<WorldSnapshot>()?)?;
                finish_read(&mut w, event)?;
                compare(&w, &result, 17, 36)?;
            } else {
                finish_read(&mut w, event)?;
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_during_lead_grab() -> Result<()> {
    let mut w = setup(15, true)?;
    super::events::grab(&mut w, 0, 1);
    place(&mut w, 1, 80);
    advance(&mut w, 1, &Port::default())?;
    assert_eq!(w.mission.game.stage_read_status, 1);
    assert_eq!(w.player.actor.action, 0x42);
    for _ in 0..220 {
        advance(&mut w, 1, &Port::default())?;
        if w.mission.game.stage_read_status == 4 {
            break;
        }
    }
    assert!(w.player.actor.offset_partner.is_none());
    assert!(w.roster.get(1).unwrap().unit.actor.offset_partner.is_none());
    finish_read(&mut w, 80)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_during_lead_hook() -> Result<()> {
    let mut w = setup(15, true)?;
    w.mission.enemy_control = 1;
    equip_hook(&mut w, 0);
    let mut ports = [Port::default(), Port::default()];
    for field in 0..180 {
        if field == 30 {
            // Approach event 80 from the courtyard until the wall stops us.
            place_hero(&mut w, 1, Vec3::new(7430., -1900., -15130.), PI);
        }
        ports[0].update(Pad {
            buttons: if field < 140 { TRIANGLE } else { 0 },
            ..Pad::default()
        });
        ports[1].update(if (30..140).contains(&field) {
            super::east(actor(&w, 1).1.view().yaw + FRAC_PI_2, 0)
        } else {
            Pad::default()
        });
        w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
        if field < 140 {
            assert_eq!(w.mission.game.stage_read_status, 1);
            if field >= 80 {
                let p = actor(&w, 1).0.actor.position;
                assert_eq!(w.stage.events[1].lookup(p.into()), 80);
                assert!((-15000.0..-14990.0).contains(&p.z));
                assert_eq!((w.player.actor.action, w.player.actor.step), (0x61, 3));
            }
        } else if w.mission.game.stage_read_status == 4 {
            break;
        }
    }
    assert_ne!(w.player.actor.action, 0x61);
    finish_read(&mut w, 80)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_reused_arena_cells() -> Result<()> {
    for ep in [22, 30, 31, 33, 34, 35, 36, 37, 38, 39] {
        let mut w = arena_with_hero(ep, Hero::Ayame);
        assert!(w.streaming.plan.routes.is_empty());
        let resident = w.streaming.resident;
        if matches!(ep, 22 | 33 | 34) {
            // STG20 has STG01's G entrance but no route table.
            let gate = [12150., -1600., -10850.];
            assert_eq!(w.stage.events[1].lookup(gate), 91);
            place_hero(&mut w, 1, gate.into(), FRAC_PI_2);
        } else if matches!(ep, 30 | 31 | 38 | 39) {
            // STG25 and STG26 retain the STG07 cell numbers.
            place(&mut w, 1, 90);
        }
        for _ in 0..4 {
            advance(&mut w, 1, &Port::default())?;
        }
        assert_eq!(w.mission.game.stage_read_status, 1);
        assert_eq!(w.streaming.resident, resident);
        assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
    }
    Ok(())
}

fn approach(w: &mut World, event: u8) -> Result<()> {
    let (point, yaw) = match event {
        80 if matches!(w.stage.episode, 5 | 6) => ([9400., -2000., -285.], -FRAC_PI_2),
        81 if matches!(w.stage.episode, 5 | 6) => ([11220., -1600., -4460.], -FRAC_PI_2),
        90 => ([5620., -1802., -11320.], -FRAC_PI_2),
        91 => ([6290., -1802., -11320.], FRAC_PI_2),
        80 => ([4700., -1300., -9718.], FRAC_PI_2),
        81 => ([4200., -1300., -9718.], -FRAC_PI_2),
        _ => unreachable!(),
    };
    place_hero(w, 1, point.into(), yaw);
    let mut port = Port::default();
    for _ in 0..30 {
        let heading = actor(w, 1).1.view().yaw;
        port.update(super::east(
            if yaw > 0. { heading - PI } else { heading },
            0,
        ));
        advance(w, 1, &port)?;
        assert!(!w.streaming.load_pause);
        if w.mission.game.stage_read_status == 4 {
            break;
        }
    }
    let partner = actor(w, 1).0.actor.position;
    assert_eq!(w.stage.events[1].lookup(partner.into()), event);
    finish_read(w, event)?;
    // An obsolete prefetch can evict a new bank after the fade.
    let resident = w.streaming.resident;
    for _ in 0..10 {
        advance(w, 0, &Port::default())?;
        assert_eq!(w.mission.game.stage_read_status, 1);
        assert!(!w.mission.game.paused);
        assert_eq!(w.streaming.resident, resident);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_prefetch_overlap() -> Result<()> {
    // P1 remains on an active prefetch or completion strip. P2 runs
    // into each direction of the same gate after its banks have loaded.
    for (ep, cell, point, gates) in [
        (0, 1, [3150., -500., -11050.], [90, 91]),
        (0, 100, [1050., -1200., -10500.], [90, 91]),
        (1, 104, [8150., -1300., -9410.], [91, 90]),
        (7, 13, [18300., -1300., -1250.], [80, 81]),
    ] {
        let mut w = setup(ep, true)?;
        w.mission.enemy_control = 1;
        place_hero(&mut w, 0, point.into(), 0.);
        assert_eq!(w.stage.events[1].lookup(point), cell);
        for event in gates {
            approach(&mut w, event)?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_after_local_passage() -> Result<()> {
    for ep in [7, 8, 15] {
        let mut w = setup(ep, true)?;
        w.mission.enemy_control = 1;
        let before = w.streaming.resident;
        let swim = ep != 15;
        let (entry, heading, route) = if swim {
            (w.streaming.plan.routes[9].warp.position, FRAC_PI_2, 8)
        } else {
            ([9950., -1400., -15260.], PI, 1)
        };
        place_hero(&mut w, 1, entry.into(), heading);
        let goal = Vec3::from(w.streaming.plan.routes[route].warp.position);
        let mut port = Port::default();
        for _ in 0..170 {
            port.update(if swim {
                super::east(actor(&w, 1).1.view().yaw - PI, 0)
            } else {
                Pad {
                    buttons: R1,
                    left: [127, 1],
                    ..Pad::default()
                }
            });
            advance(&mut w, 1, &port)?;
            if actor(&w, 1).0.actor.position == goal {
                break;
            }
        }
        assert_eq!(actor(&w, 1).0.actor.position, goal);
        assert_eq!(w.streaming.resident, before);
        // At the land exit in P2's room the destination is already
        // resident for P1. The party still needs to cross the wall.
        let event = if swim {
            place_hero(&mut w, 1, Vec3::new(4330., -1300., -9718.), -FRAC_PI_2);
            81
        } else {
            place(&mut w, 1, 82);
            82
        };
        for _ in 0..5 {
            advance(&mut w, 1, &Port::default())?;
            if w.mission.game.stage_read_status == 4 {
                break;
            }
        }
        finish_read(&mut w, event)?;
        assert_eq!(w.streaming.resident, before);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_before_pursuit() -> Result<()> {
    use tenchu_kurenai::cutscene::Phase;

    for ep in [3, 4] {
        let mut w = super::load(ep, true);
        for _ in 0..40 {
            advance(&mut w, 0, &Port::default())?;
        }
        w.mission.enemy_control = 1;
        let gate = [12155., -1600., -10850.];
        assert_eq!(w.stage.events[1].lookup(gate), 91);
        assert_eq!(
            w.stage.events[1].lookup(w.streaming.plan.routes[1].warp.position),
            b'G'
        );
        place_hero(&mut w, 1, gate.into(), FRAC_PI_2);
        advance(&mut w, 1, &Port::default())?;
        if ep == 3 {
            // G starts the pursuit with a scene load. Only P1 can
            // take this gate in the preceding episode.
            assert_eq!(w.mission.game.stage_read_status, 1);
            place_hero(&mut w, 1, Vec3::new(12300., -1520., -10850.), 0.);
            place_hero(&mut w, 0, gate.into(), FRAC_PI_2);
            advance(&mut w, 0, &Port::default())?;
            assert_eq!(w.mission.game.stage_read_status, 4);
            assert_ne!(w.mission.game.cutscene_status & 0x100, 0);
            for _ in 0..90 {
                advance(&mut w, 0, &Port::default())?;
                if w.story.as_ref().unwrap().director.phase == Phase::Playing {
                    break;
                }
            }
            let director = &w.story.as_ref().unwrap().director;
            assert_eq!((director.phase, director.scene), (Phase::Playing, 3));
            continue;
        }

        finish_read(&mut w, 91)?;
        // The boss arena on this map still has its own lead-only read.
        let arena = [4410., -1150., -6350.];
        assert_eq!(w.stage.events[1].lookup(arena), 92);
        place_hero(&mut w, 1, arena.into(), PI);
        advance(&mut w, 1, &Port::default())?;
        assert_eq!(w.mission.game.stage_read_status, 1);
        assert_eq!(w.streaming.event, b'G' as i8);
        place_hero(&mut w, 1, Vec3::new(12030., -1600., -10750.), -FRAC_PI_2);
        advance(&mut w, 1, &Port::default())?;
        finish_read(&mut w, 90)?;
        let director = &w.story.as_ref().unwrap().director;
        assert_eq!((director.phase, director.scene), (Phase::Waiting, 0));
        assert_eq!(w.mission.game.cutscene_status, 0);
    }
    Ok(())
}

pub(super) fn scene_tick(w: &mut World, port: &mut Port, field: usize) -> Result<()> {
    port.update(Pad {
        buttons: if field % 4 == 1 { START } else { 0 },
        ..Pad::default()
    });
    advance(w, 0, port)
}

fn opening(ep: u8) -> Result<World> {
    opening_as(ep, Hero::for_episode(ep).unwrap(), 1)
}

fn opening_as(ep: u8, lead: Hero, difficulty: i16) -> Result<World> {
    let mut mission = super::Mission::new(ep.into(), difficulty);
    if lead != Hero::for_episode(ep).unwrap() {
        mission.mode = tenchu_kurenai::mission::GameMode::AllMissions;
    }
    let mut w = super::mission_party(mission, true, 0, lead, true);
    let mut port = Port::default();
    for field in 0..42 {
        scene_tick(&mut w, &mut port, field)?;
    }
    assert_eq!(w.mission.game.flags & 9, 0);
    assert_eq!(w.mission.game.judgment, 1);
    w.mission.enemy_control = 1;
    Ok(w)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_two_floors() -> Result<()> {
    for ep in [5, 6] {
        let mut w = opening(ep)?;
        if ep == 6 {
            place_hero(&mut w, 1, Vec3::new(9520., -2000., -305.), -FRAC_PI_2);
            advance(&mut w, 1, &Port::default())?;
            let g = &w.mission.game;
            assert_eq!(g.episode_step, 3);
            assert_ne!(g.cutscene_status & 4, 0);
            assert_eq!(g.stage_read_status, 1);
            let boss = g.targets[0].unwrap();
            w.roster.get_mut(boss).unwrap().unit.actor.action_flags |= 0x20;
        }
        // Both thresholds face east. The return must still run when
        // all four requested blocks are already present.
        approach(&mut w, 80)?;
        let lower = w.player.actor.position.y;
        assert_eq!(w.mission.game.judgment, if ep == 6 { 2 } else { 1 });
        approach(&mut w, 81)?;
        assert!((lower - w.player.actor.position.y - 400.).abs() < 1.);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_elimination_lock() -> Result<()> {
    let mut w = opening(2)?;
    let west = Vec3::new(6140., -1802., -11220.);
    let east = Vec3::new(5730., -1802., -11220.);
    for (point, yaw, event) in [(west, FRAC_PI_2, 91), (east, -FRAC_PI_2, 90)] {
        place_hero(&mut w, 1, point, yaw);
        advance(&mut w, 1, &Port::default())?;
        finish_read(&mut w, event)?;
    }

    // The last defeat closes the ordinary gate before the chapter
    // controller starts the message delay and its forced move to G.
    w.mission.enemy_control = 1;
    for i in 0..w.roster.slot_count() {
        if let Some(guard) = w.roster.get_mut(i) {
            guard.unit.actor.life = 0.;
            guard.unit.actor.action_flags |= 0x20;
        }
    }
    place_hero(&mut w, 1, west, FRAC_PI_2);
    for _ in 0..180 {
        advance(&mut w, 1, &Port::default())?;
        assert_eq!(w.mission.game.judgment, 2);
        assert_eq!(w.mission.game.stage_read_status, 1);
    }
    advance(&mut w, 0, &Port::default())?;
    assert_eq!(w.mission.game.stage_read_status, 4);
    assert_eq!(w.mission.game.stage_events & 3, 3);
    for _ in 0..40 {
        advance(&mut w, 0, &Port::default())?;
        if w.mission.game.stage_read_status == 1 {
            break;
        }
    }
    let goal = w.streaming.plan.routes[4].warp.position;
    assert_eq!(w.stage.events[1].lookup(goal), b'G');
    assert_eq!(w.player.actor.position.to_array(), goal);
    assert!(actor(&w, 1).0.actor.position.distance(goal.into()) < 120.);
    Ok(())
}

fn final_guard(w: &mut World, owner: usize, slot: usize, item: i16, life: f32) {
    for i in 0..w.roster.slot_count() {
        if i != slot {
            w.roster.kill_enemy(i);
        }
    }
    let guard = &mut w.roster.get_mut(slot).unwrap().unit.actor;
    guard.life = life;
    let spot = guard.position + Vec3::Z * 200.;
    place_hero(w, owner, spot, 0.);
    super::scoring::equip(w, owner, item);
}

fn item_and_gate(
    w: &mut World,
    owner: usize,
    ports: &mut [Port; 2],
    field: usize,
    walk: usize,
) -> Result<()> {
    let walker = 1 - owner;
    ports[owner].update(Pad {
        buttons: if field == 10 { TRIANGLE } else { 0 },
        ..Pad::default()
    });
    ports[walker].update(if field >= walk {
        super::east(actor(w, walker).1.view().yaw - PI, 0)
    } else {
        Pad::default()
    });
    w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
}

fn finish_elimination(w: &mut World, slot: usize) -> Result<()> {
    for _ in 0..600 {
        advance(w, 0, &Port::default())?;
        let g = &w.mission.game;
        if g.episode_step == 6 && g.stage_read_status == 1 {
            break;
        }
    }
    let goal = w.streaming.plan.routes[4].warp.position;
    assert_eq!(w.player.actor.position.to_array(), goal);
    assert_ne!(
        w.roster.get(slot).unwrap().unit.actor.action_flags & 0x20,
        0
    );
    assert_eq!(w.mission.game.episode_step, 6);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_on_last_hit() -> Result<()> {
    for (lead, owner, late) in [
        (Hero::Rin, 0, 0),
        (Hero::Rin, 1, 0),
        (Hero::Ayame, 0, 0),
        (Hero::Ayame, 1, 0),
        (Hero::Rin, 0, 1),
    ] {
        // Keep the final guard on his EP2 placement. The other hero is
        // twenty walking fields from event 91 in a different room.
        let mut w = opening_as(2, lead, 1)?;
        final_guard(&mut w, owner, 9, 0x2738, 10.);
        let walker = 1 - owner;
        place_hero(&mut w, walker, Vec3::new(6290., -1802., -11320.), FRAC_PI_2);
        let hit = 75 + (lead as usize ^ owner);
        let start = hit - 19 + late;
        let mut ports = [Port::default(), Port::default()];
        for field in 0..=hit + 1 {
            item_and_gate(&mut w, owner, &mut ports, field, start)?;
            if field == hit {
                let c = &w.roster.get(9).unwrap().unit.actor;
                assert_eq!((c.life, c.action, c.damage.owner), (0., 0x2c, Some(owner)));
                assert_eq!(c.action_flags & 0x20, 0);
                assert_eq!(w.mission.game.judgment, 1);
            }
        }
        assert_eq!(w.mission.game.judgment, 2);
        if late == 0 {
            let snapshot = world_state(&w)?;
            w.restore(snapshot.decode::<WorldSnapshot>()?)?;
            assert_eq!(w.mission.game.stage_read_status, 4);
            for _ in 0..40 {
                advance(&mut w, 0, &Port::default())?;
                if w.mission.game.stage_read_status == 0x4000 {
                    break;
                }
            }
            assert_eq!(w.mission.game.stage_read_status, 0x4000);
            assert_eq!(
                w.player.actor.position.to_array(),
                w.streaming.plan.routes[1].warp.position
            );
            let c = &w.roster.get(9).unwrap().unit.actor;
            assert!(
                !w.stage
                    .object_visible(w.player.actor.position.into(), c.position.into())
            );
            assert_eq!(c.action_flags & 0x20, 0);
            let snapshot = world_state(&w)?;
            w.restore(snapshot.decode::<WorldSnapshot>()?)?;
        } else {
            // Crossing a field later respects the original gate lock.
            assert_eq!(w.mission.game.stage_read_status, 1);
        }
        finish_elimination(&mut w, 9)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_before_last_poison_tick() -> Result<()> {
    for (owner, walk) in [(0, 301), (1, 301), (0, 296)] {
        let mut w = opening(2)?;
        final_guard(&mut w, owner, 9, 0x2716, 5.);
        place_hero(
            &mut w,
            1 - owner,
            Vec3::new(6290., -1802., -11320.),
            FRAC_PI_2,
        );
        // An alert guard survives the dart and its first poison reaction.
        let e = w.roster.get_mut(9).unwrap();
        e.unit.actor.flags |= 0x80008000;
        e.unit.actor.target = Some(owner);
        e.unit.actor.behavior_state = 17;
        e.unit.actor.rotation.y = PI;
        e.unit.model.set_direction(e.unit.actor.rotation);
        e.unit.actor.change_action(1);
        w.mission.master.precaution = 17;
        w.mission.master.frames = 600;
        w.mission.pending_precaution = 17;

        let mut ports = [Port::default(), Port::default()];
        for field in 0..=344 - owner {
            item_and_gate(&mut w, owner, &mut ports, field, walk)?;
            if field == walk + 36 {
                let guard = w.roster.get(9).unwrap();
                assert_eq!(w.mission.game.stage_read_status, 0x4000);
                assert_eq!(guard.state.active_hold, 9);
                assert_eq!(guard.unit.actor.poison_owner, Some(owner));
                assert!(guard.unit.actor.life >= 1.);
            }
        }
        let guard = w.roster.get(9).unwrap();
        let c = &guard.unit.actor;
        assert_eq!(w.mission.game.episode_step, 2);
        if walk == 296 {
            // Five fields earlier the guard leaves the active set before
            // the next dose. The team can still go back to his room.
            assert_eq!(guard.state.active_hold, 0);
            assert_ne!(c.flags & 0x4000, 0);
            assert!(c.life >= 1.);
            assert_eq!(w.mission.game.judgment, 1);
        } else {
            assert!(guard.state.active_hold > 0);
            assert_eq!((c.life, c.action, c.damage.owner), (0., 0x26, Some(owner)));
            assert_eq!(c.action_flags & 0x20, 0);
            // The game controller observes the last death next field.
            let state = world_state(&w)?;
            w.restore(state.decode::<WorldSnapshot>()?)?;
            finish_elimination(&mut w, 9)?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_after_continue() -> Result<()> {
    use tenchu_kurenai::input::CIRCLE;

    for lead in [Hero::Rin, Hero::Ayame] {
        let mut w = opening_as(2, lead, 0)?;
        final_guard(&mut w, 1, 8, 0x2738, 10.);
        place_hero(&mut w, 0, Vec3::new(5620., -1802., -11320.), 0.);
        w.player.actor.life = 1.;
        super::scoring::equip(&mut w, 0, 10005);

        // P1's explosion is lethal. P2 can still cast the scroll before
        // the prompt opens, leaving the final guard in a distant room.
        let mut ports = [Port::default(), Port::default()];
        for field in 0..650 {
            let confirm = w.mission.game.prompt_alpha >= 128.;
            ports[0].update(Pad {
                buttons: if field == 10 {
                    TRIANGLE
                } else if confirm {
                    CIRCLE
                } else {
                    0
                },
                ..Pad::default()
            });
            ports[1].update(Pad {
                buttons: if field == 195 { TRIANGLE } else { 0 },
                ..Pad::default()
            });
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
            if w.mission.score.continues != 0 {
                break;
            }
        }
        assert_eq!(w.mission.score.continues, 1);
        let c = &w.roster.get(8).unwrap().unit.actor;
        assert_eq!(
            (c.life, c.damage.owner, c.action_flags & 0x20),
            (0., Some(1), 0)
        );
        for rider in 0..2 {
            let position = actor(&w, rider).0.actor.position;
            assert!(!w.stage.object_visible(position.into(), c.position.into()));
        }
        let snapshot = world_state(&w)?;
        w.restore(snapshot.decode::<WorldSnapshot>()?)?;
        finish_elimination(&mut w, 8)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_after_first_battle() -> Result<()> {
    for ep in [7, 8] {
        let mut w = opening(ep)?;
        place_hero(&mut w, 0, Vec3::new(4570., -1300., -9718.), FRAC_PI_2);
        advance(&mut w, 0, &Port::default())?;
        finish_read(&mut w, 80)?;
        let locked = Vec3::new(3730., -1300., -5360.);
        assert_eq!(w.stage.events[1].lookup(locked.into()), 82);
        place_hero(&mut w, 1, locked, -FRAC_PI_2);
        advance(&mut w, 1, &Port::default())?;
        assert_eq!(w.mission.game.stage_read_status, 1);
        assert_eq!(w.streaming.resident.block(6), Some(6));

        // P1 starts scene 1. The boss threshold starts scene 2, which
        // requests a point-free read before restoring both heroes.
        place_hero(&mut w, 0, Vec3::new(2600., -1300., -7100.), 0.);
        let mut port = Port::default();
        let mut battle = false;
        let mut read = false;
        for field in 0..140 {
            scene_tick(&mut w, &mut port, field)?;
            let g = &w.mission.game;
            if g.episode_step == 3 && !battle {
                assert_eq!(g.judgment, 2);
                assert_ne!(g.cutscene_status & 4, 0);
                assert_eq!(g.stage_read_status, 1);
                let boss = g.targets[0].unwrap();
                w.roster.get_mut(boss).unwrap().unit.actor.life = 25.;
                battle = true;
            }
            if g.stage_read_status == 4 {
                assert_eq!(w.story.as_ref().unwrap().director.scene, 2);
                assert_ne!(g.cutscene_status & 1, 0);
                read = true;
            }
            if g.judgment == 3 && g.cutscene_status == 0 {
                break;
            }
        }
        assert!(battle && read);
        assert_eq!(w.mission.game.judgment, 3);
        assert_eq!(w.streaming.resident.block(6), Some(7));

        for (event, point, yaw) in [
            (83, Vec3::new(3160., -1300., -2520.), FRAC_PI_2),
            (82, locked, -FRAC_PI_2),
        ] {
            place_hero(&mut w, 1, point, yaw);
            advance(&mut w, 1, &Port::default())?;
            finish_read(&mut w, event)?;
            assert_eq!(w.mission.game.judgment, 3);
        }
    }
    Ok(())
}

fn spy_wing(hero: Hero, timer: u16) -> Result<World> {
    use tenchu_kurenai::mission::GameMode;
    let mut w = super::party(16, true, 0, hero, true);
    if hero != Hero::for_episode(16).unwrap() {
        w.mission.mode = GameMode::AllMissions;
    }
    let mut port = Port::default();
    port.digital.held = START;
    for _ in 0..40 {
        w.tick_coop(
            [&port, &Port::default()],
            [Control::default(); 2],
            &mut || timer,
        )?;
    }
    w.mission.enemy_control = 1;
    place(&mut w, 1, 89);
    advance(&mut w, 1, &Port::default())?;
    finish_read(&mut w, 89)?;
    Ok(w)
}

fn skip_spy(w: &mut World, scene: usize) -> Result<()> {
    use tenchu_kurenai::cutscene::Phase;
    let mut port = Port::default();
    port.digital.held = START;
    let mut played = false;
    for _ in 0..120 {
        advance(w, 0, &port)?;
        let d = &w.story.as_ref().unwrap().director;
        assert_eq!(d.scene, scene);
        if d.phase == Phase::Waiting && played {
            break;
        }
        assert_eq!(w.mission.game.stage_read_status, 1);
        played |= d.phase == Phase::Playing;
    }
    let d = &w.story.as_ref().unwrap().director;
    assert!(played);
    assert_eq!(d.phase, Phase::Waiting);
    assert_eq!(w.mission.game.stage_read_status, 4);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_during_spy_return() -> Result<()> {
    // The timer selects the two far-side Beniya placements.
    for (hero, timer, scene) in [(Hero::Rin, 34129, 7), (Hero::Ayame, 17435, 8)] {
        let mut w = spy_wing(hero, timer)?;
        place(&mut w, 0, 93);
        advance(&mut w, 0, &Port::default())?;
        assert_eq!(w.streaming.event, 93);
        assert_eq!(w.mission.game.stage_read_status, 1);

        let spy = w.objects.spy.as_ref().unwrap().model.translation;
        place_hero(&mut w, 1, spy, 0.);
        advance(&mut w, 1, &Port::default())?;
        assert_ne!(w.mission.game.stage_events & 0xf0, 0);
        skip_spy(&mut w, scene)?;
        let mut port = Port::default();
        port.digital.held = START;
        for _ in 0..160 {
            advance(&mut w, 0, &port)?;
            if w.mission.game.episode_step == 3 {
                break;
            }
        }
        let g = &w.mission.game;
        assert_eq!((g.judgment, g.episode_step, g.stage_read_status), (3, 3, 1));
        assert_ne!(g.cutscene_status & 4, 0);
        assert_eq!(w.story.as_ref().unwrap().director.scene, 1);
        assert!(w.partner.as_ref().unwrap().visible);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_gate_during_spy_fade() -> Result<()> {
    use tenchu_kurenai::{cutscene::Phase, input::SQUARE};
    for (hero, z) in [(Hero::Rin, -6435.), (Hero::Ayame, -6444.)] {
        let mut w = spy_wing(hero, 17435)?;
        let spy = w.objects.spy.as_ref().unwrap().model.translation;
        // A standing attack carries P1 across the z = -6500 boundary
        // just as the spy's fade ends. No movement input after contact.
        place_hero(&mut w, 0, Vec3::new(853., -900., z), 0.);
        place_hero(&mut w, 1, spy, 0.);
        let mut port = Port::default();
        port.update(Pad {
            buttons: SQUARE,
            ..Pad::default()
        });
        advance(&mut w, 0, &port)?;
        assert_eq!(w.mission.game.stage_events & 0xf0, 0x80);
        assert_ne!(w.streaming.event, 91);
        for _ in 0..18 {
            advance(&mut w, 0, &Port::default())?;
        }
        assert_eq!(w.story.as_ref().unwrap().director.phase, Phase::ReadSound);
        assert_eq!(w.streaming.event, 91);
        assert_eq!(w.mission.game.stage_read_status, 1);
        skip_spy(&mut w, 8)?;
        finish_read(&mut w, 91)?;
    }

    // A gate already accepted before the spy task is still first.
    let mut w = spy_wing(Hero::Rin, 17435)?;
    let spy = w.objects.spy.as_ref().unwrap().model.translation;
    place(&mut w, 0, 91);
    place_hero(&mut w, 1, spy, 0.);
    let mut port = Port::default();
    advance(&mut w, 1, &port)?;
    assert_eq!(w.mission.game.stage_read_status, 4);
    assert_eq!(w.mission.game.stage_events & 0xf0, 0x80);
    port.digital.held = START;
    for _ in 0..120 {
        advance(&mut w, 0, &port)?;
        if w.story.as_ref().unwrap().director.phase == Phase::Waiting {
            break;
        }
    }
    assert_eq!(w.mission.game.judgment, 2);
    assert_eq!(w.mission.game.stage_read_status, 1);
    assert_eq!(
        w.player.actor.position,
        Vec3::from(w.streaming.plan.routes[11].warp.position)
    );
    Ok(())
}
