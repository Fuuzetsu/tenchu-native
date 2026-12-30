use super::*;
use tenchu_assets::kurenai::Start;
use tenchu_kurenai::player::Swim;

const WATER: Start = Start {
    position: [10462.5, -919., -9162.5],
    yaw: 0.,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_swim_onto_bank() {
    fixture(|stage, data, _, mut control| {
        control.view.yaw = 0.;
        let mut player = Player::new(
            data,
            Start {
                position: [9462.5, -919., -9337.5],
                yaw: 0.,
            },
        )
        .unwrap();
        let mut port = Port::default();
        let mut m = Mission::new(0, 1);
        m.register_player(&mut player.actor);
        for tick in 0..=324 {
            port.update(Pad {
                left: [127, if tick < 265 { 184 } else { 254 }],
                ..Default::default()
            });
            player
                .tick(data, stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            let c = &player.actor;
            match tick {
                1 => assert_eq!((c.action, c.motion), (0x5b, 204)),
                95 => assert_eq!((c.step, c.motion), (2, 197)),
                108 => assert_eq!((c.swim, c.position.z), (Swim::Stroke, -9359.5)),
                259..=264 => assert_eq!((c.motion, c.position.z), (196, -9659.5)),
                265 => assert_eq!((c.motion, c.position.z), (195, -9664.5)),
                324 => assert_eq!(c.action, 1),
                269 => assert_eq!((c.action, c.motion, c.swim), (14, 205, Swim::Idle)),
                _ => (),
            }
        }
        assert_eq!(player.actor.position.y, -950.);
        assert!(!player.actor.deep_water(stage));
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_low_water_hook_after_wall() {
    use std::f32::consts::FRAC_PI_2;
    use tenchu_kurenai::{
        camera::Camera, input::TRIANGLE, items::Rack, player::Warp, world::World,
    };

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    for hero in [Hero::Rin, Hero::Ayame] {
        let world = World::load(
            &assets,
            hero,
            0,
            Mission::new(0, 1),
            0,
            &Rack::from_save([-1; 100]),
        )
        .unwrap();
        let (stage, data) = (&world.stage, &world.data);
        for direct in [false, true] {
            let mut start = Start {
                position: [4955., -1925., -1450.],
                yaw: FRAC_PI_2,
            };
            let mut player = Player::new(data, start).unwrap();
            let mut mission = Mission::new(0, 1);
            mission.register_player(&mut player.actor);
            let mut port = Port::default();
            for tick in 0..50 {
                port.update(Pad {
                    buttons: if tick < 25 { R1 } else { 0 },
                    ..Default::default()
                });
                player
                    .tick(
                        data,
                        stage,
                        &port,
                        Control::default(),
                        &mut mission,
                        &mut || 0,
                    )
                    .unwrap();
                if tick == 14 {
                    assert_eq!((player.actor.action, player.camera_action), (0x1c, 10));
                }
            }
            assert_eq!(player.actor.action, 1);
            let yaw = player.actor.rotation.y;
            assert!((yaw - FRAC_PI_2).abs() < 0.001);

            // Keep the wall return angle across the move to the canal.
            start.position = [4962.5, -1675., -4462.5];
            player
                .warp(data, &mut mission, start, Warp::Neutral)
                .unwrap();
            player.actor.inventory.add(0x2710, 1);
            let mut camera = Camera::new(&player, &data.camera);
            let release = if hero == Hero::Rin { 218 } else { 206 };
            for tick in 0..=release + 2 {
                port.update(Pad {
                    buttons: if (120..160).contains(&tick) {
                        TRIANGLE
                    } else {
                        0
                    },
                    ..Default::default()
                });
                if tick == release {
                    assert_eq!((player.actor.action, player.actor.step), (0x64, 6));
                    assert!((player.item.grapple.anchor.point.x - 4893.125).abs() < 0.01);
                    if direct {
                        // Inspect release motion before floor collision snaps Y to the water.
                        player.actor.action_flags2 |= 0x10000000;
                    }
                }
                let control = Control {
                    view: camera.view(),
                    ..Default::default()
                };
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                mission.tick_items(stage, data, &mut player, &mut || 0);
                camera
                    .tick(
                        (&player, &world.roster),
                        &data.camera,
                        stage,
                        &port,
                        &mut mission,
                        &mut || 0,
                    )
                    .unwrap();
                let c = &player.actor;
                if tick == 160 {
                    assert!((player.item.grapple.anchor.point.x - 4508.03).abs() < 0.1);
                }
                if tick == release {
                    assert_eq!((c.action, c.step), (0x19, 0));
                    if direct {
                        assert!(
                            (player.model.bone_position(1).y - c.stage_position.y - yaw).abs()
                                < 0.001
                        );
                        break;
                    }
                    assert_eq!(c.position.y, -1675.);
                }
                if tick == release + 2 {
                    assert_eq!((c.action, c.motion, c.position.y), (0x5b, 0xcc, -1675.));
                }
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_swim_hook_camera() {
    use tenchu_kurenai::input::TRIANGLE;
    fixture(|stage, data, _, mut control| {
        control.view.yaw = 0.;
        control.view.target = Vec3::from(WATER.position);
        control.view.eye = control.view.target + Vec3::new(0., -40., 140.);
        for side in [1, 2, 8] {
            let mut player = Player::new(data, WATER).unwrap();
            let mut port = Port::default();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            // Leave the attachment registers from a previous corner or ceiling throw.
            player.item.side = side;
            player.camera_dummy_height = Some(-1500.);
            player.actor.inventory.add(0x2710, 1);
            for tick in 0..=162 {
                port.update(Pad {
                    buttons: match tick {
                        120..160 => TRIANGLE,
                        160 => TRIANGLE | SQUARE,
                        _ => 0,
                    },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                let c = &player.actor;
                if (120..=160).contains(&tick) {
                    assert_eq!((c.action, c.motion, player.item.side), (0x61, 0xd1, side));
                    assert_eq!(player.camera_action, 0x24);
                    assert_eq!(player.wall_camera_yaw(), None);
                    assert_eq!(player.attachment_camera_height(), None);
                }
                if tick == 162 {
                    assert_eq!((c.action, c.motion, player.camera_action), (0x5b, 0xc5, 0));
                    assert_eq!(c.position.y, -919.);
                }
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_swim_jumps() {
    fixture(|stage, data, _, mut control| {
        control.view.yaw = 0.;
        for dive in [true, false] {
            let mut player = Player::new(data, WATER).unwrap();
            let mut port = Port::default();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            let landing = if dive { 181 } else { 210 };
            for tick in 0..=landing {
                let held = if dive {
                    if tick <= 120 { R1 } else { 0 }
                } else {
                    R2
                };
                port.update(Pad {
                    buttons: held | if tick == 120 { CROSS } else { 0 },
                    left: [127, if dive { 127 } else { 254 }],
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                let c = &player.actor;
                match tick {
                    108 if dive => {
                        assert_eq!((c.motion, c.step), (200, 4));
                        assert_eq!(m.items.items[0].code, 0x2779);
                        assert!(m.items.items[0].visible);
                    }
                    108 => assert_eq!((c.swim, c.motion, c.position.z), (Swim::Lock, 196, -9186.5)),
                    121 if dive => assert_eq!((c.action, c.motion), (0x60, 202)),
                    121 => assert_eq!((c.action, c.motion), (0x5f, 201)),
                    123 if dive => {
                        assert!(m.items.items.is_empty());
                        assert!(!c.deep_water(stage));
                    }
                    151 => assert!(c.position.y < -930.),
                    _ => (),
                }
            }
            let c = &player.actor;
            assert_eq!((c.action, c.motion, c.position.y), (0x5b, 204, -919.));
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_swim_hit_and_drowning() {
    fixture(|stage, data, _, control| {
        for (action, fatal, end) in [(0x5d, false, 161), (0x5d, true, 373), (0x5e, true, 321)] {
            let mut player = Player::new(data, WATER).unwrap();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            let mut port = Port::default();
            for tick in 0..=end {
                if tick == 108 {
                    player.actor.change_action(action);
                    if fatal && action == 0x5d {
                        player.actor.life = 0.;
                    }
                }
                port.update(Pad::default());
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                if tick == 108 {
                    assert_eq!(player.actor.motion, if action == 0x5d { 206 } else { 207 });
                }
                if tick == 160 && fatal {
                    assert_eq!(player.actor.motion, 207);
                }
            }
            let c = &player.actor;
            if fatal {
                assert_eq!((c.motion, c.life), (208, 0.));
                if action == 0x5e {
                    assert_eq!((m.player_life.previous, m.player_life.current), (100., 0.));
                }
            } else {
                assert_eq!((c.action, c.motion, c.step), (0x5b, 197, 2));
            }
        }
    });
}
