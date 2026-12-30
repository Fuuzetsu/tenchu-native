use super::{
    Control, Pad, Port, Vec3, World, place_hero,
    traps::{actor, advance, setup},
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use tenchu_assets::Result;
use tenchu_kurenai::{
    input::{CIRCLE, CROSS, Mapping, R1, R2, SQUARE, TRIANGLE},
    player::Swim,
};

fn crouch_turn(
    w: &mut World,
    hero: usize,
    port: &mut Port,
    field: usize,
    open: bool,
) -> Result<()> {
    let mut buttons = R1;
    if field == 10 {
        buttons |= CROSS;
    }
    if open {
        buttons |= CIRCLE;
    }
    port.update(Pad {
        buttons,
        ..Pad::default()
    });
    advance(w, hero, port)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_turn_during_door_peek() -> Result<()> {
    // Ayame and Rin cover different distances in motion 0x73. Roll back
    // into the same peeking zone and press Circle either side of the turn.
    for (ep, coop, hero, z, turn) in [
        (9, false, 0, -1235., 38),
        (10, true, 0, -1235., 38),
        (9, true, 1, -1349., 33),
        (10, true, 1, -1349., 33),
    ] {
        for open in [true, false] {
            let mut w = setup(ep, coop)?;
            w.mission.enemy_control = 1;
            place_hero(&mut w, hero, Vec3::new(1120., -2000., z), 0.);
            let panel = |w: &World| {
                w.objects
                    .models
                    .iter()
                    .find(|m| m.model == 2)
                    .unwrap()
                    .matrix
                    .w_axis
                    .x
            };
            let mut port = Port::default();
            let press = turn - usize::from(open);
            for field in 0..=50 {
                crouch_turn(&mut w, hero, &mut port, field, field == press)?;
                if field == press {
                    let p = actor(&w, hero).0;
                    assert_eq!(p.actor.motion, 0x73);
                    assert!(p.actor.rotation.y.abs() < FRAC_PI_4);
                    assert_eq!(p.model.rotation.y.abs() < FRAC_PI_4, open);
                    assert_eq!(w.stage.groups[1].flags & 0x10 != 0, open);
                }
            }
            assert_eq!(panel(&w), if open { 999. } else { 1199. });
            assert_eq!(w.stage.groups[1].flags & 0x10 != 0, open);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_turn_toward_stage_seven_route() -> Result<()> {
    for (ep, coop, origin, event) in [
        (15, false, Vec3::new(7400., -1900., -14795.), 80),
        (16, true, Vec3::new(850., -900., -6715.), 89),
        (17, true, Vec3::new(850., -900., -6715.), 89),
    ] {
        let mut w = setup(ep, coop)?;
        w.mission.enemy_control = 1;
        place_hero(&mut w, 0, origin, 0.);
        let mut port = Port::default();
        for field in 0..=38 {
            crouch_turn(&mut w, 0, &mut port, field, false)?;
        }
        assert_eq!(w.streaming.event, event);
        assert_eq!(w.mission.game.stage_read_status, 1);
        crouch_turn(&mut w, 0, &mut port, 39, false)?;
        assert_eq!(w.streaming.event, event);
        assert!(w.player.actor.rotation.y.abs() < 3. * FRAC_PI_4);
        assert!(w.player.model.rotation.y.abs() >= 3. * FRAC_PI_4);
        assert_eq!(w.mission.game.stage_read_status, 4);
    }
    Ok(())
}

fn two_pads(w: &mut World, ports: &[Port; 2], hero: usize) -> Result<()> {
    // Use the card's Circle/R1 swap for the traversing player.
    let mut controls = [Control::default(); 2];
    controls[hero].pad.mapping = Mapping::new([0, 4, 2, 3, 1, 5, 6, 7]).unwrap();
    controls[hero].pad.toggle_lock = true;
    w.tick_coop([&ports[0], &ports[1]], controls, &mut || 7)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_wall_during_crawl() -> Result<()> {
    for (ep, hero) in [(9, 0), (10, 1)] {
        let mut w = setup(ep, true)?;
        w.mission.enemy_control = 1;
        let rider = 1 - hero;
        let mut ports = [Port::default(), Port::default()];
        place_hero(&mut w, hero, Vec3::new(3100., -1100., -2380.), 0.);
        for field in 0..=211 {
            if field == 90 {
                place_hero(&mut w, rider, Vec3::new(4820., -2000., -1300.), FRAC_PI_2);
            }
            ports[rider].update(Pad {
                buttons: if field >= 90 { R1 } else { 0 },
                ..Pad::default()
            });
            let mut buttons = CIRCLE;
            if matches!(field, 121 | 181) {
                buttons |= R2 | SQUARE | CROSS | TRIANGLE;
            }
            ports[hero].update(Pad {
                buttons,
                left: [127, 1],
                ..Pad::default()
            });
            two_pads(&mut w, &ports, hero)?;
            let (p, _) = actor(&w, hero);
            if (105..210).contains(&field) {
                assert_eq!(w.mission.game.flags & 9, 9);
                assert_eq!(actor(&w, rider).0.input.buttons.held, 0);
                assert_eq!(
                    p.input.buttons.buffered & (R2 | SQUARE | CROSS | TRIANGLE),
                    0
                );
                assert!(!p.input.lock_on);
            }
            match field {
                104 => assert_eq!((p.actor.action, p.actor.step), (10, 13)),
                153 => {
                    assert_eq!((p.actor.action, p.actor.step), (12, 14));
                    assert!(p.actor.position.z < -2680.);
                }
                181..=210 => assert_eq!((p.actor.action, p.actor.motion), (8, 0x6a)),
                211 => assert_eq!(p.actor.action, 9),
                _ => (),
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_wall_during_swim() -> Result<()> {
    for (ep, hero) in [(7, 0), (8, 1)] {
        let mut w = setup(ep, true)?;
        w.mission.enemy_control = 1;
        let rider = 1 - hero;
        let mut ports = [Port::default(), Port::default()];
        place_hero(&mut w, hero, Vec3::new(9487.5, -910., -7512.5), -FRAC_PI_2);
        for field in 0..=440 {
            // The first turn loads the far bank. Repeat after releasing
            // the wall to distinguish its local lock from shared loading.
            if matches!(field, 140 | 320) {
                place_hero(&mut w, rider, Vec3::new(13400., -2000., -1300.), FRAC_PI_2);
            }
            ports[rider].update(Pad {
                buttons: if (140..294).contains(&field) || field >= 320 {
                    R1
                } else {
                    0
                },
                ..Pad::default()
            });
            let mut swim = Pad::default();
            if (110..376).contains(&field) {
                swim.buttons = CIRCLE;
            } else if field >= 376 {
                swim.left = [127, 1];
            }
            if matches!(field, 370 | 377) {
                swim.buttons |= SQUARE | TRIANGLE;
            }
            ports[hero].update(swim);
            two_pads(&mut w, &ports, hero)?;
            let (p, _) = actor(&w, hero);
            if (335..440).contains(&field) {
                assert_eq!(w.mission.game.flags & 9, 9);
                assert_eq!(w.mission.game.stage_read_status, 1);
                assert_eq!(p.input.buttons.buffered & (SQUARE | TRIANGLE), 0);
            }
            match field {
                154 | 335..=375 => assert_eq!((p.actor.motion, p.actor.step), (0xc8, 4)),
                156 => {
                    assert_eq!(w.mission.game.stage_read_status, 4);
                    assert_eq!((p.actor.motion, p.actor.step), (0xc5, 2));
                }
                430..=440 => {
                    assert_eq!((p.actor.swim, p.actor.motion), (Swim::Stroke, 0xc3));
                    assert!(p.actor.deep_water(&w.stage));
                    assert!((-7750.0..-7730.0).contains(&p.actor.position.z));
                }
                _ => (),
            }
        }
    }
    Ok(())
}
