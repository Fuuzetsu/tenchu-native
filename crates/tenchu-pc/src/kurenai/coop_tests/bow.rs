use super::{
    Hero, Pad, Port, Vec3, World, party,
    pickup::dropped_weapon,
    place_hero,
    traps::{actor, advance},
};
use crate::kurenai::checkpoint_tests::{compare, world_state};
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::Result;
use tenchu_kurenai::{
    camera::Camera,
    input::{R1, RIGHT, SQUARE, TRIANGLE},
};

fn archer(owner: usize, coop: bool) -> Result<World> {
    let (mut w, _, _) = dropped_weapon(3, 2, 0x2765, &[owner], coop)?;
    for _ in 0..65 {
        advance(&mut w, owner, &Port::default())?;
    }
    let player = if owner == 0 {
        &mut w.player
    } else {
        &mut w.partner.as_mut().unwrap().player
    };
    let bag = &mut player.actor.inventory;
    assert_eq!(bag.count(0x2765), 3);
    bag.selected = bag.active().iter().position(|s| s.item == 0x2765).unwrap() as i8;
    bag.last_cursor = bag.selected;
    Ok(w)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bow_turn_after_running_or_attacking() -> Result<()> {
    #[derive(Clone, Copy, PartialEq)]
    enum BetweenShots {
        Wait,
        Run,
        Attack,
    }
    use BetweenShots::*;
    // First turn, number of turning fields, horizontal velocity at release.
    let cases = [
        (0, Run, -0.21763, None, (-11.039, -16.678)),
        (255, Run, -0.07704, Some(1), (-15.652, 12.450)),
        (0, Wait, -0.00023, Some(1), (-8.850, 0.752)),
        (0, Attack, -0.21763, Some(2), (-19.633, -3.816)),
        (255, Attack, 0.21762, Some(2), (-12.450, 15.652)),
    ];
    for (owner, coop) in [(0, false), (0, true), (1, true)] {
        let mut w = archer(owner, coop)?;
        let start = world_state(&w)?;
        for (aim, between, correction, turn_fields, (x, z)) in cases {
            w.restore(start.decode()?)?;
            let tap = match between {
                Wait => 123,
                Run => 149,
                Attack => 209,
            };
            let mut pad = Port::default();
            for t in 0..=tap + 36 {
                pad.update(Pad {
                    buttons: if t < 63 || t == tap {
                        TRIANGLE
                    } else if between == Attack && t == 129 {
                        SQUARE
                    } else {
                        0
                    },
                    left: if (24..36).contains(&t) {
                        [aim, 127]
                    } else if between == Run && (126..154).contains(&t) {
                        [127, 0]
                    } else {
                        [127; 2]
                    },
                    ..Pad::default()
                });
                advance(&mut w, owner, &pad)?;
                let p = actor(&w, owner).0;
                if t == 64 {
                    assert_eq!((p.camera_action, p.actor.time), (0x25, 1));
                }
                if between == Attack && t == 130 {
                    assert_eq!((p.actor.action, p.actor.step), (0x33, 1));
                }
                if between == Run && t == 148 {
                    assert_eq!((p.actor.action, p.actor.step), (3, 3));
                }
            }

            let p = actor(&w, owner).0;
            assert_eq!((p.actor.action, p.actor.step, p.actor.time), (0x61, 4, 0));
            assert_eq!(p.camera_action, if between == Wait { 0x25 } else { 0 });
            assert_eq!(p.actor.inventory.count(0x2765), 1);
            let arrow = p.item.held.unwrap();
            let yaw = p.actor.rotation.y;
            let idle = Port::default();
            advance(&mut w, owner, &idle)?;
            let c = &actor(&w, owner).0.actor;
            // Running selects the right comparison even for negative speed.
            // A combo clears accumulated rotation but keeps speed and side.
            assert_eq!(c.time, i16::from(turn_fields == Some(1)));
            assert!((c.rotation.y - yaw - correction).abs() < 0.0001);

            let turn = world_state(&w)?;
            let mut expected = None;
            for _ in 0..2 {
                if expected.is_some() {
                    w.restore(turn.decode()?)?;
                }
                for field in 2..=29 {
                    advance(&mut w, owner, &idle)?;
                    let done = turn_fields.is_some_and(|n| field >= n);
                    assert_eq!(actor(&w, owner).0.actor.time, i16::from(done));
                }
                assert_eq!(actor(&w, owner).0.actor.step, 5);
                let shot = w.mission.items.item(arrow).unwrap();
                assert_eq!(shot.owner, Some(owner));
                let v = shot.body.velocity;
                assert!((v.x - x).abs() < 0.002 && (v.z - z).abs() < 0.002, "{v:?}");
                if let Some(state) = &expected {
                    compare(&w, state, 3, tap + 65)?;
                } else {
                    expected = Some(world_state(&w)?);
                }
            }
        }
    }
    Ok(())
}

fn courtyard(owner: usize, hook: bool) -> Result<World> {
    let mut w = party(0, false, 0, Hero::Rin, owner == 1);
    for _ in 0..17 {
        advance(&mut w, 0, &Port::default())?;
    }
    if owner == 1 {
        place_hero(&mut w, 0, Vec3::new(3487.5, -1300., -1287.5), -FRAC_PI_2);
    }
    if hook {
        place_hero(
            &mut w,
            owner,
            Vec3::new(3487.5, -1300., -1487.5),
            -FRAC_PI_2,
        );
    } else {
        place_hero(&mut w, owner, Vec3::new(4955., -1925., -1450.), FRAC_PI_2);
    }
    let (p, camera, data) = if owner == 0 {
        (&mut w.player, &mut w.camera, &w.data)
    } else {
        let p = w.partner.as_mut().unwrap();
        (&mut p.player, &mut p.camera, &p.data)
    };
    *camera = Camera::new(p, &data.camera);
    let bag = &mut p.actor.inventory;
    if hook && bag.count(0x2710) == 0 {
        assert!(bag.add(0x2710, 1));
    }
    assert!(bag.add(0x2765, 3));
    bag.selected = 0;
    Ok(w)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bow_turn_after_sprinting_hook() -> Result<()> {
    for owner in 0..2 {
        let mut w = courtyard(owner, true)?;
        let start = world_state(&w)?;
        // Adjacent pitches at the same wall. Only the ledge catch
        // replaces the rope pull's angle, speed and turn progress.
        for (pitch, action) in [(14, 0x19), (15, 0x1a), (18, 1)] {
            w.restore(start.decode()?)?;
            let mut pad = Port::default();
            for t in 0..=345 {
                pad.update(Pad {
                    buttons: match t {
                        20..=75 | 280 => TRIANGLE,
                        275 => RIGHT,
                        _ => 0,
                    },
                    left: if t < 22 || (181..274).contains(&t) {
                        [127, 0]
                    } else if (44..44 + pitch).contains(&t) {
                        [127, 255]
                    } else {
                        [127; 2]
                    },
                    ..Pad::default()
                });
                advance(&mut w, owner, &pad)?;
                if t == 180 {
                    assert_eq!(actor(&w, owner).0.actor.action, action);
                    w.restore(world_state(&w)?.decode()?)?;
                }
            }
            let p = actor(&w, owner).0;
            assert_eq!((p.item.code, p.actor.step), (0x2765, 5));
            let yaw = if pitch == 14 { -2.79253 } else { -FRAC_PI_2 };
            assert!((p.actor.rotation.y - yaw).abs() < 0.0001);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bow_turn_after_wall_release() -> Result<()> {
    let mut w = courtyard(0, false)?;
    let mut pad = Port::default();
    for t in 0..=163 {
        pad.update(Pad {
            buttons: match t {
                0..=74 => R1,
                98 => TRIANGLE,
                _ => 0,
            },
            ..Pad::default()
        });
        advance(&mut w, 0, &pad)?;
        let c = &w.player.actor;
        match t {
            14 => assert_eq!((c.action, c.step), (0x1c, 2)),
            89 => assert!((c.rotation.y - FRAC_PI_2).abs() < 1e-6),
            135 => assert!((c.rotation.y - FRAC_PI_2 * 13. / 12.).abs() < 1e-6),
            _ => (),
        }
    }
    let c = &w.player.actor;
    assert_eq!((w.player.item.code, c.step, c.time), (0x2765, 5, 0));
    assert!((c.rotation.y - 2.22428).abs() < 0.0001);
    Ok(())
}
