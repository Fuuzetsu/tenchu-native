//! Which callbacks keep the paired actor while the two roots cross an area.
use super::{Control, Hero, Pad, Port, Vec3, World, east, party, place_hero};
use crate::kurenai::checkpoint_tests::world_state;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::Result;
use tenchu_kurenai::{checkpoint::WorldSnapshot, input::CIRCLE};

fn tick(w: &mut World, pads: &[Port; 2], timer: u16) -> Result<()> {
    if w.partner.is_some() {
        w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || timer)
    } else {
        w.tick(&pads[0], Control::default(), &mut || timer)
    }
}

fn roof(coop: bool, timer: u16) -> Result<World> {
    let mut w = party(3, false, 0, Hero::for_episode(3).unwrap(), coop);
    for _ in 0..12 {
        tick(&mut w, &Default::default(), timer)?;
    }
    w.mission.game.judgment = 1;
    Ok(w)
}

fn guard(w: &mut World, x: f32, yaw: f32) -> usize {
    let pos = Vec3::new(x, -1600., -10070.);
    let unit = &mut w.roster.get_mut(0).unwrap().unit;
    assert_eq!(unit.actor.guard.mode, 45);
    unit.model.set_position(pos);
    unit.actor.position = pos;
    unit.actor.stage_position = pos;
    unit.actor.previous_stage_position = pos;
    unit.actor.rotation.y = yaw;
    unit.model.set_direction(unit.actor.rotation);
    unit.actor.update_contact(&mut w.mission.combat, false);
    unit.actor.id
}

fn grab(w: &mut World, hero: usize, timer: u16) -> Result<usize> {
    let id = guard(w, 12026., -FRAC_PI_2);
    place_hero(w, hero, Vec3::new(12090., -1600., -10070.), FRAC_PI_2);
    let mut pads = [Port::default(), Port::default()];
    for t in 0..=5 {
        let mut pad = Pad::default();
        if t == 4 {
            w.mission.master.precaution = 17;
            w.mission.pending_precaution = 17;
            let camera = if hero == 0 {
                &w.camera
            } else {
                &w.partner.as_ref().unwrap().camera
            };
            let (x, y) = (camera.view().yaw - FRAC_PI_2).sin_cos();
            pad = Pad {
                buttons: CIRCLE,
                left: [(127. + 127. * x) as u8, (127. + 127. * y) as u8],
                ..Default::default()
            };
        }
        pads[hero].update(pad);
        tick(w, &pads, timer)?;
        if t >= 4 {
            let actor = if hero == 0 {
                &w.player.actor
            } else {
                &w.partner.as_ref().unwrap().player.actor
            };
            let enemy = &w.roster.get(0).unwrap().unit.actor;
            assert_eq!((actor.action, enemy.action), (0x42, 0x43));
            // Contact in block 2. The attacker's root moves into block 1.
            assert_eq!(
                w.stage
                    .object_visible(actor.position.into(), enemy.stage_position.into()),
                t == 4
            );
        }
    }
    Ok(id)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_grab_across_inactive_area() -> Result<()> {
    let mut w = roof(false, 5)?;
    let id = grab(&mut w, 0, 5)?;
    let idle = Default::default();
    for t in 6..=154 {
        tick(&mut w, &idle, 5)?;
        assert_eq!(w.mission.combat.object(Some(id)).is_some(), t < 15);
        assert!(w.mission.combat.poses.contains_key(&id));
    }
    let enemy = &w.roster.get(0).unwrap().unit.actor;
    assert_eq!(
        (w.player.actor.action, enemy.action, enemy.life),
        (1, 0x43, 150.)
    );
    let frozen = world_state(&w)?;
    place_hero(&mut w, 0, Vec3::new(11750., -1600., -10070.), FRAC_PI_2);
    tick(&mut w, &idle, 5)?;
    assert_eq!(w.mission.combat.object(Some(id)).unwrap().action, 5);

    // Retire the inactive task instead. The model is released on step 2.
    w.restore(frozen.decode::<WorldSnapshot>()?)?;
    assert!(w.roster.kill_enemy(0));
    for step in 0..=2 {
        w.roster.tick_enemy(
            0,
            &w.data,
            &w.stage,
            &mut w.player,
            &mut w.mission,
            &mut || 5,
        )?;
        assert_eq!(w.mission.combat.poses.contains_key(&id), step < 2);
    }
    assert!(w.roster.get(0).is_none());
    Ok(())
}

fn start_throw(w: &mut World, victim: usize) -> Result<usize> {
    w.mission.master.precaution = 17;
    w.mission.pending_precaution = 17;
    let id = guard(w, 11850., -FRAC_PI_2);
    place_hero(w, victim, Vec3::new(11970., -1600., -10070.), FRAC_PI_2);
    for _ in 0..2 {
        tick(w, &Default::default(), 7)?;
    }
    w.roster.get_mut(0).unwrap().unit.actor.change_action(0x38);
    Ok(id)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_throw_damage_after_unlink() -> Result<()> {
    let mut w = roof(false, 7)?;
    let id = start_throw(&mut w, 0)?;
    let idle = Default::default();
    for t in 0..=471 {
        tick(&mut w, &idle, 7)?;
        let enemy = &w.roster.get(0).unwrap().unit.actor;
        match t {
            79 => assert!(enemy.strike.active()),
            80 => assert_eq!((enemy.action, w.player.actor.action), (0x44, 0x45)),
            118 | 160 => {
                assert!(w.mission.combat.object(Some(id)).is_none());
                assert_eq!(enemy.action, 0x44);
                if t == 118 {
                    assert_eq!(w.player.actor.life, 100.);
                } else {
                    assert_eq!(w.player.actor.damage.owner, Some(id));
                    assert!((w.player.actor.life - 65.249).abs() < 0.001);
                }
            }
            _ => (),
        }
    }
    assert_eq!(w.player.actor.action, 1);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_grab_across_blocks() -> Result<()> {
    for (hero, timer) in [(0, 11), (1, 7)] {
        let mut w = roof(true, timer)?;
        place_hero(&mut w, 1 - hero, Vec3::new(11750., -1600., -10070.), 0.);
        let id = grab(&mut w, hero, timer)?;
        if hero == 1 {
            // Make the single strike lethal after the guard has taken the grab.
            let c = &mut w.roster.get_mut(0).unwrap().unit.actor;
            c.life = 5.;
            c.update_contact(&mut w.mission.combat, false);
        }
        let idle = Default::default();
        for t in 6..=273 {
            tick(&mut w, &idle, timer)?;
            let guard = &w.roster.get(0).unwrap().unit.actor;
            assert_eq!(
                w.mission.combat.object(Some(id)).is_some(),
                hero == 0 || t <= 150
            );
            if t == 68 {
                assert_eq!(guard.damage.owner, Some(hero));
                let expected = if hero == 0 { 132.47 } else { 0. };
                assert!((guard.life - expected).abs() < 0.01);
            }
        }
        let guard = &w.roster.get(0).unwrap().unit.actor;
        assert_eq!(guard.action, if hero == 0 { 5 } else { 0x21 });
        assert_eq!(w.mission.evaluation.combat_kills, hero as u16);
        assert_eq!(w.player.actor.action, 1);
        assert_eq!(w.partner.unwrap().player.actor.action, 1);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_throw_across_blocks() -> Result<()> {
    for (victim, life) in [(0, 69.858), (1, 61.474)] {
        let mut w = roof(true, 7)?;
        let other = 1 - victim;
        place_hero(
            &mut w,
            other,
            Vec3::new(12020., -1600., -10560.),
            -FRAC_PI_2,
        );
        let id = start_throw(&mut w, victim)?;
        let mut pads = [Port::default(), Port::default()];
        for t in 0..=481 {
            // Walk into block 1 just before the attack root crosses there.
            pads[other].update(if (65..141).contains(&t) {
                let camera = if other == 0 {
                    &w.camera
                } else {
                    &w.partner.as_ref().unwrap().camera
                };
                east(camera.view().yaw, 0)
            } else {
                Pad::default()
            });
            let sleep = victim == 1 && t == 118;
            if victim == 1 && matches!(t, 118 | 119) {
                w.roster.get_mut(0).unwrap().state.sleep = sleep;
            }
            tick(&mut w, &pads, 7)?;
            let enemy = w.roster.get(0).unwrap();
            let guard = &enemy.unit.actor;
            let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            let actor = heroes[victim];
            let free = heroes[other];
            let active = w.mission.combat.object(Some(id)).is_some();
            assert_eq!(free.life, 100.);
            if (80..=160).contains(&t) {
                assert_eq!((guard.action, actor.action), (0x44, 0x45));
                assert_eq!(guard.target, Some(victim));
                assert_eq!(active, !sleep);
                if active {
                    assert!(w.skin_in_room(tenchu_kurenai::world::SkinActor::Enemy(0), victim));
                }
            }
            match t {
                80 => {
                    let block = |p: Vec3| w.stage.events[0].lookup(p.into());
                    assert_eq!(
                        [guard.position, actor.position, free.position].map(block),
                        [1, 2, 1]
                    );
                }
                118 if sleep => assert_eq!(enemy.state.active_hold, 0),
                160 => {
                    assert_eq!(actor.damage.owner, Some(id));
                    assert!((actor.life - life).abs() < 0.001);
                }
                382 => assert_eq!((guard.action, guard.target), (5, Some(0))),
                481 => {
                    // The pursuit follows only the lead again after recovery.
                    assert_eq!(actor.action, 1);
                    assert_eq!(active, other == 0);
                }
                _ => (),
            }
        }
    }
    Ok(())
}

// EP14's slot 18 stands in block 14. Block 15 has an unobstructed
// camera ray to its last pose, but omits the guard's room from the SMP.
const INSIDE: Vec3 = Vec3::new(5730., -3200., -10750.);
const OUTSIDE: Vec3 = Vec3::new(5296., -3200., -10974.);

fn room_world(ep: u8, coop: bool) -> Result<World> {
    let mut w = party(ep, false, 0, Hero::for_episode(ep).unwrap(), coop);
    let pads = Default::default();
    for _ in 0..6 {
        tick(&mut w, &pads, 7)?;
    }
    w.mission.game.flags = 0;
    w.mission.game.requests.clear();
    w.mission.hit_events.clear();
    Ok(w)
}

pub(crate) fn standing_pair(ep: u8, points: [Vec3; 2], angle: f32) -> Result<World> {
    use tenchu_kurenai::world::ActorEdit;
    let mut w = room_world(ep, true)?;
    for (i, &point) in points.iter().enumerate() {
        let offset = point - points[1 - i];
        super::traps::face(&mut w, i, offset.x.atan2(offset.z) + angle);
        w.edit_actor(i, ActorEdit::Move(point))?;
    }
    for _ in 0..14 {
        tick(&mut w, &Default::default(), 7)?;
    }
    w.mission.game.hidden = false;
    w.mission.game.fade.alpha = 0.;
    Ok(w)
}

pub(crate) fn leave_guard_room(coop: bool, moved: usize) -> Result<World> {
    use tenchu_kurenai::world::ActorEdit;
    let mut w = room_world(14, coop)?;
    let pads = Default::default();
    let position = w.roster.get(18).unwrap().unit.actor.stage_position;
    assert!(w.stage.object_visible(INSIDE.into(), position.into()));
    assert!(!w.stage.object_visible(OUTSIDE.into(), position.into()));
    for point in [INSIDE, OUTSIDE] {
        let player = if moved == 0 {
            &mut w.player
        } else {
            &mut w.partner.as_mut().unwrap().player
        };
        let offset = point - position;
        player.actor.rotation.y = offset.x.atan2(offset.z) + 0.31;
        player.model.set_direction(player.actor.rotation);
        w.edit_actor(moved, ActorEdit::Move(point))?;
        if point == INSIDE {
            for _ in 0..3 {
                tick(&mut w, &pads, 7)?;
            }
        }
    }
    Ok(w)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_room_hold() -> Result<()> {
    use crate::kurenai::checkpoint_tests::compare;
    use tenchu_kurenai::world::{ActorEdit, SkinActor};

    let pads = Default::default();
    let submitted = |w: &World| w.skin_order().any(|actor| actor == SkinActor::Enemy(18));
    for (coop, moved) in [(false, 0), (true, 0), (true, 1)] {
        let mut w = leave_guard_room(coop, moved)?;
        for field in 1..=10 {
            tick(&mut w, &pads, 7)?;
            assert_eq!(w.roster.get(18).unwrap().state.active_hold, 10 - field);
            assert!(submitted(&w));
        }
        let held = world_state(&w)?;
        let camera = w.roster.get(18).unwrap().unit.model.camera_distance_squared;
        for _ in 0..5 {
            tick(&mut w, &pads, 7)?;
            let unit = &w.roster.get(18).unwrap().unit;
            assert_ne!(unit.actor.flags & 0x4000, 0);
            assert!(!submitted(&w));
            assert_eq!(unit.model.camera_distance_squared, camera);
        }
        let inactive = world_state(&w)?;
        w.restore(held.decode()?)?;
        for _ in 0..5 {
            tick(&mut w, &pads, 7)?;
        }
        compare(&w, &inactive, 14, 15)?;
        w.edit_actor(if coop { 1 - moved } else { 0 }, ActorEdit::Move(INSIDE))?;
        tick(&mut w, &pads, 7)?;
        assert!(submitted(&w));
        assert_eq!(w.roster.get(18).unwrap().state.active_hold, 10);
        w.restore(inactive.decode()?)?;
        assert!(!submitted(&w));
    }
    Ok(())
}

pub(crate) fn split_guard_room(moved: usize) -> Result<World> {
    use tenchu_kurenai::world::ActorEdit;
    let mut w = leave_guard_room(true, moved)?;
    // The other hero arrives in the guard's room on the same field.
    let other = if moved == 1 {
        &mut w.player
    } else {
        &mut w.partner.as_mut().unwrap().player
    };
    other.actor.rotation.y = 2.9;
    other.model.set_direction(other.actor.rotation);
    w.edit_actor(1 - moved, ActorEdit::Move(INSIDE))?;
    Ok(w)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_room_independent_holds() -> Result<()> {
    use crate::kurenai::checkpoint_tests::compare;
    use tenchu_kurenai::world::{ActorEdit, SkinActor};

    let pads = Default::default();
    let visible = |w: &World, i| w.skin_in_room(SkinActor::Enemy(18), i);
    for moved in 0..2 {
        let mut w = split_guard_room(moved)?;
        let stay = 1 - moved;
        for _ in 0..6 {
            tick(&mut w, &pads, 7)?;
            assert!(visible(&w, moved) && visible(&w, stay));
        }
        // Two character-pause fields count toward the same hold as the
        // first six active fields, without advancing the guard's action.
        let time = w.roster.get(18).unwrap().unit.actor.time;
        w.mission.game.player_pauses = 1;
        for _ in 7..=8 {
            tick(&mut w, &pads, 7)?;
            assert!(visible(&w, moved) && visible(&w, stay));
            assert_eq!(w.roster.get(18).unwrap().unit.actor.time, time);
        }
        let mid = world_state(&w)?;
        let resume = |w: &mut World| -> Result<()> {
            w.mission.game.player_pauses = 0;
            for field in 9..=11 {
                tick(w, &pads, 7)?;
                assert_eq!(visible(w, moved), field <= 10);
                assert!(visible(w, stay));
                assert_eq!(w.roster.get(18).unwrap().state.active_hold, 10);
                assert!(w.skin_order().any(|a| a == SkinActor::Enemy(18)));
            }
            Ok(())
        };
        resume(&mut w)?;
        let expired = world_state(&w)?;
        w.restore(mid.decode()?)?;
        resume(&mut w)?;
        compare(&w, &expired, 14, 11)?;

        // Overlap both cameras, then leave in the opposite order.
        w.edit_actor(moved, ActorEdit::Move(INSIDE + Vec3::X * 90.))?;
        tick(&mut w, &pads, 7)?;
        assert!(visible(&w, moved) && visible(&w, stay));
        w.edit_actor(stay, ActorEdit::Move(OUTSIDE))?;
        for field in 1..=11 {
            tick(&mut w, &pads, 7)?;
            assert_eq!(visible(&w, stay), field <= 10);
            assert!(visible(&w, moved));
        }
        w.mission.practice.keep_active = true;
        tick(&mut w, &pads, 7)?;
        assert!(visible(&w, moved) && visible(&w, stay));
        w.restore(expired.decode()?)?;
        assert!(visible(&w, stay) && !visible(&w, moved));
    }
    Ok(())
}

fn launch(rider: usize, at: Vec3, distance: f32) -> Result<(World, usize)> {
    use tenchu_kurenai::{input::SQUARE, world::ActorEdit};

    let first = if rider == 0 { Hero::Rin } else { Hero::Ayame };
    let mut w = party(5, false, 0, first, rider == 1);
    let mut pads = [Port::default(), Port::default()];
    for _ in 0..20 {
        tick(&mut w, &pads, 7)?;
    }
    w.mission.game.flags = 0;
    w.mission.enemy_control |= 1;
    w.edit_actor(rider, ActorEdit::Move(at))?;
    place_hero(&mut w, rider, at, 0.);
    let (template, _) = w
        .actor_templates()
        .find(|(_, d)| (1000..5100).contains(&d.category))
        .unwrap();
    let id = w.spawn_actor(template, at - distance * Vec3::Z, 0, &mut || 7)?;
    let c = &mut w.roster.get_mut(id - 0x100).unwrap().unit.actor;
    c.flags |= 0x8000;
    c.change_action(1);
    c.guard.enabled = false;
    c.update_contact(&mut w.mission.combat, false);
    let rin = if rider == 0 {
        &mut w.player
    } else {
        &mut w.partner.as_mut().unwrap().player
    };
    rin.actor.abilities |= 1;
    // The back input branches from the second slash into the launcher.
    for t in 0..=119 {
        pads[rider].update(Pad {
            buttons: if matches!(t, 0 | 12 | 32 | 63) {
                SQUARE
            } else {
                0
            },
            left: if (26..50).contains(&t) {
                [127, 255]
            } else {
                [127; 2]
            },
            ..Default::default()
        });
        tick(&mut w, &pads, 7)?;
    }
    Ok((w, id))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_rin_aerial_pit_pair() -> Result<()> {
    use super::traps::actor;
    use tenchu_kurenai::game::Screen;

    // Pit 51. The victim crosses the limit one field before the attacker.
    for rider in [0, 1] {
        let (mut w, id) = launch(rider, Vec3::new(7138., -1600., -4012.), 120.)?;
        w.mission.difficulty = 0;
        let mut pads = [Port::default(), Port::default()];
        for t in 120..=412 {
            if w.mission.game.screen == Screen::Continue && w.mission.game.prompt_alpha >= 128. {
                pads[0].update(Pad {
                    buttons: CIRCLE,
                    ..Default::default()
                });
            }
            tick(&mut w, &pads, 7)?;
            let rin = &actor(&w, rider).0.actor;
            let guard = &w.roster.get(id - 0x100).unwrap().unit.actor;
            let combat = &w.mission.combat;
            match t {
                179..=181 => {
                    assert_eq!(
                        (rin.action, rin.step, guard.action, guard.step),
                        (0x44, 3, 0x45, 2)
                    );
                    assert!(guard.pitfall && combat.object(Some(id)).is_none());
                    assert_eq!(rin.pitfall, t >= 180);
                    assert_eq!(combat.players[rider].is_none(), t >= 180);
                    assert!(
                        (combat.poses[&id].translation.y - combat.poses[&rider].translation.y)
                            .abs()
                            <= 60.
                    );
                    if t <= 180 {
                        let expected = world_state(&w)?;
                        // Simulate the older checkpoint on the field that
                        // loses the first pose and again after both falls.
                        if rider == 1 || t == 180 {
                            w.mission.combat.poses.remove(&id);
                        }
                        if t == 180 {
                            w.mission.combat.poses.remove(&rider);
                        }
                        w.restore(world_state(&w)?.decode::<WorldSnapshot>()?)?;
                        crate::kurenai::checkpoint_tests::compare(&w, &expected, 5, t)?;
                    }
                }
                222 => assert_eq!((rin.life, guard.life), (0., 0.)),
                304 => assert_eq!(w.mission.game.screen, Screen::Continue),
                412 => {
                    assert_eq!(w.mission.game.screen, Screen::Playing);
                    assert_eq!(
                        (rin.action, rin.pitfall, rin.offset_partner),
                        (1, false, None)
                    );
                    assert!(combat.players[rider].is_some());
                }
                _ => {}
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_rin_aerial_ledge_and_water() -> Result<()> {
    // One unit farther inland the victim lands first. More than 60 units
    // of height difference releases Rin into her airborne damage motion.
    let (mut w, id) = launch(0, Vec3::new(7138., -1600., -4011.), 120.)?;
    let idle = Default::default();
    for _ in 120..=171 {
        tick(&mut w, &idle, 7)?;
    }
    let c = &w.roster.get(id - 0x100).unwrap().unit.actor;
    assert_eq!(
        (w.player.actor.action, c.motion, c.pitfall),
        (0x2c, 144, false)
    );
    assert!(w.player.actor.position.y - c.position.y > 60.);

    // Deep water interrupts both callbacks, a field apart.
    let (mut w, id) = launch(0, Vec3::new(4238., -1100., -2598.), 120.)?;
    for t in 120..=449 {
        tick(&mut w, &idle, 7)?;
        let rin = &w.player.actor;
        let guard = &w.roster.get(id - 0x100).unwrap().unit.actor;
        match t {
            174 => assert_eq!((rin.action, guard.action), (0x44, 0x45)),
            175 => assert_eq!((rin.action, guard.action), (0x44, 0x5e)),
            176 => assert_eq!((rin.action, guard.action), (0x5b, 0x5e)),
            449 => {
                assert_eq!((rin.action, rin.life, guard.life), (0x5b, 100., 0.));
                assert!(!rin.pitfall && !guard.pitfall);
            }
            _ => {}
        }
    }

    for (distance, expected) in [(351., (0x44, 0x45)), (352., (0x3d, 1))] {
        let (w, id) = launch(0, Vec3::new(7138., -1600., -3868.), distance)?;
        let c = &w.roster.get(id - 0x100).unwrap().unit.actor;
        assert_eq!((w.player.actor.action, c.action), expected);
        assert_eq!(c.life == c.maximum_life, distance == 352.);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_room_lock() -> Result<()> {
    use crate::kurenai::checkpoint_tests::compare;
    use tenchu_kurenai::{
        input::R2,
        world::{ActorEdit, SkinActor},
    };

    let lock = |w: &World, i: usize| {
        let (unit, gauge) = if i == 0 {
            (&w.player, &w.mission.lock_gauge)
        } else {
            let p = w.partner.as_deref().unwrap();
            (&p.player, &p.lock_gauge)
        };
        (unit.lock_target.map(|t| t.id), gauge.alpha)
    };
    let alert = |w: &mut World| {
        w.mission.master.precaution = 17;
        w.mission.pending_precaution = 17;
    };
    let held = |w: &mut World, pads: &mut [Port; 2]| {
        for pad in &mut *pads {
            pad.update(Pad {
                buttons: R2,
                ..Default::default()
            });
        }
        tick(w, pads, 7)
    };
    let guard = Some(0x100 + 18);
    let mut solo = leave_guard_room(false, 0)?;
    alert(&mut solo);
    let mut schedule = Vec::new();
    let mut pads = Default::default();
    for _ in 0..45 {
        held(&mut solo, &mut pads)?;
        schedule.push(lock(&solo, 0));
    }
    // The guard's ten-field hold ends after the eleventh player
    // callback. The HUD sees the final pointer one field after release.
    assert_eq!(schedule[10], (guard, 128));
    assert_eq!(schedule[11], (None, 128));
    assert_eq!(schedule[12], (None, 128));
    assert_eq!(schedule[13], (None, 124));
    assert_eq!(schedule[43], (None, 4));
    assert_eq!(schedule[44], (None, 0));
    for moved in 0..2 {
        let mut w = split_guard_room(moved)?;
        let mut pads = Default::default();
        // The other hero entered the guard's room on the same field.
        // Their player callback still sees the preceding inactive field.
        let mut incoming = (None, 0);
        for &expected in &schedule[..11] {
            alert(&mut w);
            held(&mut w, &mut pads)?;
            assert_eq!(lock(&w, moved), expected);
            assert_eq!(lock(&w, 1 - moved), incoming);
            incoming = expected;
        }
        assert!(!w.skin_in_room(SkinActor::Enemy(18), moved));
        assert!(w.skin_in_room(SkinActor::Enemy(18), 1 - moved));
        let boundary = world_state(&w)?;
        let resume = |w: &mut World| -> Result<()> {
            let mut pads = pads.clone();
            for &expected in &schedule[11..] {
                // Stay in acquisition range and make this target eligible
                // again every field, other than the room condition.
                alert(w);
                held(w, &mut pads)?;
                assert_eq!(lock(w, moved), expected);
                assert_eq!(lock(w, 1 - moved), (guard, 128));
            }
            Ok(())
        };
        resume(&mut w)?;
        let faded = world_state(&w)?;
        w.restore(boundary.decode()?)?;
        resume(&mut w)?;
        compare(&w, &faded, 14, 45)?;

        // Re-entry is also sampled by the guard after both players.
        w.edit_actor(moved, ActorEdit::Move(INSIDE + Vec3::X * 90.))?;
        for expected in [None, guard] {
            alert(&mut w);
            held(&mut w, &mut pads)?;
            assert_eq!(lock(&w, moved).0, expected);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_arcana_room_targets() -> Result<()> {
    use super::traps::actor;
    use crate::kurenai::checkpoint_tests::compare;
    use tenchu_kurenai::{
        input::SQUARE,
        world::{ActorEdit, SkinActor},
    };

    let other = 0x100 + 18;
    for (seat, coop) in [(0, false), (0, true), (1, true)] {
        let first = if seat == 0 { Hero::Ayame } else { Hero::Rin };
        let mut w = party(14, false, 0, first, coop);
        let mut pads = [Port::default(), Port::default()];
        for _ in 0..6 {
            tick(&mut w, &pads, 7)?;
        }
        w.mission.game.flags = 0;
        w.mission.enemy_control |= 1;
        w.mission.game.requests.clear();
        w.mission.hit_events.clear();
        w.edit_actor(seat, ActorEdit::Move(OUTSIDE))?;
        if coop {
            w.edit_actor(1 - seat, ActorEdit::Move(INSIDE))?;
        }
        let (template, _) = w
            .actor_templates()
            .find(|(_, d)| (1000..5100).contains(&d.category))
            .unwrap();
        let local = w.spawn_actor(template, OUTSIDE + Vec3::Z * 260., 0, &mut || 7)?;
        let guard = &mut w.roster.get_mut(local - 0x100).unwrap().unit.actor;
        guard.flags |= 0x8000;
        guard.guard.enabled = false;
        guard.change_action(1);
        guard.update_contact(&mut w.mission.combat, false);
        for _ in 0..18 {
            tick(&mut w, &pads, 7)?;
        }
        let ayame = if seat == 0 {
            &mut w.player
        } else {
            &mut w.partner.as_mut().unwrap().player
        };
        ayame.actor.rotation.y = std::f32::consts::PI;
        ayame.model.set_direction(ayame.actor.rotation);
        ayame.actor.abilities |= 0x80;
        let attack = |w: &mut World, pads: &mut [Port; 2], field| {
            let unit = actor(w, seat).0;
            let chain = unit.actor.motion == 142 && unit.model.index == 15;
            pads[seat].update(Pad {
                buttons: if field < 76 || chain { SQUARE } else { 0 },
                ..Default::default()
            });
            tick(w, pads, 7)
        };
        for field in 0..=134 {
            attack(&mut w, &mut pads, field)?;
        }
        // Guard 18 is the preferred target in the shared list, but only
        // the partner can see it. The first victim is still a fallback.
        assert_eq!(w.mission.combat.target(Some(other)).is_some(), coop);
        if coop {
            assert!(!w.skin_in_room(SkinActor::Enemy(18), seat));
        }
        let life = |w: &World| w.roster.get(local - 0x100).unwrap().unit.actor.life;
        let first_hit = life(&w);
        let before = world_state(&w)?;
        let follow = |w: &mut World| -> Result<()> {
            let mut pads = pads.clone();
            attack(w, &mut pads, 135)?;
            let a = &actor(w, seat).0.actor;
            assert_eq!((a.action, a.step, a.target), (0x3d, 2, Some(local)));
            for field in 136..=163 {
                attack(w, &mut pads, field)?;
            }
            assert!(life(w) < first_hit);
            // The return strike crosses the room boundary. The original
            // priority order takes effect again on the next chain.
            assert!(w.skin_in_room(SkinActor::Enemy(18), seat));
            assert_eq!(actor(w, seat).0.actor.target, Some(other));
            Ok(())
        };
        follow(&mut w)?;
        let after = world_state(&w)?;
        w.restore(before.decode()?)?;
        follow(&mut w)?;
        compare(&w, &after, 14, 163)?;
    }
    Ok(())
}

fn boundary_party(ep: u8, seat: usize, coop: bool) -> Result<World> {
    use super::traps::advance;
    let hero = Hero::for_episode(ep).unwrap();
    let mut w = party(
        ep,
        false,
        1,
        if seat == 0 { hero } else { hero.other() },
        coop,
    );
    let pad = Port::default();
    for _ in 0..6 {
        advance(&mut w, seat, &pad)?;
    }
    w.mission.game.flags = 0;
    w.mission.enemy_control |= 1;
    w.mission.game.requests.clear();
    w.mission.hit_events.clear();
    Ok(w)
}

fn across_boundary(
    ep: u8,
    slot: usize,
    outside: Vec3,
    seat: usize,
    coop: bool,
    overlap: bool,
) -> Result<(World, f32)> {
    use super::traps::{advance, face};
    use tenchu_kurenai::world::{ActorEdit, SkinActor};
    let mut w = boundary_party(ep, seat, coop)?;
    let pad = Port::default();
    let guard = w.roster.get(slot).unwrap().unit.actor.stage_position;
    let delta = outside - guard;
    w.edit_actor(seat, ActorEdit::Move(outside))?;
    if coop {
        w.edit_actor(1 - seat, ActorEdit::Move(guard - delta.normalize() * 185.))?;
    }
    if overlap {
        w.edit_actor(0x100 + slot, ActorEdit::Move(outside + Vec3::X * 35.))?;
    }
    for _ in 0..18 {
        advance(&mut w, seat, &pad)?;
    }
    let yaw = delta.x.atan2(delta.z) + 0.6;
    face(&mut w, seat, yaw);
    let id = 0x100 + slot;
    assert_eq!(w.mission.combat.target(Some(id)).is_some(), coop);
    if coop {
        assert!(!w.skin_in_room(SkinActor::Enemy(slot), seat));
        assert!(w.skin_in_room(SkinActor::Enemy(slot), 1 - seat));
        w.restore(world_state(&w)?.decode()?)?;
    }
    Ok((w, yaw))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_room_swing_and_stealth() -> Result<()> {
    use super::traps::{actor, advance};
    use tenchu_kurenai::{input::SQUARE, world::SkinActor};

    // Layout 2 has a guard just beyond the block boundary at each point.
    // Slot 7 can turn the opening swing. Slots 13 and 12 are in kill range.
    for (ep, slot, outside) in [
        (0, 7, Vec3::new(5900., -1802., -11370.)),
        (9, 13, Vec3::new(5040., -1999., -1790.)),
        (17, 12, Vec3::new(2580., -1100., -4800.)),
    ] {
        let mut solo = Vec::new();
        for (seat, coop) in [(0, false), (0, true), (1, true)] {
            let (mut w, yaw) = across_boundary(ep, slot, outside, seat, coop, false)?;
            let mut pad = Port::default();
            let (player, data) = if seat == 0 {
                (&w.player, &w.data)
            } else {
                let p = w.partner.as_ref().unwrap();
                (&p.player, &p.data)
            };
            assert!(player.stealth_target(data, &w.stage, &w.mission).is_none());
            for field in 0..=25 {
                pad.update(Pad {
                    buttons: if field == 0 { SQUARE } else { 0 },
                    ..Default::default()
                });
                advance(&mut w, seat, &pad)?;
                let p = actor(&w, seat).0;
                let victim = &w.roster.get(slot).unwrap().unit.actor;
                let state = (
                    p.actor.action,
                    p.attack.target,
                    p.actor.position,
                    p.actor.rotation.y,
                    victim.life,
                );
                if field == 4 {
                    assert_eq!((state.0, state.1), (0x33, None));
                    assert!((state.3 - yaw).abs() < 0.001);
                }
                if coop {
                    assert_eq!(state, solo[field], "episode {ep} seat {seat} field {field}");
                } else {
                    solo.push(state);
                }
            }
            assert!(w.skin_in_room(SkinActor::Enemy(slot), seat));
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_room_body_contact() -> Result<()> {
    use super::traps::{actor, advance};
    use tenchu_kurenai::world::SkinActor;

    let outside = Vec3::new(2580., -1100., -4800.);
    let mut solo = Vec::new();
    for (seat, coop) in [(0, false), (0, true), (1, true)] {
        let (mut w, _) = across_boundary(17, 12, outside, seat, coop, true)?;
        let mut pad = Port::default();
        // The two cylinders overlap across x=2600. The player crosses
        // during movement. EnemyHitTask sees the guard one field later.
        for field in 0..=9 {
            pad.update(east(actor(&w, seat).1.view().yaw, 0));
            advance(&mut w, seat, &pad)?;
            let p = &actor(&w, seat).0.actor;
            let guard = &w.roster.get(12).unwrap().unit.actor;
            if field < 7 {
                assert_eq!(guard.position, outside + Vec3::X * 35.);
                assert_eq!(p.flags & 0x2000000, 0);
            }
            if coop {
                assert_eq!(w.skin_in_room(SkinActor::Enemy(12), seat), field >= 7);
            }
            assert_eq!(p.last_hit, (field >= 8).then_some(guard.id));
            let state = (p.position, guard.position, p.flags & 0x2000000);
            if coop {
                assert_eq!(state, solo[field], "seat {seat} field {field}");
            } else {
                solo.push(state);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_room_carry() -> Result<()> {
    use super::traps::{actor, advance};
    use tenchu_kurenai::{
        input::R1,
        world::{ActorEdit, SkinActor},
    };

    for (ep, slot, x, z) in [(0, 7, 5900., -11370.), (17, 12, 2580., -4800.)] {
        let id = slot + 0x100;
        for (seat, coop) in [(0, false), (0, true), (1, true)] {
            let mut w = boundary_party(ep, seat, coop)?;
            let guard = w.roster.get(slot).unwrap().unit.actor.stage_position;
            let outside = Vec3::new(x, guard.y, z);
            let direction = (guard - outside).normalize();
            let inside = guard + direction * 185.;
            if coop {
                w.edit_actor(1 - seat, ActorEdit::Move(inside))?;
            }
            w.edit_actor(id, ActorEdit::Move(outside + direction * 35.))?;
            w.edit_actor(seat, ActorEdit::Move(inside + Vec3::Z * 75.))?;
            let idle = Port::default();
            for _ in 0..8 {
                advance(&mut w, seat, &idle)?;
            }
            w.edit_actor(id, ActorEdit::Defeat)?;
            for _ in 0..360 {
                advance(&mut w, seat, &idle)?;
                if w.roster.get(slot).unwrap().unit.actor.action_flags2 & 0x40000000 != 0 {
                    break;
                }
            }
            assert!(w.mission.combat.corpses.ids().any(|i| i == id));
            w.edit_actor(seat, ActorEdit::Move(outside))?;
            let mut pad = Port::default();
            for field in 0..=230 {
                let yaw = actor(&w, seat).1.view().yaw;
                let buttons = match field {
                    20 | 68.. => R1 | CIRCLE,
                    30..48 => 0,
                    _ => R1,
                };
                pad.update(match field {
                    32..46 => east(yaw - std::f32::consts::PI, buttons),
                    155.. => east(yaw, buttons),
                    _ => Pad {
                        buttons,
                        ..Pad::default()
                    },
                });
                advance(&mut w, seat, &pad)?;
                let p = &actor(&w, seat).0.actor;
                if field == 19 {
                    let body = &w.roster.get(slot).unwrap().unit.actor;
                    assert!(p.position.distance(body.position) < p.radius + body.radius);
                    assert_eq!(w.mission.combat.corpses.ids().any(|i| i == id), coop);
                    if coop {
                        assert!(!w.skin_in_room(SkinActor::Enemy(slot), seat));
                        assert!(w.skin_in_room(SkinActor::Enemy(slot), 1 - seat));
                        w.restore(world_state(&w)?.decode()?)?;
                    }
                } else if field == 26 {
                    assert_eq!(p.action, 8);
                    assert_eq!(p.position.x, x);
                    if ep == 17 {
                        break;
                    }
                } else if field == 68 {
                    assert!(p.position.x < x);
                    assert_eq!((p.action, p.damage.target), (0x40, Some(id)));
                } else if field == 230 {
                    assert!(p.position.x > x);
                    assert_eq!((p.action, p.step), (0x40, 5));
                    assert_eq!(w.roster.get(slot).unwrap().unit.actor.position, p.position);
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_paused_guard_room_stealth() -> Result<()> {
    use super::traps::{actor, advance, face};
    use tenchu_kurenai::{
        input::{SQUARE, START},
        pause::Pause,
        world::{ActorEdit, SkinActor},
    };

    for (ep, slot, outside) in [
        (9, 13, Vec3::new(5040., -1999., -1790.)),
        (17, 12, Vec3::new(2580., -1100., -4800.)),
    ] {
        for (seat, coop) in [(0, false), (0, true), (1, true)] {
            let mut w = boundary_party(ep, seat, coop)?;
            let guard = w.roster.get(slot).unwrap().unit.actor.stage_position;
            let delta = outside - guard;
            let inside = guard - delta.normalize() * 185.;
            w.edit_actor(seat, ActorEdit::Move(inside))?;
            if coop {
                w.edit_actor(1 - seat, ActorEdit::Move(inside + Vec3::Z * 120.))?;
            }
            let mut pad = Port::default();
            for _ in 0..18 {
                advance(&mut w, seat, &pad)?;
            }
            w.edit_actor(seat, ActorEdit::Move(outside))?;
            advance(&mut w, seat, &pad)?;
            let frozen = |w: &World| {
                let c = &w.roster.get(slot).unwrap().unit.actor;
                (c.position, c.action, c.time)
            };
            let before = frozen(&w);
            let target = |w: &World| w.mission.combat.target(Some(0x100 + slot)).is_some();
            let mut ui = Pause::default();
            for field in 1..=11 {
                pad.update(Pad {
                    buttons: if field == 1 { START } else { 0 },
                    ..Pad::default()
                });
                assert_eq!(ui.tick(&mut w, &pad, true), None);
                advance(&mut w, seat, &pad)?;
                assert!(w.mission.game.paused);
                assert_eq!(frozen(&w), before);
                // The first field outside was the step before Start.
                assert_eq!(target(&w), coop || field < 10);
                if coop {
                    let skin = SkinActor::Enemy(slot);
                    assert_eq!(w.skin_in_room(skin, seat), field < 10);
                    assert!(w.skin_in_room(skin, 1 - seat));
                }
                if field == 9 {
                    w.restore(world_state(&w)?.decode()?)?;
                }
            }
            pad.update(Pad {
                buttons: START,
                ..Pad::default()
            });
            assert_eq!(ui.tick(&mut w, &pad, true), None);
            advance(&mut w, seat, &pad)?;
            assert!(!w.mission.game.paused);
            face(&mut w, seat, delta.x.atan2(delta.z) + 0.6);
            pad.update(Pad {
                buttons: SQUARE,
                ..Pad::default()
            });
            advance(&mut w, seat, &pad)?;
            // A stale contact starts 0x4d or 0x4f through the wall.
            assert_eq!(actor(&w, seat).0.actor.action, 0x33);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_semimaru_paused_room() -> Result<()> {
    use super::traps::{actor, advance};
    use tenchu_kurenai::{input::TRIANGLE, world::ActorEdit};

    for owner in 0..2 {
        let lead = if owner == 0 { Hero::Ayame } else { Hero::Rin };
        let mut w = party(0, false, 0, lead, true);
        let mut pad = Port::default();
        for _ in 0..60 {
            advance(&mut w, owner, &pad)?;
        }
        w.mission.game.flags = 0;
        let inventory = if owner == 0 {
            &mut w.player.actor.inventory
        } else {
            &mut w.partner.as_mut().unwrap().player.actor.inventory
        };
        *inventory = Default::default();
        assert!(inventory.add(0x274b, 1));
        for t in 0..110 {
            pad.update(Pad {
                buttons: if t == 0 { TRIANGLE } else { 0 },
                ..Pad::default()
            });
            advance(&mut w, owner, &pad)?;
        }
        let id = w.mission.enemies.semimaru.unwrap();
        let inside = actor(&w, owner).0.actor.position;
        let outside = Vec3::new(5900., -1802., -11370.);
        let dog = w.roster.semimaru.as_deref().unwrap();
        assert_eq!(dog.state.active_hold, 10);
        assert!(
            !w.stage
                .object_visible(outside.into(), dog.unit.actor.stage_position.into())
        );
        let remaining = w.mission.semimaru_frames;
        // Rin stays in the original room. Only Ayame owns this task.
        w.edit_actor(owner, ActorEdit::Move(outside))?;
        w.mission.game.paused = true;
        for t in 1..=11 {
            advance(&mut w, owner, &pad)?;
            assert_eq!(w.mission.semimaru_frames, remaining);
            assert_eq!(w.mission.combat.target(Some(id)).is_some(), t <= 10);
        }
        w.edit_actor(owner, ActorEdit::Move(inside))?;
        advance(&mut w, owner, &pad)?;
        assert!(w.mission.combat.target(Some(id)).is_some());
    }
    Ok(())
}
