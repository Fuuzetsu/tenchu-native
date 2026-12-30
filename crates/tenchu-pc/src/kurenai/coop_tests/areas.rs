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
