use super::audio_tests::actor_sounds;
use super::*;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::kurenai::Start;
use tenchu_kurenai::input::TRIANGLE;

pub(crate) fn grappling_world(
    assets: &Assets<impl ReadAt>,
    ticks: u32,
) -> tenchu_kurenai::world::World {
    use tenchu_kurenai::{items::Rack, world::World};
    let mut w = World::load(
        assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    w.player = Player::new(&w.data, COURTYARD).unwrap();
    w.player.actor.inventory.add(0x2710, 1);
    w.mission = Mission::new(0, 1);
    w.mission.register_player(&mut w.player.actor);
    let mut port = Port::default();
    let mut control = Control::default();
    control.view.yaw = COURTYARD.yaw;
    let pos = w.player.actor.position;
    control.view.target = pos - Vec3::Y * 120.;
    control.view.eye = control.view.target + Vec3::new(-200., 120., 0.);
    for tick in 0..ticks {
        port.update(Pad {
            buttons: if tick < 60 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        w.player
            .tick(&w.data, &w.stage, &port, control, &mut w.mission, &mut || 0)
            .unwrap();
        w.mission
            .tick_items(&w.stage, &w.data, &mut w.player, &mut || 0);
        if (1..79).contains(&tick) {
            let hand = w
                .player
                .model
                .mount_matrix(7)
                .transform_point3(Vec3::Y * 5.);
            let mounted = w.item_models(pos, pos).find(|m| m.mounted).unwrap();
            let error = mounted.matrix.w_axis.truncate().distance(hand);
            assert!(error < 0.001, "tick {tick}, hand offset error {error}");
        }
    }
    w
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_hook_pause() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut w = grappling_world(&assets, 90);
    let pos = w.player.actor.position;
    let hook = &w.mission.items.items[0];
    let rope = hook.rope_points();
    assert_eq!(rope.len(), 11);
    let head = w.item_models(pos, pos).find(|m| m.id == hook.id).unwrap();
    w.mission.game.paused = true;
    assert_eq!(hook.rope_points(), rope);
    assert!(!w.item_models(pos, pos).any(|m| m.id == hook.id));
    w.mission.game.paused = false;
    assert_eq!(
        w.item_models(pos, pos).find(|m| m.id == hook.id),
        Some(head)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_hook_catch_camera() {
    use tenchu_kurenai::camera::Camera;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut w = grappling_world(&assets, 169);
    assert_eq!((w.player.actor.action, w.player.actor.step), (0x1a, 0));
    let player = &mut w.player;
    assert_eq!(player.camera_dummy_height, Some(COURTYARD.position[1]));
    assert!(player.actor.stage_position.y < -1770.);
    let mut sample = |player: &Player| {
        let mut camera = Camera::new(player, &w.data.camera);
        camera
            .tick(
                (player, &w.roster),
                &w.data.camera,
                &w.stage,
                &Port::default(),
                &mut w.mission,
                &mut || 0,
            )
            .unwrap();
        let v = camera.view();
        (v.eye, v.target)
    };
    // At contact the camera follows stage position, even with the launch
    // height still present. Hanging registers its override a tick later.
    let actual = sample(player);
    player.camera_dummy_height = None;
    assert_eq!(actual, sample(player));
}

const COURTYARD: Start = Start {
    position: [3487.5, -1300., -1487.5],
    yaw: -FRAC_PI_2,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_hook_to_roof() {
    fixture(|stage, data, _, mut control| {
        control.view.yaw = COURTYARD.yaw;
        control.view.target = Vec3::from(COURTYARD.position) - Vec3::Y * 120.;
        control.view.eye = control.view.target + Vec3::new(-200., 120., 0.);
        let catch = if data.definition.hero == Hero::Rin {
            168
        } else {
            167
        };
        for jump in [false, true] {
            let mut player = Player::new(data, COURTYARD).unwrap();
            player.actor.inventory.add(0x2710, 1);
            let mut m = Mission::new(0, 1);
            let mut port = Port::default();
            m.register_player(&mut player.actor);
            for tick in 0..=if jump { 143 } else { 261 } {
                port.update(Pad {
                    buttons: if tick < 60 || (jump && tick == 141) {
                        TRIANGLE
                    } else {
                        0
                    },
                    left: [127, if tick > 200 { 0 } else { 127 }],
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                let c = &player.actor;
                match tick {
                    0 => assert_eq!((c.action, c.motion, player.camera_action), (0x61, 129, 36)),
                    28 => assert_eq!(player.reticle, Some(false)),
                    29 => {
                        assert_eq!(player.reticle, Some(true));
                        assert!((player.item.grapple.anchor.point.x - 4216.368).abs() < 0.01);
                    }
                    60 => assert_eq!((c.motion, c.step, player.reticle), (130, 4, None)),
                    79 => {
                        assert!((player.item.grapple.anchor.point.x - 4202.7).abs() < 0.1);
                        assert!(actor_sounds(&m, c.id).contains(&0x54));
                    }
                    89 => {
                        let hook = &m.items.items[0];
                        let points = hook.rope_points();
                        assert_eq!(points.len(), 11);
                        assert_eq!(points.last(), Some(&hook.body.position));
                        assert_eq!(points, hook.rope_points());
                    }
                    116 => assert_ne!(m.items.items[0].body.flags & 0x4000, 0),
                    117 => assert_eq!((c.action, c.step), (0x64, 0)),
                    132 => {
                        assert_eq!((c.motion, c.step), (131, 4));
                        assert_eq!(
                            m.items.items[0].rope_points()[0],
                            player.model.bone_position(9)
                        );
                    }
                    141 if jump => {
                        assert_eq!((c.action, c.motion), (0x17, 74));
                        assert!(actor_sounds(&m, c.id).contains(&0x55));
                    }
                    t if t == catch => {
                        assert_eq!((c.action, c.step), (0x1a, 0));
                        assert_eq!(player.attachment_camera_height(), None);
                    }
                    t if t == catch + 1 => {
                        assert_eq!(c.motion, 99);
                        assert!(player.attachment_camera_height().is_some());
                    }
                    200 => assert_eq!((c.action, c.step, c.position.y), (0x1a, 4, -1907.)),
                    261 => {
                        assert_eq!((c.action, c.position.y), (1, -1907.));
                        assert!(c.position.x > 4230.);
                    }
                    _ => (),
                }
            }
            assert_eq!(player.actor.inventory.count(0x2710), 1);
            assert!(m.score.no_items);
            assert!(m.items.items.is_empty());
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_hook_cancel_and_miss() {
    fixture(|stage, data, _, mut control| {
        for (cancel, water, end) in [(true, false, 37), (false, false, 62), (false, true, 162)] {
            let mut start = COURTYARD;
            if water {
                start.position = [10462.5, -919., -9162.5];
            }
            let mut player = Player::new(data, start).unwrap();
            player.actor.inventory.add(0x2710, 1);
            let mut m = Mission::new(0, 1);
            let mut port = Port::default();
            m.register_player(&mut player.actor);
            control.view.yaw = start.yaw;
            control.view.target = player.actor.position - Vec3::Y * 120.;
            control.view.eye =
                control.view.target + Vec3::new(-200., if water || cancel { 120. } else { 0. }, 0.);
            for tick in 0..=end {
                let buttons = if cancel && tick == 32 {
                    SQUARE | TRIANGLE
                } else if (water && (97..160).contains(&tick))
                    || (!water && tick < if cancel { 32 } else { 60 })
                {
                    TRIANGLE
                } else {
                    0
                };
                port.update(Pad {
                    buttons,
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                if cancel && tick == 32 {
                    assert_eq!((player.actor.step, player.item.held), (6, None));
                }
                if !water && !cancel {
                    assert_eq!(player.reticle, None);
                }
                if water && tick == 125 {
                    assert_eq!((player.actor.motion, player.reticle), (209, Some(false)));
                }
            }
            assert!(m.items.items.is_empty());
            let c = &player.actor;
            if water {
                assert_eq!((c.action, c.motion), (0x5b, 197));
            } else if cancel {
                // The buffered square survives the return to neutral.
                assert_eq!(c.action, 0x33);
            } else {
                assert_eq!(c.action, 1);
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_hook_under_eave() {
    fixture(|stage, data, _, control| {
        let impact = if data.definition.hero == Hero::Rin {
            29
        } else {
            30
        };
        for blocked in [false, true] {
            let start = Start {
                position: [7446., -1300., -6150.],
                yaw: -FRAC_PI_2,
            };
            let mut player = Player::new(data, start).unwrap();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            let port = Port::default();
            for _ in 0..2 {
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
            }

            // Seed the pull under group 132. The head hits the sloped eave
            // before the hand reaches the anchor on the wall behind it.
            player.actor.action_flags |= 0x80;
            player.actor.change_action(0x64);
            player.item.grapple.anchor.point = Vec3::new(7943., -1777., -6150.);
            m.game.flags |= u32::from(blocked);
            for _ in 0..impact {
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
            }
            assert_eq!((player.actor.action, player.actor.step), (0x64, 3));
            player
                .tick(data, stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            let c = &player.actor;
            assert_eq!(c.action_flags2 & 0x10100, 0x10100);
            if blocked {
                assert_eq!((c.action, c.motion), (0x19, 0x45));
                assert_ne!(c.action_flags2 & 0x10, 0);
            } else {
                assert_eq!((c.action, c.motion), (0x1a, 0x83));
                assert_eq!(c.action_flags2 & 0x10, 0);
                assert!((c.ledge.anchor.x - 7828.89).abs() < 0.01);
                assert!((c.ledge.anchor.y + 1764.49).abs() < 0.01);
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_roll_across_roof_gap() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(7).unwrap();
    let data = Resources::load(&assets, Hero::Rin).unwrap();
    // Roll off group 192 towards the sloped lip of group 190. At x=7275
    // the lip only intersects the probe on the field that loses footing.
    for (x, catch) in [(7275., false), (7250., true)] {
        let start = Start {
            position: [x, -1635., -2947.],
            yaw: std::f32::consts::PI,
        };
        let mut p = Player::new(&data, start).unwrap();
        let mut m = Mission::new(7, 1);
        m.register_player(&mut p.actor);
        let port = Port::default();
        let control = Control::default();
        let mut tick = |p: &mut Player| {
            p.tick(&data, &stage, &port, control, &mut m, &mut || 0)
                .unwrap();
        };
        tick(&mut p);
        tick(&mut p);
        p.actor.change_action(0x0f);
        for _ in 0..21 {
            tick(&mut p);
        }
        assert_eq!(p.actor.action_flags & 4, 0);
        let y = p.actor.position.y;
        tick(&mut p);
        assert_eq!((p.actor.action, p.actor.action_flags & 0x44), (0x0f, 4));
        assert_eq!(p.actor.position.y, y);
        tick(&mut p);
        assert_eq!(p.actor.position.y, y + 7.);
        tick(&mut p);
        if catch {
            assert_eq!((p.actor.action, p.actor.step), (0x1a, 0));
            assert!((p.actor.ledge.anchor.z + 2675.).abs() < 0.01);
        } else {
            assert_eq!((p.actor.action, p.actor.step), (0x0f, 1));
        }
    }
}
