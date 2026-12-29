use super::*;
use tenchu_kurenai::mission::HitEvent;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_poison() {
    fixture(|stage, data, _, mut control| {
        let landing = if data.definition.hero == Hero::Ayame {
            32
        } else {
            33
        };
        for (flags, stance, fatal, expected) in [
            (1, 0, false, &[(4, 24), (27, 25), (120, 26), (203, 0)][..]),
            (2, 0, false, &[(4, 32), (43, 0)]),
            (
                2,
                4,
                false,
                &[
                    (4, 43),
                    (landing, 45),
                    (landing + 37, 63),
                    (landing + 97, 64),
                    (landing + 150, 0),
                ],
            ),
            (
                1,
                4,
                false,
                &[
                    (4, 43),
                    (landing, 45),
                    (landing + 37, 63),
                    (landing + 97, 64),
                    (landing + 150, 0),
                ],
            ),
            (
                2,
                0x80000004,
                false,
                &[
                    (4, 223),
                    (landing, 45),
                    (landing + 37, 63),
                    (landing + 97, 64),
                    (landing + 150, 0),
                ],
            ),
            (1, 0, true, &[(4, 24), (27, 25), (120, 27)]),
            (2, 0, true, &[(4, 25), (97, 27)]),
            (2, 0x20000000, true, &[(4, 206), (53, 207), (266, 208)]),
        ] {
            let mut player = Player::new(data, stage.start).unwrap();
            let mut mission = Mission::new(0, 1);
            mission.register_player(&mut player.actor);
            if fatal {
                player.actor.life = 1.0;
            }
            mission.poison(&mut player.actor, &player.model, 20, 0, flags, Some(500));
            assert_eq!(player.actor.poison_owner, None);
            assert_eq!(mission.player_life.status, 0x20);
            let mut trace = Vec::new();
            for tick in 0..=expected.last().unwrap().0 {
                control.stage_load_paused = tick == 0;
                control.stage_read_status = if tick == 1 { 4 } else { 0 };
                mission.in_cutscene = tick == 2;
                control.game_flags = u32::from(tick == 3);
                if tick == 4 {
                    player.actor.action_flags = stance;
                }
                player
                    .tick(
                        data,
                        stage,
                        &Port::default(),
                        control,
                        &mut mission,
                        &mut || 0,
                    )
                    .unwrap();
                let c = &player.actor;
                if tick < 4 {
                    assert_eq!(c.action, 1);
                    continue;
                }
                if tick == 4 {
                    assert_eq!(c.action, if flags == 1 { 0x2b } else { 0x26 });
                    assert_eq!(
                        c.life,
                        if fatal {
                            0.0
                        } else if flags == 1 {
                            96.5
                        } else {
                            97.9
                        }
                    );
                }
                if stance == 0 {
                    assert_eq!(c.poison_interval, if flags == 1 { 90 } else { 180 });
                }
                if trace.last().is_none_or(|&(_, motion)| motion != c.motion) {
                    trace.push((tick, c.motion));
                }
            }
            assert_eq!(trace, expected);
            if !fatal {
                assert_eq!(player.actor.action, 1);
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_disguise_timeout() {
    fixture(|stage, data, mut player, control| {
        let mut m = Mission::new(0, 1);
        player.actor.status = 0x20;
        player.actor.disguise_time = 1;
        for frame in 0..3 {
            player
                .tick(data, stage, &Port::default(), control, &mut m, &mut || 0)
                .unwrap();
            assert_eq!(player.actor.status & 0x20 != 0, frame <= 1);
            assert_eq!(player.model.render_flags & 0x1000 != 0, frame == 1);
            assert_eq!(
                player
                    .effects
                    .iter()
                    .any(|e| matches!(e, Effect::Hit { id: 0x6e, .. })),
                frame == 1
            );
        }
        assert!(
            m.hit_events
                .contains(&HitEvent::Skin(player.actor.id, data.definition.model))
        );
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_ailments() {
    use tenchu_kurenai::combat::{Opponent, Strike};
    fixture(|stage, data, _, control| {
        for (flags, button, release, expected_draws, expected) in [
            (0x401, false, 90, 3, &[(0, 1, 28), (159, 0, 0)][..]),
            (
                0x441,
                false,
                90,
                4,
                &[(0, 1, 22), (19, 2, 23), (162, 3, 23), (305, 0, 0)],
            ),
            (
                0x201,
                false,
                90,
                5,
                &[(0, 1, 225), (180, 2, 226), (209, 0, 0)],
            ),
            (0x201, true, 90, 3, &[(0, 1, 225), (60, 2, 226), (89, 0, 0)]),
            (0x141, false, 90, 3, &[(0, 1, 22), (19, 2, 23), (162, 0, 0)]),
            (
                0x141,
                false,
                150,
                4,
                &[(0, 1, 22), (19, 2, 23), (305, 0, 0)],
            ),
            (
                0x541,
                false,
                90,
                3,
                &[(0, 1, 22), (19, 2, 23), (90, 3, 23), (91, 0, 0)],
            ),
        ] {
            let mut start = stage.start;
            start.yaw = 0.0;
            let mut player = Player::new(data, start).unwrap();
            let mut m = Mission::new(0, 1);
            let c = &mut player.actor;
            c.last_hit = Some(1);
            c.hit_confirmed = 1;
            m.combat.targets.push(Opponent {
                id: 1,
                category: 1000,
                position: c.position - Vec3::Z * 80.0,
                strike: Strike {
                    id: 1,
                    damage: 10.0,
                    flags,
                    ..Default::default()
                },
                ..Default::default()
            });
            let mut trace = Vec::new();
            let mut port = Port::default();
            let mut draws = 0;
            for tick in 0..=expected.last().unwrap().0 {
                if tick == release {
                    player.actor.hit_confirmed = 0;
                }
                port.update(Pad {
                    buttons: if button && tick % 2 == 1 { CIRCLE } else { 0 },
                    ..Pad::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || {
                        draws += 1;
                        0
                    })
                    .unwrap();
                let c = &player.actor;
                if trace
                    .last()
                    .is_none_or(|&(_, a, b)| a != c.step || b != c.motion)
                {
                    trace.push((tick, c.step, c.motion));
                }
                if c.action == 1 {
                    break;
                }
            }
            assert_eq!(trace, expected);
            assert_eq!(draws, expected_draws);
        }
    });
}
