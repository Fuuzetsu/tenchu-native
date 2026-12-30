//! SLPS-25384 movement probes with the active controller and camera tasks.
use super::super::{
    Pad, Port, Vec3, World,
    maps::opening,
    place_hero,
    traps::{actor, advance},
    traversal::equip_hook,
};
use crate::kurenai::checkpoint_tests::{compare, world_state};
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::Result;
use tenchu_kurenai::{
    camera::Camera,
    checkpoint::WorldSnapshot,
    input::{L1, R1, R2, TRIANGLE},
    math::wrap,
};

fn approach(episode: u8, hero: usize, start: Vec3, yaw: f32) -> Result<World> {
    let mut w = opening(episode, hero == 1)?;
    place_hero(&mut w, hero, start, yaw);
    if let Some(p) = w.partner.as_mut() {
        p.camera = Camera::new(&p.player, &p.data.camera);
    } else {
        w.camera = Camera::new(&w.player, &w.data.camera);
    }
    Ok(w)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_camera_walk_crouch_and_lock() -> Result<()> {
    // The STG00 west edge is X=2400 and the STG02 east edge is X=12900.
    // Walk through each in both directions before crouching and looking.
    for (ep, hero, x, y, z, yaw, crossing, entering) in [
        (0, 0, 2510., -1499.5, -7425., FRAC_PI_2, 48, false),
        (1, 0, 2290., -1499.5, -7425., -FRAC_PI_2, 48, true),
        (5, 1, 12800., -2700., -2400., -FRAC_PI_2, 45, false),
        (6, 1, 13000., -2700., -2400., FRAC_PI_2, 45, true),
    ] {
        let mut w = approach(ep, hero, Vec3::new(x, y, z), yaw)?;
        let mut port = Port::default();
        for t in 0..=219 {
            port.update(Pad {
                left: if (15..100).contains(&t) {
                    [127, 75]
                } else {
                    [127; 2]
                },
                right: match t {
                    115..169 | 179..=219 => [255, 127],
                    _ => [127; 2],
                },
                buttons: match t {
                    114..135 => R1,
                    135..155 => R1 | L1,
                    155..168 => L1,
                    171..200 => R2,
                    _ => 0,
                },
            });
            advance(&mut w, hero, &port)?;
            let (p, camera) = actor(&w, hero);
            assert_eq!(
                camera.indoor,
                (t >= crossing) == entering,
                "EP{ep} field {t}"
            );
            assert_eq!(camera.direct, (135..168).contains(&t));
            if hero == 1 {
                assert!(!w.camera.direct);
            }
            let facing = p.model.rotation.y;
            match t {
                40 | 95 => {
                    assert_eq!(camera.mode, 1);
                    let height = p.actor.position.y - camera.view().eye.y;
                    assert_eq!(height < 210., camera.indoor);
                }
                // The entering field still turns the hero. Once direct,
                // player_main consumes neutral axes while the camera uses the pad.
                134 => assert_eq!(camera.mode, 3),
                135..156 => {
                    assert_eq!(camera.mode, 24);
                    assert!((facing - yaw - 21. * 0.02617994).abs() < 0.001);
                }
                156..168 => assert_eq!(camera.mode, 23),
                168 => assert_eq!(camera.mode, 0),
                199 => {
                    assert_eq!(camera.yaw, facing);
                    assert!((facing - yaw - 42. * 0.02617994).abs() < 0.001);
                }
                219 => assert!(wrap(camera.yaw - facing) > 0.8),
                _ => (),
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_camera_wall_look_and_release() -> Result<()> {
    for hero in 0..2 {
        let mut w = approach(0, hero, Vec3::new(4955., -1925., -1450.), FRAC_PI_2)?;
        let mut port = Port::default();
        for t in 0..=174 {
            port.update(Pad {
                buttons: match t {
                    5..85 | 144..160 => R1,
                    85..144 => R1 | L1,
                    _ => 0,
                },
                right: if (28..68).contains(&t) {
                    [0, 127]
                } else {
                    [127; 2]
                },
                left: if (130..150).contains(&t) {
                    [127, 75]
                } else {
                    [127; 2]
                },
            });
            advance(&mut w, hero, &port)?;
            let (p, camera) = actor(&w, hero);
            let mode = match t {
                0..6 | 174 => 0,
                6..29 => 10,
                29..60 => 8,
                85..144 => 27,
                _ => 9,
            };
            assert_eq!(camera.mode, mode, "hero {hero} field {t}");
            // The camera retains the wall heading through the release turn.
            assert_eq!(p.wall_camera_yaw().is_some(), (6..174).contains(&t));
            if t == 150 {
                assert_eq!(p.actor.position.x, 4961.);
            } else if t == 174 {
                assert_eq!(p.actor.action, 1);
                assert!((p.model.rotation.y + FRAC_PI_2).abs() < 0.001);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_camera_ledge_grip_and_pull_up() -> Result<()> {
    for hero in 0..2 {
        let mut w = approach(0, hero, Vec3::new(3487.5, -1300., -1487.5), -FRAC_PI_2)?;
        equip_hook(&mut w, hero);
        let mut port = Port::default();
        for t in 0..=227 {
            port.update(Pad {
                buttons: match t {
                    20..76 => TRIANGLE,
                    180..205 => L1,
                    _ => 0,
                },
                left: match t {
                    0..22 | 227 => [127, 0],
                    44..59 => [127, 255],
                    _ => [127; 2],
                },
                ..Default::default()
            });
            advance(&mut w, hero, &port)?;
            // Ayame catches first, Rin one field later. The contact field
            // still uses the hook camera, then the hanging callback takes over.
            let (p, camera) = actor(&w, hero);
            if t == 175 + hero {
                assert_eq!((p.actor.action, p.actor.step, camera.mode), (26, 0, 19));
                assert_eq!(p.attachment_camera_height(), None);
            } else if t > 175 + hero {
                assert_eq!(p.attachment_camera_height(), Some(-1707.));
                assert_eq!(camera.mode, if (180..205).contains(&t) { 25 } else { 5 });
            }
        }
        assert_eq!(actor(&w, hero).0.actor.step, 10);
        let saved = world_state(&w)?;
        let climb = |w: &mut World| -> Result<()> {
            let mut running = port.clone();
            for _ in 228..=292 {
                running.update(Pad {
                    left: [127, 0],
                    ..Default::default()
                });
                advance(w, hero, &running)?;
                let (p, camera) = actor(w, hero);
                assert_eq!(p.attachment_camera_height(), None);
                assert_eq!(
                    camera.mode,
                    if p.actor.action == 3 && p.actor.step != 0 {
                        2
                    } else {
                        0
                    }
                );
            }
            assert_eq!(actor(w, hero).0.actor.action, 3);
            Ok(())
        };
        climb(&mut w)?;
        let expected = world_state(&w)?;
        w.restore(saved.decode::<WorldSnapshot>()?)?;
        climb(&mut w)?;
        compare(&w, &expected, 0, 292)?;
    }
    Ok(())
}
