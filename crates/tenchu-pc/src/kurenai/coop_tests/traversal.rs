use super::{
    Control, Pad, Port, Vec3, World,
    traps::{actor, face, setup},
};
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::Result;
use tenchu_kurenai::{
    input::{R1, TRIANGLE},
    mission::HitEvent,
    world::ActorEdit,
};

fn hook(player: usize, position: Vec3, yaw: f32) -> Result<World> {
    let mut w = setup(9, true)?;
    w.mission.enemy_control = 1;
    face(&mut w, player, yaw);
    w.edit_actor(player, ActorEdit::Move(position))?;
    let hero = if player == 0 {
        &mut w.player
    } else {
        &mut w.partner.as_mut().unwrap().player
    };
    let bag = &mut hero.actor.inventory;
    if bag.count(0x2710) == 0 {
        assert!(bag.add(0x2710, 1));
    }
    bag.selected = bag.active().iter().position(|i| i.item == 0x2710).unwrap() as i8;
    Ok(w)
}

fn approach_wall(w: &mut World, rider: usize) -> Result<()> {
    face(w, rider, FRAC_PI_2);
    w.edit_actor(rider, ActorEdit::Move(Vec3::new(4820., -2000., -1300.)))
}

fn tick(
    w: &mut World,
    ports: &mut [Port; 2],
    hero: usize,
    pad: Pad,
    since_mount: Option<usize>,
) -> Result<()> {
    let rider = 1 - hero;
    if since_mount == Some(0) {
        approach_wall(w, rider)?;
    }
    ports[hero].update(pad);
    ports[rider].update(Pad {
        buttons: if matches!(since_mount, Some(0..22)) {
            R1
        } else {
            0
        },
        ..Pad::default()
    });
    w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
    if matches!(since_mount, Some(15..120)) {
        assert_eq!(w.streaming.gimmicks, 0x40000000);
        assert_eq!(w.mission.game.flags & 9, 9);
        assert_eq!(w.mission.enemy_control & 1, 1);
        assert!(actor(w, rider).1.scripted());
        assert!(!actor(w, hero).1.scripted());
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_hook_ledge_during_wall() -> Result<()> {
    // BOH 61, approach the north ledge from below. Start a wall turn
    // first during aim, then during flight, as each hero in turn.
    for hero in [0, 1] {
        for mount in [40, 110] {
            let mut w = hook(hero, Vec3::new(1225., -1249.5, -2925.), PI)?;
            let mut ports = [Port::default(), Port::default()];
            for field in 0usize..=170 {
                let mut pad = Pad::default();
                if field < 60 {
                    pad.buttons = TRIANGLE;
                }
                if field == 170 {
                    pad.left = [127, 1];
                }
                tick(&mut w, &mut ports, hero, pad, field.checked_sub(mount))?;
                let (p, camera) = actor(&w, hero);
                let state = (p.actor.action, p.actor.step);
                match field {
                    59 => assert!(camera.view().direct && p.reticle.is_some()),
                    60 => assert_eq!(state, (0x61, 4)),
                    105 => {
                        let a = p.item.grapple.anchor;
                        assert_eq!((a.kind, a.point.z), (0x20, -2660.));
                        assert_eq!(state, (0x64, 0));
                    }
                    t if t == 125 + 2 * hero => assert_eq!(state, (0x1a, 0)),
                    170 => assert_eq!(state, (0x1a, 10)),
                    _ => (),
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_hook_aim_and_release_at_stone_gate() -> Result<()> {
    for hero in [0, 1] {
        for aim in [true, false] {
            let mut w = hook(hero, Vec3::new(2600., -1000., -2200.), 0.)?;
            let mut ports = [Port::default(), Port::default()];
            let mount = if aim { 40 } else { 90 };
            for field in 0usize..=142 {
                let mut pad = Pad::default();
                if field < 60 || aim || field == 142 {
                    pad.buttons = TRIANGLE;
                }
                if aim && field >= 56 {
                    pad.left = [255, 127];
                }
                tick(&mut w, &mut ports, hero, pad, field.checked_sub(mount))?;
                let (p, camera) = actor(&w, hero);
                if aim && field == 63 {
                    let view = camera.view();
                    assert!(view.direct && (view.yaw.abs() - PI).abs() > 0.05);
                    break;
                }
                if field == 141 {
                    // The closed stone gate is hookable. Let go in the
                    // middle of the pull rather than waiting for impact.
                    assert_eq!(p.item.grapple.anchor.point.z, -2995.);
                    assert_eq!((p.actor.action, p.actor.step), (0x64, 4));
                }
                if field == 142 {
                    assert_eq!((p.actor.action, p.actor.step), (0x17, 0));
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_simultaneous_wall_mount() -> Result<()> {
    for rider in [0, 1] {
        let other = 1 - rider;
        let mut w = setup(9, true)?;
        face(&mut w, other, PI);
        w.edit_actor(other, ActorEdit::Move(Vec3::new(200., -1500., -2910.)))?;
        let mut ports = [Port::default(), Port::default()];
        let mut sounds = Vec::new();
        for field in 0..150 {
            let pad = Pad {
                buttons: if field < 22 { R1 } else { 0 },
                ..Pad::default()
            };
            tick(&mut w, &mut ports, other, pad, Some(field))?;
            if field == 14 {
                for hero in [0, 1] {
                    let p = actor(&w, hero).0;
                    assert_eq!((p.actor.action, p.actor.step), (0x1c, 2));
                }
            }
            for event in &w.mission.hit_events {
                if let HitEvent::PositionSound(id @ (3159 | 3160), _) = event {
                    sounds.push((field, *id));
                }
            }
        }
        // Model 12 precedes model 4 in reverse placement order.
        assert_eq!(sounds, [(45, 3159), (89, 3160)]);
        assert_eq!(w.streaming.gimmicks, 0x80000000);
        assert_eq!(w.mission.game.flags & 9, 0);
        assert!(!w.camera.scripted() && !w.partner.as_ref().unwrap().camera.scripted());
    }
    Ok(())
}

pub(crate) fn launch_pair(codes: [i16; 2], field: usize) -> Result<(World, [Port; 2])> {
    let mut w = super::items::item_pair(super::Hero::Rin, codes);
    let mut ports = Default::default();
    for t in 0..=field {
        super::items::use_items(&mut w, &mut ports, [t < 60; 2])?;
    }
    Ok((w, ports))
}

fn views(w: &World, id: usize) -> [bool; 2] {
    [0, 1].map(|i| {
        let (p, camera) = actor(w, i);
        w.item_models(camera.view().eye, p.actor.position)
            .any(|model| model.id == id)
    })
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_hook_redraw_after_move() -> Result<()> {
    for owner in [0, 1] {
        let other = 1 - owner;
        // Aim, flight and pull. Keep the other hook or shuriken intact.
        for (field, code) in [(52, 0x2710), (84, 0x2713), (118, 0x2710)] {
            let mut codes = [0x2710; 2];
            codes[other] = code;
            let (mut w, mut ports) = launch_pair(codes, field)?;
            let old = actor(&w, owner).0.item.held.unwrap();
            let other_item = w
                .mission
                .items
                .items
                .iter()
                .find(|item| item.owner == Some(other) && item.code == code)
                .unwrap();
            let id = other_item.id;
            let rope = other_item.rope_points();
            let previous = w.mission.items.item(old).unwrap().rope_points();
            assert_eq!(previous.is_empty(), field == 52);
            assert_eq!(views(&w, old), [true; 2]);
            assert_eq!(views(&w, id), [true; 2]);
            assert!(w.edit_actor(owner, ActorEdit::Move(Vec3::NAN)).is_err());
            assert_eq!(w.mission.items.item(old).unwrap().rope_points(), previous);

            w.mission.game.paused = true;
            w.edit_actor(
                owner,
                ActorEdit::Move(Vec3::new(3487.5, -1300., -1500. + 200. * owner as f32)),
            )?;
            let moved = actor(&w, owner).0;
            assert!(moved.item.held.is_none() && moved.reticle.is_none());
            for paused in [true, false] {
                w.mission.game.paused = paused;
                assert!(w.mission.items.item(old).unwrap().rope_points().is_empty());
                assert_eq!(views(&w, old), [false; 2]);
                assert_eq!(w.mission.items.item(id).unwrap().rope_points(), rope);
                if !paused || field == 52 {
                    assert_eq!(views(&w, id), [true; 2]);
                }
            }

            // Aim again before the interrupted task leaves the item list.
            let mut held = [false; 2];
            held[owner] = true;
            if field == 52 {
                super::items::use_items(&mut w, &mut ports, [false; 2])?;
                assert_eq!(views(&w, old), [false; 2]);
            }
            for _ in 0..45 {
                super::items::use_items(&mut w, &mut ports, held)?;
            }
            let new = actor(&w, owner).0.item.held.unwrap();
            assert_eq!(w.mission.items.item(new).unwrap().code, 0x2710);
            assert_eq!(views(&w, new), [true; 2]);
        }
    }
    Ok(())
}
