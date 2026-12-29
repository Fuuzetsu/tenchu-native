use super::*;
use glam::Vec3;
use tenchu_assets::kurenai::sequence::Event;
use tenchu_kurenai::{
    input::{CIRCLE, Pad, Port, R2},
    player::{Control, Player, Resources, Target, View},
};

fn fixture(mut test: impl FnMut(&tenchu_kurenai::Stage, &Resources, Player, Control)) {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    for hero in [Hero::Ayame, Hero::Rin] {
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
            player.tick(data, stage, &port, control).unwrap();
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
                Hero::Rin => 8,
                Hero::Ayame => 14,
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
        for _ in 0..8 {
            port.update(Pad {
                buttons: CIRCLE,
                ..Pad::default()
            });
            player.tick(data, stage, &port, control).unwrap();
        }
        assert_eq!((player.actor.action, player.actor.motion), (0, 0x12));
        assert!(player.model.held());
        assert_ne!(player.actor.action_flags2 & 8, 0);
        for tick in 0..7 {
            port.update(Pad::default());
            player.tick(data, stage, &port, control).unwrap();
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
fn kurenai_disc_lock_turn() {
    fixture(|stage, data, mut player, mut control| {
        let mut port = Port::default();
        let origin = player.actor.position;
        control.lock_target = Some(Target {
            id: 1,
            position: origin - Vec3::Z * 100.0,
        });
        for tick in 0..6 {
            port.update(Pad {
                buttons: R2,
                left: [127, 254],
                ..Pad::default()
            });
            player.tick(data, stage, &port, control).unwrap();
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
