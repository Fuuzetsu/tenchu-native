//! Which callbacks keep the paired actor while the two roots cross an area.
use super::{Control, Hero, Pad, Port, Vec3, World, party, place_hero};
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

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_throw_damage_after_unlink() -> Result<()> {
    let mut w = roof(false, 7)?;
    w.mission.master.precaution = 17;
    w.mission.pending_precaution = 17;
    let id = guard(&mut w, 11850., -FRAC_PI_2);
    place_hero(&mut w, 0, Vec3::new(11970., -1600., -10070.), FRAC_PI_2);
    let idle = Default::default();
    for _ in 0..2 {
        tick(&mut w, &idle, 7)?;
    }
    w.roster.get_mut(0).unwrap().unit.actor.change_action(0x38);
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
