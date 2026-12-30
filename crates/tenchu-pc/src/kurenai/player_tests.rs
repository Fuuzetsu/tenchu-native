use super::*;
use glam::Vec3;
use tenchu_assets::kurenai::sequence::Event;
use tenchu_kurenai::{
    combat::{Combat, Hit},
    input::{CIRCLE, CROSS, L3, Pad, Port, R1, R2, SQUARE},
    mission::Mission,
    player::{Control, Effect, Player, Resources, View, unlocked_abilities},
};

fn fixture(mut test: impl FnMut(&tenchu_kurenai::Stage, &Resources, Player, Control)) {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    for hero in [Hero::Rin, Hero::Ayame] {
        let data = Resources::load(&assets, hero).unwrap();
        let player = Player::new(&data, stage.start).unwrap();
        let control = Control {
            view: View {
                yaw: stage.start.yaw,
                ..Default::default()
            },
            ..Default::default()
        };
        test(&stage, &data, player, control);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_run_walk() {
    fixture(|stage, data, mut player, control| {
        let mut port = Port::default();
        let mut mission = Mission::new(0, 1);
        let mut feet = Vec::new();
        for tick in 0..23 {
            let y = match tick {
                0..=12 => 254,
                13..=21 => 184,
                _ => 127,
            };
            port.update(Pad {
                left: [127, y],
                ..Pad::default()
            });
            let before = player.actor.position;
            player
                .tick(data, stage, &port, control, &mut mission, &mut || 0)
                .unwrap();
            let c = &player.actor;
            let distance = (c.position - before).with_y(0.0).length();
            if player.events.contains(&Event::Foot { kind: 1, bone: 3 }) {
                feet.push(tick);
            }
            let speed = match tick {
                2..=18 => 6.5,
                19..=21 => 3.5,
                _ => 0.0,
            };
            assert!(
                (distance - speed).abs() < 0.001,
                "tick {tick}, moved {distance}"
            );
            assert_eq!(c.position.y, -1508.0);
            if tick == 2 {
                assert!(
                    (c.position.x - 2724.643).abs() < 0.001
                        && (c.position.z + 7701.6816).abs() < 0.001
                );
            }
        }
        assert_eq!(
            feet,
            [match data.definition.hero {
                Hero::Ayame => 8,
                Hero::Rin => 14,
            }]
        );
        assert_eq!((player.actor.action, player.actor.motion), (1, 0));
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_release() {
    fixture(|stage, data, mut player, control| {
        let mut port = Port::default();
        let mut mission = Mission::new(0, 1);
        for _ in 0..8 {
            port.update(Pad {
                buttons: CIRCLE,
                ..Pad::default()
            });
            player
                .tick(data, stage, &port, control, &mut mission, &mut || 0)
                .unwrap();
        }
        assert_eq!((player.actor.action, player.actor.motion), (0, 0x12));
        assert!(player.model.held());
        assert_ne!(player.actor.action_flags2 & 8, 0);
        for tick in 0..7 {
            port.update(Pad::default());
            player
                .tick(data, stage, &port, control, &mut mission, &mut || 0)
                .unwrap();
            assert_eq!(player.actor.action, 1);
            assert_eq!(player.model.blending(), tick < 5);
        }
        assert_eq!(player.actor.step, 2);
        assert!(!player.model.held());
        assert_eq!(player.actor.action_flags2 & 8, 0);
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_first_actions_after_guard() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::{input::TRIANGLE, save::Save};

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    for hero in [Hero::Rin, Hero::Ayame] {
        for (guard, attack, item) in [(CIRCLE, SQUARE, TRIANGLE), (R1, TRIANGLE, SQUARE)] {
            let mut save = Save::default();
            if guard == R1 {
                assert!(save.settings.remap(4, 1));
                assert!(save.settings.remap(0, 2));
            }
            let kit = save.loadout(hero);
            let control = Control {
                pad: save.settings.controls(),
                ..Default::default()
            };
            for (press, button) in [(10, attack), (10, item), (11, attack), (11, item)] {
                let mut w = kit.load_world(&assets, 0, Mission::new(0, 1), &save)?;
                w.story = None;
                w.mission.game.cutscene_status = 0;
                w.mission.game.cutscene_mode = 0;
                w.mission.game.hidden = false;
                let mut port = Port::default();
                let mut tick = |w: &mut tenchu_kurenai::world::World, buttons, y| {
                    port.update(Pad {
                        buttons,
                        left: [127, y],
                        ..Default::default()
                    });
                    w.tick(&port, control, &mut || 7)
                };
                for _ in 0..10 {
                    tick(&mut w, guard, 127)?;
                }
                assert_eq!(w.player.actor.motion, 0x12);
                // The six-field press history first reaches neutral on field 16.
                for field in 10..=16 {
                    tick(&mut w, if field == press { button } else { 0 }, 127)?;
                    if field < 16 {
                        assert_eq!(w.player.actor.action, 1);
                    }
                }
                if press == 10 {
                    assert_eq!(w.player.actor.action, 1);
                    assert!(w.player.item.held.is_none());
                } else if button == attack {
                    assert_eq!(w.player.actor.action, 0x33);
                    tick(&mut w, 0, 127)?;
                    assert_eq!(w.player.actor.motion, 84);
                } else {
                    assert_eq!(w.player.actor.motion, 0x81);
                    assert!(w.player.item.held.is_some());
                    // R2 changes the hook's direct camera flag. Movement
                    // reads that flag one field behind the camera.
                    for (buttons, direct, level) in [(R2, false, 0), (R2, false, 2), (0, true, 2)] {
                        tick(&mut w, buttons, 0)?;
                        assert_eq!(
                            (w.camera.view().direct, w.player.input.level),
                            (direct, level)
                        );
                    }
                    // The attack press cancels the hook, then remains
                    // buffered through the return to neutral.
                    tick(&mut w, attack, 127)?;
                    assert!(w.player.item.held.is_none());
                    for _ in 21..25 {
                        tick(&mut w, 0, 127)?;
                        assert_eq!(w.player.actor.action, 1);
                    }
                    tick(&mut w, 0, 127)?;
                    assert_eq!(w.player.actor.action, 0x33);
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_lock_turn() {
    fixture(|stage, data, mut player, control| {
        let mut port = Port::default();
        let mut mission = Mission::new(0, 1);
        let origin = player.actor.position;
        mission.master.precaution = 17;
        mission
            .combat
            .targets
            .push(tenchu_kurenai::combat::Opponent {
                id: 1,
                category: 1000,
                life: 1.,
                stage_position: origin - Vec3::Z * 100.,
                ..Default::default()
            });
        for tick in 0..6 {
            port.update(Pad {
                buttons: R2,
                left: [127, 254],
                ..Pad::default()
            });
            player
                .tick(data, stage, &port, control, &mut mission, &mut || 0)
                .unwrap();
            assert_eq!(player.actor.action, 2);
            if tick == 2 {
                assert!((player.actor.rotation.y - (stage.start.yaw - 0.41887903)).abs() < 1e-6);
            }
            if tick < 5 {
                assert_eq!(player.actor.position.x, origin.x);
            }
        }
        assert_eq!(player.actor.motion, 5);
        assert!(player.actor.position.x < origin.x);
        assert!(player.actor.rotation.y.abs() < 1e-6);
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_jump() {
    fixture(|stage, data, _, control| {
        for running in [false, true] {
            let mut player = Player::new(data, stage.start).unwrap();
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            let landing = match (running, data.definition.hero) {
                (true, _) => 42,
                (false, Hero::Rin) => 46,
                (false, Hero::Ayame) => 45,
            };
            let launch = if running { 2 } else { 7 };
            for tick in 0..=landing + 18 {
                let before = player.actor.position;
                mission.hit_events.clear();
                port.update(Pad {
                    buttons: if tick == 0 { CROSS } else { 0 },
                    left: [127, if running && tick < 37 { 254 } else { 127 }],
                    ..Pad::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                assert_eq!(
                    super::audio_tests::actor_sounds(&mission, c.id).contains(&79),
                    tick == launch
                );
                if tick == launch {
                    assert!(
                        mission
                            .hit_events
                            .contains(&tenchu_kurenai::mission::HitEvent::Sound(c.id, 79, before))
                    );
                    assert_ne!(before, c.position);
                }
                if tick == launch && running {
                    assert!((c.position.x - 2725.073).abs() < 0.001);
                    let y = match data.definition.hero {
                        Hero::Rin => -1521.7,
                        Hero::Ayame => -1523.0906,
                    };
                    assert!((c.position.y - y).abs() < 0.001);
                }
                if (launch..landing).contains(&tick) {
                    if tick > launch {
                        assert!(c.position.y < -1508.0);
                    }
                    assert_eq!(c.motion, 72);
                }
                assert_eq!(c.action_flags2 & 0x80 != 0, tick == landing);
                if tick >= landing {
                    assert_eq!(c.position.y, -1508.0);
                }
                if tick == landing + 1 {
                    assert_eq!(c.motion, 73);
                }
            }
            assert_eq!(player.actor.action, 1);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_repeat_air_jumps() {
    fixture(|stage, data, _, control| {
        for (enabled, presses, expected) in [
            (false, &[21, 40][..], &[21][..]),
            (true, &[21, 40, 60], &[21, 40, 60]),
            // Press at animation index 7. The buffered button survives
            // to index 11. Holding the previous jump does not repeat it.
            (true, &[21, 29], &[21, 33]),
            (true, &[], &[21]),
        ] {
            let mut player = Player::new(data, stage.start).unwrap();
            let mut mission = Mission::new(0, 1);
            mission.register_player(&mut player.actor);
            mission.practice.actions.repeat_jumps = enabled;
            let mut pad = Port::default();
            let mut launches = Vec::new();
            for field in 0..=150 {
                let jump =
                    field == 0 || presses.contains(&field) || (presses.is_empty() && field >= 21);
                pad.update(Pad {
                    buttons: if jump { CROSS } else { 0 },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &pad, control, &mut mission, &mut || 0)
                    .unwrap();
                if (player.actor.action, player.actor.step) == (0x16, 0) {
                    launches.push(field);
                }
            }
            assert_eq!(launches, expected);
            assert_eq!(player.actor.action, 1);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_wall_rebound() {
    fixture(|stage, data, _, mut control| {
        let mut start = stage.start;
        start.position = [4000., -1300., -1487.5];
        start.yaw = -std::f32::consts::FRAC_PI_2;
        control.view.yaw = start.yaw;
        let ayame = data.definition.hero == Hero::Ayame;
        // Player_TriangleJumpAndKabekakeJumpCheck samples the wall-run
        // release before advancing motion, while the frame index is < 9.
        for (skill, repeat, release, landing) in [
            (0, false, 32, if ayame { 96 } else { 93 }),
            (0x40, false, 39, if ayame { 112 } else { 108 }),
            (0x40, false, 40, 85),
            (0x40, true, 31, if ayame { 72 } else { 70 }),
        ] {
            let mut player = Player::new(data, start).unwrap();
            player.actor.abilities = unlocked_abilities(data.definition.hero, skill);
            let mut mission = Mission::new(0, 1);
            mission.register_player(&mut player.actor);
            let mut port = Port::default();
            mission.practice.actions.repeat_jumps = repeat;
            for tick in 0..=landing + 34 {
                port.update(Pad {
                    buttons: if matches!(tick, 0 | 15) || (30..release).contains(&tick) {
                        CROSS
                    } else {
                        0
                    },
                    left: [127, if tick < 34 { 254 } else { 127 }],
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                match tick {
                    29 => {
                        assert_eq!((c.action, c.motion), (0x16, 0x4c));
                        assert_eq!(c.action_flags2 & 0x20400, 0x400);
                        assert!(c.wall_normal.x < -1.);
                    }
                    30 if repeat => assert_eq!((c.action, c.step), (0x16, 0)),
                    30 => assert_eq!(c.action, if skill == 0 { 0x18 } else { 0x3a }),
                    38 | 40 if repeat => assert_eq!((c.action, c.motion), (0x16, 0x4c)),
                    38 if skill != 0 => assert_eq!((c.motion, player.model.index), (0xe0, 8)),
                    40 => match release {
                        32 => assert_eq!((c.action, c.motion), (0x18, 0x51)),
                        39 => assert_eq!((c.action, c.motion), (0x18, 0x50)),
                        _ => assert_eq!((c.action, c.motion), (0x3a, 0xe0)),
                    },
                    t if t == landing => {
                        assert_eq!(
                            (c.motion, c.position.y),
                            (if repeat { 0x4d } else { 0x49 }, -1300.)
                        );
                        assert_eq!(c.position.x < 4000., !repeat && release < 40);
                    }
                    _ => (),
                }
            }
            assert_eq!((player.actor.action, player.camera_action), (1, 0));
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_air_actions() {
    fixture(|stage, data, _, control| {
        for (key, press, flight, land, landing_motion) in
            [(CROSS, 25, 76, 65, 77), (SQUARE, 37, 82, 48, 83)]
        {
            let mut player = Player::new(data, stage.start).unwrap();
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            for tick in 0..=land {
                mission.hit_events.clear();
                port.update(Pad {
                    buttons: if tick == 0 {
                        CROSS
                    } else if tick == press {
                        key
                    } else {
                        0
                    },
                    ..Pad::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                if tick == press + 1 {
                    assert_eq!(player.actor.motion, flight);
                }
                assert_eq!(
                    super::audio_tests::actor_sounds(&mission, player.actor.id).contains(&80),
                    key == CROSS && tick == 27
                );
            }
            assert_eq!(player.actor.motion, landing_motion);
            assert_eq!(player.actor.position.y, -1508.0);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_fall() {
    fixture(|stage, data, _, control| {
        for (drop, land, end) in [(180.0, 19, 37), (700.0, 52, 172)] {
            let mut start = stage.start;
            start.position[1] -= drop;
            let mut player = Player::new(data, start).unwrap();
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            for tick in 0..=end {
                port.update(Pad::default());
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                if tick < end {
                    assert_eq!(c.action, 0x19);
                }
                if tick == land {
                    assert_ne!(c.action_flags2 & 0x80, 0);
                    assert_eq!(c.motion, 69);
                    assert_eq!(c.position.y, -1508.0);
                }
                if tick == land + 1 {
                    let hard = drop > 600.0;
                    assert_eq!(c.motion, if hard { 70 } else { 73 });
                    assert_eq!(
                        player.events.contains(&Event::Noise {
                            distance: 1000,
                            kind: 2,
                            difficulty: 4
                        }),
                        hard
                    );
                }
            }
            assert_eq!(player.actor.action, 1);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_ledge() {
    fixture(|stage, data, _, control| {
        let mut start = stage.start;
        start.position = [10430.0, -1830.0, 437.5];
        start.yaw = -std::f32::consts::FRAC_PI_2;
        let catch = match data.definition.hero {
            Hero::Rin => 3,
            Hero::Ayame => 1,
        };
        for (left, end) in [
            ([127, 0], catch + 84),
            ([127, 254], catch + 25),
            ([0, 127], 127),
            ([254, 127], 66),
        ] {
            let mut player = Player::new(data, start).unwrap();
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            for tick in 0..=end {
                port.update(Pad {
                    left: if tick < 21 || (tick >= 66 && left[0] != 0) {
                        [127, 127]
                    } else {
                        left
                    },
                    ..Pad::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                if tick == catch {
                    assert_eq!((c.action, c.step, c.ledge.flags), (0x1a, 0, 0x20));
                    assert_eq!(c.ledge.anchor, Vec3::new(10500.0, -1900.0, 437.5));
                }
                if tick == catch + 23 && left[0] == 127 {
                    let target = i16::from(data.definition.hero == Hero::Rin);
                    assert_eq!(
                        player.model.shapes[2..]
                            .iter()
                            .map(|h| h.target)
                            .collect::<Vec<_>>(),
                        [target; 2]
                    );
                }
                if tick == catch + 24 && left[0] == 127 {
                    assert_eq!(c.motion, 100);
                    assert_eq!(c.action, if left[1] == 0 { 0x1a } else { 0x1b });
                    if left[1] != 0 && data.definition.hero == Hero::Rin {
                        for h in &player.model.shapes[2..] {
                            assert_eq!((h.source, h.target, h.step), (1, 0, 1.));
                        }
                    }
                }
                if tick == 46 && left[0] != 127 {
                    assert_eq!(c.motion, if left[0] == 0 { 96 } else { 97 });
                    assert!(((c.position.z - 437.5).abs() - 20.4).abs() < 0.001);
                }
            }
            let c = &player.actor;
            match left {
                [127, 0] => {
                    assert_eq!(c.action, 1);
                    assert!(c.position.x > 10550.0);
                    assert_eq!(c.position.y, -1900.0);
                    assert_eq!(player.camera_dummy_height, None);
                }
                [254, 127] => assert_eq!((c.action, c.motion, c.step), (0x1a, 100, 2)),
                _ => {
                    assert_eq!((c.action, c.motion), (0x1b, 69));
                    assert_eq!(c.action_flags & 0x40, 0);
                    assert_ne!(c.action_flags2 & 0x10, 0);
                }
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_crouch_rolls() {
    fixture(|stage, data, _, mut control| {
        control.view.eye = Vec3::new(stage.start.yaw.sin(), 0.0, stage.start.yaw.cos());
        for (left, motion) in [
            ([127, 0], 111),
            ([127, 254], 112),
            ([0, 127], 113),
            ([254, 127], 114),
            ([127, 127], 115),
        ] {
            let mut player = Player::new(data, stage.start).unwrap();
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            for tick in 0..=61 {
                port.update(Pad {
                    buttons: match tick {
                        14 => R1 | CROSS,
                        61 => 0,
                        _ => R1,
                    },
                    left: if (5..=17).contains(&tick) {
                        left
                    } else {
                        [127, 127]
                    },
                    ..Pad::default()
                });
                let before = player.actor.position;
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                let moved = (c.position - before).length();
                if tick == 7 && motion == 111 {
                    assert_eq!(c.motion, 107);
                    assert!((moved - 2.2).abs() < 0.001);
                }
                if tick == 15 {
                    assert_eq!(c.motion, motion);
                    assert_eq!(c.action_flags2 & 0x78, 0x78);
                    if motion != 115 {
                        assert!((moved - 15.5).abs() < 0.001);
                    }
                }
                if tick == 54 {
                    assert_eq!((c.action, c.motion), (8, 106));
                    assert_eq!(c.action_flags2 & 0xe0, 0);
                    if motion == 115 {
                        assert!((c.rotation.y - stage.start.yaw).abs() > 3.0);
                    }
                }
            }
            assert_eq!(player.actor.action, 1);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_roll_off_roof() {
    fixture(|stage, data, _, mut control| {
        // Roll from the same edge in four orientations. Holding Square before
        // leaving the roof only starts a strike at the roll's motion event.
        for (yaw, left, roll, square, strike) in [
            (3, [127, 0], 111, 20, 27),
            (1, [127, 254], 112, 20, 33),
            (0, [0, 127], 113, 20, 31),
            (2, [254, 127], 114, 20, 31),
            (3, [127, 0], 111, 99, 99),
        ] {
            let mut start = stage.start;
            start.position[0] += 200.;
            start.yaw = yaw as f32 * std::f32::consts::FRAC_PI_2;
            control.view.yaw = start.yaw;
            control.view.eye = Vec3::new(start.yaw.sin(), 0., start.yaw.cos());
            let mut p = Player::new(data, start).unwrap();
            let mut port = Port::default();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut p.actor);
            let mut landed = false;
            for tick in 0..140 {
                port.update(Pad {
                    buttons: R1
                        | if tick == 14 {
                            CROSS
                        } else if tick >= square {
                            SQUARE
                        } else {
                            0
                        },
                    left: if (5..=17).contains(&tick) {
                        left
                    } else {
                        [127, 127]
                    },
                    ..Pad::default()
                });
                p.tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                let c = &p.actor;
                if tick == 15 {
                    assert_eq!(c.motion, roll);
                }
                if tick < strike {
                    assert_ne!(c.action, 0x32);
                } else if tick == strike {
                    assert_eq!(
                        (c.action, c.motion, c.action_flags & 4),
                        (0x32, if square == 99 { 69 } else { roll }, 4)
                    );
                } else if c.step == 2 {
                    assert_eq!((c.action, c.motion, c.action_flags & 4), (0x32, 83, 0));
                    landed = true;
                    break;
                } else {
                    assert_eq!((c.action, c.motion), (0x32, 82));
                }
            }
            assert!(landed);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_knuckle_mounts() {
    fixture(|stage, data, mut player, control| {
        let mut m = Mission::new(0, 1);
        m.selection.chosen[0] = tenchu_assets::kurenai::items::Stack {
            item: 0x2760,
            count: 1,
        };
        m.equip_loadout(&data.items, &mut player.actor, 0);
        assert!(!m.score.no_items);
        let tick = |p: &mut Player, m: &mut Mission| {
            p.tick(data, stage, &Port::default(), control, m, &mut || 7)
                .unwrap()
        };
        tick(&mut player, &mut m);
        assert!(player.weapons.knuckles(&player.model, 0).is_none());
        tick(&mut player, &mut m);
        let [first, second] = player.weapons.knuckles(&player.model, 0).unwrap();
        assert_eq!(first, player.model.bone(5));
        let left = player.model.bone(7);
        assert_eq!(second.w_axis, left.w_axis);
        assert!(second.x_axis.abs_diff_eq(-left.x_axis, 0.00001));
        assert!(second.y_axis.abs_diff_eq(left.y_axis, 0.00001));
        assert!(second.z_axis.abs_diff_eq(-left.z_axis, 0.00001));
        assert!(player.weapons.knuckles(&player.model, 1).is_none());
        player.actor.action_flags2 |= 0x1000000;
        tick(&mut player, &mut m);
        assert!(player.weapons.knuckles(&player.model, 0).is_none());
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_step_layers() {
    use tenchu_kurenai::{particles::Task, projection::Projection};
    fixture(|stage, data, _, control| {
        for costume in 0..3 {
            let mut player = Player::new(data, stage.start).unwrap();
            let mut mission = Mission::new(0, 1);
            mission.equip_loadout(&data.items, &mut player.actor, costume);
            let mut port = Port::default();
            let view = Projection::player(
                View {
                    eye: player.actor.position + Vec3::new(0., -80., 350.),
                    target: player.actor.position,
                    ..Default::default()
                },
                450.,
            );
            for tick in 0..=8 {
                port.update(Pad {
                    left: [127, 254],
                    buttons: R2 | if tick == 0 { CROSS } else { 0 },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                mission.tick_particles(stage, data, view, &mut || 0);
                if tick == 6 {
                    assert!(player.events.contains(&Event::Dash(0)));
                }
            }
            let colors = mission
                .particles
                .tasks
                .iter()
                .filter_map(|task| match task {
                    Task::Animation(a) if a.kind == 321 => a.particles.first().map(|p| p.color),
                    _ => None,
                })
                .collect::<Vec<_>>();

            let skin = [38, 26, 23, 60];
            let cloth = [50, 44, 40, 60];
            let expected = match (data.definition.hero, costume) {
                (Hero::Rin, 0) => [skin, cloth, cloth],
                (Hero::Rin, 1) => [[18, 21, 33, 60], cloth, cloth],
                (Hero::Rin, _) => [skin; 3],
                (Hero::Ayame, 0) => [[40, 32, 40, 60], cloth, cloth],
                (Hero::Ayame, _) => [[10, 10, 10, 60], cloth, cloth],
            };
            assert_eq!(colors, expected);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_step() {
    fixture(|stage, data, _, control| {
        for (left, motion) in [
            ([127, 254], 101),
            ([127, 0], 102),
            ([254, 127], 103),
            ([0, 127], 104),
        ] {
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            let mut player = Player::new(data, stage.start).unwrap();
            for tick in 0..=30 {
                let before = player.actor.position;
                port.update(Pad {
                    left: if tick < 4 { left } else { [127, 127] },
                    buttons: match tick {
                        0 => R2 | CROSS,
                        1..=3 => R2,
                        24.. if motion == 101 => R1,
                        _ => 0,
                    },
                    ..Pad::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                if tick == 1 || tick == 2 {
                    let distance = (c.position - before).length();
                    let expected = if tick == 1 { 12.0 } else { 11.52 };
                    assert_eq!(c.motion, motion);
                    assert!((distance - expected).abs() < 0.001);
                    assert_eq!(player.offset_prohibition, 11 - tick);
                }
                if tick == 27 {
                    assert_eq!(c.action, 0xb);
                }
                if motion == 101 && tick == 28 {
                    assert_eq!(c.action, 8);
                }
            }
            assert_eq!(player.actor.action, if motion == 101 { 8 } else { 1 });
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_indoor_camera_regions() -> tenchu_assets::Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let room = assets.stage(0)?.indoor;
    assert!(room.contains([2400., 2000., -8200.]));
    // The upper Z access on this map reads 0x00000003 past the last row,
    // extending the room beyond the -7000 edge in the actual record.
    assert!(room.contains([3100., -15000., -400.]));
    assert!(room.contains([2730., 0., 0.]));
    assert!(!room.contains([2730., 0., 1.]));
    assert!(!room.contains([2399., 0., -7900.]));
    for ep in [5, 6, 21, 23, 24, 35] {
        let room = assets.stage(ep)?.indoor;
        assert!(room.contains([655., -500., -7847.]));
        assert!(room.contains([2100., 0., -7450.]));
        assert!(!room.contains([2101., 0., -7450.]));
    }
    for ep in [7, 8, 25] {
        let room = assets.stage(ep)?.indoor;
        assert!(room.contains([10700., 0., 0.]));
        assert!(!room.contains([10699., 0., 0.]));
    }
    for ep in [9, 10, 26, 27, 36] {
        let stage = assets.stage(ep)?;
        assert!(stage.indoor.contains(stage.start.position));
    }
    for ep in [15, 16, 17, 29, 30, 31, 38, 39] {
        let room = assets.stage(ep)?.indoor;
        assert!(room.contains([5800., 0., -9000.]));
        assert!(room.contains([20784., 0., -8465.]));
        assert!(!room.contains([12155., 0., -1578.]));
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_crawl_regions() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(2).unwrap();
    let entrance = [4955.0, -1907.0, -1440.0];
    let mut p = entrance;
    assert_eq!(stage.crawl_region(&mut p, entrance, 0), 4);
    assert_eq!(p[2], -1450.0);
    assert_eq!(stage.crawl_region(&mut p, entrance, 2), 0);
    assert_eq!(stage.crawl_region(&mut p, stage.start.position, 0), 1);
    for (episode, direction) in [(15, 6), (16, 0), (17, 0)] {
        let stage = assets.stage(episode).unwrap();
        let p = [19350.0, -2170.0, -7827.5];
        let mut probe = p;
        assert_eq!(stage.events[1].raw(p), 35);
        assert_eq!(stage.crawl_region(&mut probe, p, 0), direction);
    }
    for episode in [7, 25] {
        let stage = assets.stage(episode).unwrap();
        let p = [17645.0, -3045.0, -2232.5];
        let mut probe = p;
        assert_eq!(stage.crawl_region(&mut probe, p, 0), 6);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_crawl_through() {
    use std::f32::consts::FRAC_PI_2;
    fixture(|stage, data, _, control| {
        for (x, yaw, exit) in [(4955.0, FRAC_PI_2, 224), (4530.0, -FRAC_PI_2, 229)] {
            let mut start = stage.start;
            start.position = [x, -1925.0, -1450.0];
            start.yaw = yaw;
            let mut player = Player::new(data, start).unwrap();
            player.actor.change_action(8);
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            for tick in 0..=exit + 24 {
                port.update(Pad {
                    buttons: R1,
                    left: [127, if tick >= 3 { 0 } else { 127 }],
                    ..Pad::default()
                });
                let before = player.actor.position;
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                match tick {
                    7 => assert_eq!(c.action, 9),
                    8 => assert_eq!(c.action, 10),
                    34 => {
                        assert_eq!(c.motion, 152);
                        assert!((c.position.x - c.stage_position.x).abs() > 95.0);
                    }
                    37 => assert_eq!(c.position, c.stage_position),
                    90..=180 => {
                        assert_eq!((c.action, c.step), (10, 13));
                        assert!((c.position.x - before.x + 1.5 * yaw.signum()).abs() < 0.001);
                    }
                    t if t == exit => assert_eq!((c.action, c.step, c.motion), (12, 14, 153)),
                    _ => (),
                }
            }
            assert_eq!((player.actor.action, player.actor.motion), (8, 106));
            assert!((player.actor.position.x - x).abs() > 450.0);
            assert_eq!(player.actor.position.y, -1907.0);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_wall_cloth() {
    use tenchu_kurenai::{
        particles::render::{self, Blend, Primitive},
        projection::Projection,
    };
    fixture(|stage, data, _, mut control| {
        if data.definition.hero != Hero::Ayame {
            return;
        }
        let mut start = stage.start;
        start.position = [4955., -1925., -1450.];
        start.yaw = std::f32::consts::FRAC_PI_2;
        control.view.yaw = 0.;
        let mut player = Player::new(data, start).unwrap();
        player.actor.abilities = unlocked_abilities(Hero::Ayame, 1 << 9);
        let mut m = Mission::new(0, 1);
        m.register_player(&mut player.actor);
        let mut port = Port::default();
        let projection = Projection::player(
            View {
                eye: player.actor.position + Vec3::new(25., -80., 420.),
                target: player.actor.position,
                ..Default::default()
            },
            450.,
        );
        for tick in 0..=180 {
            port.update(Pad {
                buttons: R1 | if (20..110).contains(&tick) { CIRCLE } else { 0 },
                ..Default::default()
            });
            player
                .tick(data, stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            m.tick_particles(stage, data, projection, &mut || 0);
            let mut triangles = 0;
            render::cloth(&m.particles, projection, |blend, primitive| {
                assert_eq!(blend, Blend::Subtract);
                let Primitive::Triangle(vertices) = primitive else {
                    panic!()
                };
                assert!(vertices.iter().all(|p| p.position.is_finite()));
                triangles += 1;
            });
            if tick == 32 {
                assert!(player.events.contains(&Event::StealthCloth(true)));
            }
            // Losing the wall flag at tick 110 releases the cloth on
            // the next status pass. Motion 229 issues its own kill later.
            if tick == 111 || tick == 121 {
                assert!(player.events.contains(&Event::StealthCloth(false)));
            }
            assert_eq!(
                triangles,
                if (33..172).contains(&tick) { 128 } else { 0 },
                "tick {tick}"
            );
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_wall_attach() {
    fixture(|stage, data, _, mut control| {
        let mut start = stage.start;
        start.position = [4955.0, -1925.0, -1450.0];
        start.yaw = std::f32::consts::FRAC_PI_2;
        control.view.yaw = 0.0;
        for (axis, motion, x) in [(0, 138, 4955.0), (254, 137, 5028.5)] {
            let mut player = Player::new(data, start).unwrap();
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            for tick in 0..=89 {
                port.update(Pad {
                    buttons: if tick < 75 { R1 } else { 0 },
                    left: [if (21..=70).contains(&tick) { axis } else { 127 }, 127],
                    ..Pad::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                match tick {
                    0 => assert_eq!(c.action, 0x1c),
                    14 => {
                        assert_eq!((c.motion, player.camera_action), (136, 10));
                        assert_ne!(c.action_flags & 8, 0);
                        assert!(c.rotation.y.abs() < 1e-6);
                    }
                    70 => {
                        assert_eq!(c.motion, motion);
                        assert_eq!(player.wall_state(), 2);
                        assert!((c.position.x - x).abs() < 0.001);
                        assert!((c.position.z + 1451.0663).abs() < 0.001);
                    }
                    72 => assert_eq!(player.wall_state(), 1),
                    75 => assert_eq!(c.action_flags & 8, 0),
                    _ => (),
                }
            }
            assert_eq!(player.actor.action, 1);
            assert!((player.actor.rotation.y - start.yaw).abs() < 1e-6);
            assert_eq!(player.wall_camera_yaw(), None);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_wall_release() {
    fixture(|stage, data, _, mut control| {
        let mut start = stage.start;
        start.position = [4955.0, -1925.0, -1450.0];
        start.yaw = std::f32::consts::FRAC_PI_2;
        control.view.yaw = 0.0;
        for key in [CROSS, CIRCLE] {
            if key == CIRCLE && data.definition.hero != Hero::Rin {
                continue;
            }
            let mut player = Player::new(data, start).unwrap();
            if key == CIRCLE {
                player.actor.abilities = unlocked_abilities(data.definition.hero, 1 << 9);
            }
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            for tick in 0..=62 {
                port.update(Pad {
                    buttons: R1 | if tick == 21 { key } else { 0 },
                    ..Pad::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                if tick == 22 && key == CROSS {
                    assert_eq!((c.action, c.step), (0xf, 0));
                    assert_eq!(c.action_flags & 8, 0);
                }
                if tick == 23 {
                    assert_eq!(c.motion, if key == CROSS { 111 } else { 148 });
                }
                assert_eq!(player.whistle_requested, key == CIRCLE && tick == 59);
                if player.whistle_requested {
                    assert_whistle(&mission, c.id, 0);
                }
            }
            assert_eq!(player.actor.action, if key == CROSS { 8 } else { 0x1c });
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_ceiling() {
    fixture(|stage, data, _, mut control| {
        if data.definition.hero != Hero::Ayame {
            return;
        }
        let mut start = stage.start;
        start.position = [1561.1769, -1454.2395, -6334.8433];
        start.yaw = 0.0;
        for (ability, precaution, release) in [(0, 0, 0), (4, 16, 0), (4, 0, 141), (4, 0, 1300)] {
            let mut player = Player::new(data, start).unwrap();
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            control.pending_precaution = precaution;
            player.actor.abilities = unlocked_abilities(data.definition.hero, ability);
            let end = match release {
                0 => 22,
                141 => 197,
                _ => 1279,
            };
            let mut warnings = Vec::new();
            let mut second = Port::default();
            for tick in 0..=end {
                port.update(Pad {
                    buttons: if tick == 0 {
                        CROSS
                    } else if tick >= 3 && (tick < release || release == 0) {
                        R1
                    } else {
                        0
                    },
                    ..Pad::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                match (release, tick) {
                    (1300, 863) => assert_eq!(port.vibration.motors, [0, 50]),
                    (1300, 893) => assert_eq!(port.vibration.motors, [0, 65]),
                    (1300, 1223) => assert_eq!(port.vibration.motors, [0, 0]),
                    _ => (),
                }
                mission.actuate([&mut port, &mut second], true);
                mission.hit_events.clear();
                let c = &player.actor;
                if release == 0 {
                    assert_ne!(c.action, 0x66);
                    continue;
                }
                for event in &player.events {
                    if let Event::Vibration { large, frames, .. } = event {
                        warnings.push((tick, *large, *frames, player.quake_requests));
                    }
                }
                match tick {
                    21 => assert_eq!((c.action, c.step), (0x66, 0)),
                    22 => assert_eq!(
                        (c.motion, player.camera_action, player.climb_stamina),
                        (219, 15, 5995)
                    ),
                    75 => assert_eq!((c.motion, player.camera_action), (221, 16)),
                    1221 => assert_eq!(player.climb_stamina, 0),
                    1222 => assert_eq!((c.step, player.climb_stamina), (20, -5)),
                    1279 => assert_eq!((c.action, player.climb_stamina), (8, 6000)),
                    _ => (),
                }
            }
            if release == 141 {
                assert_eq!(warnings, [(141, 0, 1, 0)]);
                assert_eq!((player.actor.action, player.actor.motion), (0x19, 73));
            } else if release == 1300 {
                assert_eq!(
                    &warnings[..3],
                    &[(862, 50, 30, 1), (892, 65, 30, 2), (923, 65, 30, 1)]
                );
                assert_eq!(warnings.last(), Some(&(1222, 0, 1, 0)));
            }
        }
    });
}

fn assert_whistle(m: &Mission, id: usize, variant: usize) {
    let calls: Vec<_> = super::audio_tests::actor_sounds(m, id)
        .into_iter()
        .filter(|s| (70..=72).contains(s))
        .collect();
    assert_eq!(calls, [70 + variant as u16]);
    assert_eq!(m.items.sound_delay[4], [40, 60, 100][variant]);
    assert_eq!(m.items.whistle, 0x8000 | variant as u16);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_whistle_and_search() {
    fixture(|stage, data, mut player, control| {
        let hero = data.definition.hero;
        let mut port = Port::default();
        let mut mission = Mission::new(0, 1);
        player.actor.abilities =
            unlocked_abilities(hero, if hero == Hero::Ayame { 1 << 10 } else { 1 << 9 });
        for tick in 0..=122 {
            port.update(Pad {
                buttons: R1 | if (9..61).contains(&tick) { CIRCLE } else { 0 },
                ..Pad::default()
            });
            player
                .tick(data, stage, &port, control, &mut mission, &mut || 0)
                .unwrap();
            assert_eq!(
                player.searching_map(),
                hero == Hero::Ayame && (10..61).contains(&tick)
            );
            assert_eq!(player.whistle_requested, hero == Hero::Rin && tick == 47);
            match (hero, tick) {
                (Hero::Ayame, 49) => assert_eq!(player.actor.motion, 12),
                (Hero::Ayame, 61) => assert_eq!(player.actor.motion, 13),
                (Hero::Rin, 47) => {
                    assert_eq!(player.actor.motion, 149);
                    assert_whistle(&mission, player.actor.id, 0);
                }
                (_, 122) => assert_eq!((player.actor.action, player.actor.motion), (8, 106)),
                _ => (),
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_concealment() {
    fixture(|stage, data, mut player, control| {
        if data.definition.hero != Hero::Rin {
            return;
        }
        let mut port = Port::default();
        let mut mission = Mission::new(0, 1);
        player.actor.abilities = unlocked_abilities(Hero::Rin, 1 << 12);
        use tenchu_kurenai::{mission::HitEvent, particles::Task, projection::Projection};
        let projection = Projection::player(
            View {
                eye: player.actor.position + Vec3::new(0., -110., 500.),
                target: player.actor.position,
                ..Default::default()
            },
            450.,
        );
        let mut total = 0;
        for tick in 0..=374 {
            mission.hit_events.clear();
            let buttons = match tick {
                9 => R1 | L3,
                0..=99 => R1,
                150 => SQUARE,
                _ => 0,
            };
            port.update(Pad {
                buttons,
                ..Pad::default()
            });
            player
                .tick(data, stage, &port, control, &mut mission, &mut || 0)
                .unwrap();
            mission.tick_area_hits(&player.actor, false);
            mission.tick_particles(stage, data, projection, &mut || {
                total += 1;
                0
            });
            mission.tick_clash_flash(false, false);
            let actor = player.actor.id;
            assert_eq!(
                mission
                    .hit_events
                    .iter()
                    .any(|e| matches!(e,HitEvent::ObjectLoop{actor:a,sound:18,..} if *a==actor)),
                tick == 63
            );
            assert_eq!(
                mission
                    .hit_events
                    .contains(&HitEvent::StopObjectLoop { actor, sound: 18 }),
                tick == 264
            );
            if tick == 63 {
                assert!(super::audio_tests::actor_sounds(&mission, actor).contains(&62));
                assert_eq!(mission.clash_plates().count(), 2);
            }
            if tick == 65 || tick == 85 {
                // 32 bone puffs with random phase and 68 other rotating particles.
                assert_eq!(total, 32 * 20 + 68 * 19);
                let alpha: Vec<_> = mission
                    .particles
                    .tasks
                    .iter()
                    .filter_map(|task| match task {
                        Task::Animation(a) if matches!(a.kind, 254 | 255) => {
                            Some(a.particles[0].color[3])
                        }
                        _ => None,
                    })
                    .collect();
                let expected = if tick == 65 {
                    [9, 254, 0, 0, 0, 0]
                } else {
                    [8, 239, 9, 246, 0, 253]
                };
                assert_eq!(alpha, expected);
            }
            let field = mission.combat.targets.iter().find(|o| o.category == 0x2789);
            assert_eq!(field.is_some(), (63..373).contains(&tick));
            if let Some(field) = field {
                assert_eq!(field.owner, Some(player.actor.id));
                assert!(matches!(
                    field.strike.hits[0],
                    tenchu_kurenai::combat::Hit::Cylinder {
                        radius: 50.,
                        height: -180.,
                        ..
                    }
                ));
            }
            let hidden = (63..374).contains(&tick);
            assert_eq!(player.actor.status & 0x10 != 0, hidden);
            assert_eq!(player.model.render_flags & 0x20000 != 0, hidden);
            match tick {
                63 => assert!(matches!(&player.effects[..],[
                    Effect::Fade{kind:4,frames:10},Effect::Hit{id:156,position:Some(a),..},
                    Effect::Konoha{position:b,frames:310}
                ] if a==b && (a.x-2647.771).abs()<0.001)),
                150 => assert_eq!(
                    (player.actor.action, player.input.buttons.buffered & SQUARE),
                    (1, 0)
                ),
                373 => assert_eq!(player.actor.status_time, 0),
                374 => {
                    assert_eq!(super::audio_tests::actor_sounds(&mission, actor), [62]);
                    assert!(matches!(player.effects[..], [Effect::Hit { id: 111, .. }]));
                }
                _ => (),
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_hide_run() {
    fixture(|stage, data, _, control| {
        if data.definition.hero != Hero::Ayame {
            return;
        }
        for cancel in [0, CIRCLE, CROSS] {
            let mut player = Player::new(data, stage.start).unwrap();
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            player.actor.abilities = unlocked_abilities(Hero::Ayame, 1 << 11);
            for tick in 0..=72 {
                let key = match tick {
                    9 => L3,
                    19 if cancel == CROSS => CROSS,
                    25 if cancel == CIRCLE => CIRCLE,
                    _ => 0,
                };
                let left = if tick > 12 && cancel == CROSS {
                    [254, 127]
                } else {
                    [127, 127]
                };
                port.update(Pad {
                    buttons: R1 | key,
                    left,
                    ..Pad::default()
                });
                let old = player.actor.position;
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                let distance = (c.position - old).with_y(0.0).length();
                match tick {
                    10 => assert!(matches!(player.effects[..], [Effect::Hit { id: 73, .. }])),
                    11 => assert!((distance - 18.0).abs() < 0.001),
                    12 => assert!((distance - 17.64).abs() < 0.001),
                    19 if cancel == CROSS => {
                        assert_eq!(c.action, 17);
                        assert!((c.rotation.y - stage.start.yaw + 0.20943952).abs() < 0.0001);
                        break;
                    }
                    25 if cancel == CIRCLE => assert!((distance - 13.0).abs() < 0.001),
                    40 if cancel == 0 => assert_eq!(c.motion, 9),
                    41 => assert_eq!(c.motion, 10),
                    72 => assert_eq!(c.action, 8),
                    _ => (),
                }
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_weapon_history() {
    fixture(|stage, data, mut player, control| {
        let mut port = Port::default();
        let mut mission = Mission::new(0, 1);
        let ayame = data.definition.hero == Hero::Ayame;
        for tick in 0..=110 {
            port.update(Pad {
                buttons: match tick {
                    0 => CROSS,
                    37 => SQUARE,
                    _ => 0,
                },
                ..Pad::default()
            });
            let sword = &player.weapons.primary;
            let start = sword.current.end;
            let end = sword.previous.end;
            player
                .tick(data, stage, &port, control, &mut mission, &mut || 0)
                .unwrap();
            let strike = &player.actor.strike;
            // Rin lands before motion 82 reaches its attack command on frame 15.
            if ayame && (46..54).contains(&tick) {
                assert_eq!((strike.id, strike.damage, strike.flags), (2, 8.0, 0x9001));
                assert_eq!(
                    strike.hits[0],
                    Hit::Vector {
                        start,
                        end,
                        radius: 40.0
                    }
                );
                assert!(matches!(strike.hits[1], Hit::Vector { radius: 40.0, .. }));
                if tick == 46 {
                    assert!(
                        (start.x - 2748.5388).abs() < 0.001 && (end.y + 1702.9763).abs() < 0.001
                    );
                }
                if tick == 48 {
                    assert_eq!(player.actor.motion, 83);
                }
            } else {
                assert_eq!(strike.hits, [Hit::None; 2]);
            }
            if tick == 54 && ayame {
                assert_eq!(player.weapons.flags, 7);
            }
        }
        assert_eq!(player.weapons.flags, u16::from(ayame));
        assert_eq!(player.weapons.primary.visible, ayame);
        assert_eq!(mission.combat.attack_id, if ayame { 2 } else { 0 });
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_dual_weapon_weights() {
    fixture(|_, data, mut player, _| {
        if data.definition.hero != Hero::Ayame {
            return;
        }
        let mut combat = Combat::default();
        let c = &mut player.actor;
        player.model.scale = 0.5;
        let w = &mut player.weapons;
        w.update(&player.model, &data.weapons, 0);
        for event in &data.clip(82).unwrap().sequence.as_ref().unwrap().commands {
            if let Event::AttackOn(attack) = event.event
                && attack.damage == 8
            {
                c.attack_on(attack, &mut combat, w.primary.kind).unwrap();
            }
        }
        w.finish_action(c, &mut player.model);
        let [Hit::Vector { start: a, .. }, Hit::Vector { start: b, .. }] = c.strike.hits else {
            panic!("both hands should have active swings");
        };
        let first = w.primary.current;
        let second = w.secondary.as_ref().unwrap().current;
        assert_ne!(first.start, first.end);
        assert_eq!(a, (first.start + first.end) * 0.5);
        assert_ne!(second.start, second.end);
        assert_eq!(b, second.end);
        c.change_action(8);
        w.finish_action(c, &mut player.model);
        assert_eq!(c.strike.hits, [Hit::None; 2]);
    });
}

#[path = "attack_tests.rs"]
mod attacks;

#[path = "death_tests.rs"]
mod death;

#[path = "status_tests.rs"]
mod status;

#[path = "continue_tests.rs"]
mod game;

#[path = "swim_tests.rs"]
mod water;

#[path = "recovery_tests.rs"]
mod items;

#[path = "placement_tests.rs"]
mod placements;
#[path = "support_tests.rs"]
mod support;

#[path = "hook_tests.rs"]
pub(crate) mod hook;

#[path = "throw_tests.rs"]
mod throws;

#[path = "mine_tests.rs"]
mod mines;

#[path = "projectile_tests.rs"]
mod projectiles;

#[path = "caltrop_tests.rs"]
mod caltrops;

#[path = "magic_tests.rs"]
mod magic;

#[path = "weapon_tests.rs"]
mod weapons;

#[path = "arrow_tests.rs"]
mod arrows;

#[path = "tether_tests.rs"]
mod tether;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_walk_threshold_preserves_action_input() {
    use tenchu_kurenai::input::L3;
    fixture(|stage, data, _, control| {
        for (cutoff, y, button, speed) in [
            (None, 203, 0, 6.5),
            (Some(75), 233, 0, 3.5),
            (Some(75), 234, 0, 6.5),
            (Some(25), 190, 0, 6.5),
            (Some(25), 255, L3, 3.5),
        ] {
            let mut actor = Player::new(data, stage.start).unwrap();
            let mut port = Port::default();
            let mut m = Mission::new(0, 1);
            m.practice.walk_threshold = cutoff;
            for tick in 0..5 {
                port.update(Pad {
                    left: [127, y],
                    buttons: button,
                    ..Default::default()
                });
                let p = actor.actor.position;
                actor
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                assert_eq!(actor.input.level, if y > 202 { 2 } else { 1 });
                if tick >= 2 {
                    let distance = (actor.actor.position - p).with_y(0.).length();
                    assert!(
                        (distance - speed).abs() < 0.001,
                        "threshold {cutoff:?}, y {y}, step {distance}"
                    );
                }
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_whistle_item_cooldown() {
    use tenchu_kurenai::input::TRIANGLE;
    fixture(|stage, data, _, control| {
        for (variant, count) in [0, 0x8000, 0xffff].into_iter().enumerate() {
            let mut mission = Mission::new(0, 1);
            let mut player = Player::new(data, stage.start).unwrap();
            let mut port = Port::default();
            for _ in 0..6 {
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
            }
            player.actor.inventory = Default::default();
            assert!(player.actor.inventory.add(0x2739, 1));
            let whistle = Pad {
                buttons: TRIANGLE,
                ..Default::default()
            };
            let mut draws = 0;
            // The six-field input buffer keeps the request live across release.
            for input in [whistle, Pad::default(), whistle] {
                port.update(input);
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || {
                        draws += 1;
                        count
                    })
                    .unwrap();
                assert!(player.whistle_requested);
                assert_whistle(&mission, player.actor.id, variant);
                assert_eq!(draws, 1);
            }
            assert_eq!(player.actor.inventory.count(0x2739), 1);
            assert!(mission.score.no_items);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_whistle_master_alert() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::{input::TRIANGLE, items::Rack, mission::GameMode, world::World};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut mission = Mission::new(0, 1);
    mission.mode = GameMode::Direct;
    let mut world = World::load(
        &assets,
        Hero::Rin,
        0,
        mission,
        0,
        &Rack::from_save([-1; 100]),
    )?;
    let mut port = Port::default();
    for _ in 0..8 {
        world.tick(&port, Control::default(), &mut || 0)?;
    }
    world.player.actor.inventory = Default::default();
    assert!(world.player.actor.inventory.add(0x2739, 1));
    world.mission.master.precaution = 12;
    world.mission.master.frames = 120;
    world.mission.master.grace = 0;
    world.mission.random = Default::default();
    port.update(Pad {
        buttons: TRIANGLE,
        ..Default::default()
    });
    world.tick(&port, Control::default(), &mut || 0)?;
    let m = &world.mission;
    // The enemy master reads the latch before the item manager clears it
    // and decrements the just-posted group's timeout on this same tick.
    assert!(world.player.whistle_requested);
    assert_eq!(m.enemy_control & 2, 2);
    assert_eq!((m.master.precaution, m.master.grace), (1, 15));
    assert_eq!((m.items.whistle, m.items.sound_delay[4]), (0, 39));
    Ok(())
}
