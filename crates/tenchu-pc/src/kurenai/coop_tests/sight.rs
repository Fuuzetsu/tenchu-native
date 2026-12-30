use super::{Control, Hero, Pad, Port, R2, Vec3, World, party, place_hero, step};
use crate::kurenai::checkpoint_tests::{compare, world_state};
use std::f32::consts::PI;
use tenchu_assets::Result;
use tenchu_kurenai::input::SQUARE;

fn patrol(ep: u8, slot: usize, coop: bool) -> Result<(World, Vec3)> {
    let mut w = party(ep, false, 0, Hero::for_episode(ep).unwrap(), coop);
    for _ in 0..17 {
        if coop {
            step(&mut w, &Port::default());
        } else {
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
        }
    }
    let unit = &w.roster.get(slot).unwrap().unit;
    assert_eq!(unit.model.rotation.y, 0.);
    let pos = unit.actor.position;
    Ok((w, pos))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_confirms_one_hero_during_the_others_approach() -> Result<()> {
    for (ep, slot) in [(0, 2), (3, 4)] {
        for rear in 0..2 {
            let (mut w, pos) = patrol(ep, slot, true)?;
            place_hero(&mut w, 1 - rear, pos - Vec3::Z * 630., PI);
            place_hero(&mut w, rear, pos + Vec3::Z * 245., 0.);
            let scan = 48 - slot;
            let mut pads = [Port::default(), Port::default()];
            for t in 17..scan {
                // Centre the camera, run up behind the guard, then stop.
                pads[rear].update(Pad {
                    buttons: if t < scan - 22 { R2 } else { 0 },
                    left: [
                        127,
                        if (scan - 22..scan - 2).contains(&t) {
                            0
                        } else {
                            127
                        },
                    ],
                    ..Pad::default()
                });
                w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)?;
            }
            let c = &w.roster.get(slot).unwrap().unit.actor;
            assert_eq!((c.behavior_state, c.target), (7, Some(1 - rear)));
            let pending = world_state(&w)?;
            let mut expected = None;
            for delay in [4, 6, 4] {
                if expected.is_some() {
                    w.restore(pending.decode()?)?;
                }
                let mut input = pads.clone();
                for t in 0..=delay {
                    input[rear].update(Pad {
                        buttons: if t == delay { SQUARE } else { 0 },
                        ..Pad::default()
                    });
                    w.tick_coop([&input[0], &input[1]], [Control::default(); 2], &mut || 7)?;
                    if t == 0 {
                        let c = &w.roster.get(slot).unwrap().unit.actor;
                        assert_eq!(c.target, Some(1 - rear));
                        assert_eq!(c.rotation.y, 0.);
                    }
                }
                let player = if rear == 0 {
                    &w.player
                } else {
                    &w.partner.as_ref().unwrap().player
                };
                let guard = &w.roster.get(slot).unwrap().unit.actor;
                if delay == 6 {
                    assert_eq!(w.mission.master.precaution, 17);
                    assert_eq!(player.actor.action, 0x33);
                } else {
                    assert_eq!((player.actor.action, guard.action), (0x4d, 0x4e));
                    if let Some(state) = &expected {
                        compare(&w, state, i16::from(ep), scan + delay)?;
                    } else {
                        expected = Some(world_state(&w)?);
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_sighting_across_rooms() -> Result<()> {
    for front in [true, false] {
        let (mut w, pos) = patrol(0, 2, false)?;
        let offset = if front { -630. } else { 210. };
        place_hero(&mut w, 0, pos + Vec3::Z * offset, PI);
        for _ in 17..=51 {
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
        }
        assert_eq!(w.mission.master.precaution, if front { 17 } else { 1 });
    }

    for front in 0..2 {
        let (mut w, pos) = patrol(0, 2, true)?;
        place_hero(&mut w, front, pos - Vec3::Z * 630., PI);
        place_hero(&mut w, 1 - front, pos + Vec3::Z * 210., 0.);
        for _ in 17..32 {
            step(&mut w, &Port::default());
        }
        let room = world_state(&w)?;
        let outside = Vec3::new(3220., -1400., -9620.);
        assert!(!w.stage.object_visible(outside.into(), pos.into()));
        place_hero(&mut w, front, outside, 0.);
        for _ in 32..=51 {
            step(&mut w, &Port::default());
            let c = &w.roster.get(2).unwrap().unit.actor;
            assert_eq!(c.target, Some(front));
            assert_eq!(c.flags & 0x4000, 0);
        }
        // The alarm is now global. Either hero is eligible.
        assert_eq!(w.mission.master.precaution, 17);
        step(&mut w, &Port::default());
        assert_eq!(w.roster.get(2).unwrap().unit.actor.target, Some(1 - front));

        // A closer hero entering the cone before the alarm can take
        // over on the next 16-field sight check.
        w.restore(room.decode()?)?;
        for t in 32..=46 {
            if t == 43 {
                place_hero(&mut w, 1 - front, pos - Vec3::Z * 300., 0.);
            }
            step(&mut w, &Port::default());
            let target = if t < 46 { front } else { 1 - front };
            assert_eq!(w.roster.get(2).unwrap().unit.actor.target, Some(target));
        }
    }
    Ok(())
}
