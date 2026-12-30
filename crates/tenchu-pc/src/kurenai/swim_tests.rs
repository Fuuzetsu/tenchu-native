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
