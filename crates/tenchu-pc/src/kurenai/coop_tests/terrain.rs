use super::{
    Pad, Port, Vec3, World, place_hero,
    traps::{actor, advance, setup},
};
use std::f32::consts::FRAC_PI_4;
use tenchu_assets::Result;
use tenchu_kurenai::input::{CIRCLE, CROSS, R1};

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
