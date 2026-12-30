use super::*;
use tenchu_kurenai::combat::Opponent;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_pitched_camera_combo() {
    fixture(|stage, data, _, mut control| {
        let mut start = stage.start;
        start.yaw = 1.65;
        let reverse = if data.definition.hero == Hero::Rin {
            89
        } else {
            91
        };
        for (stick, motion) in [([224, 208], reverse), ([54, 231], 84)] {
            let mut player = Player::new(data, start).unwrap();
            let camera = tenchu_kurenai::camera::Camera::new(&player, &data.camera);
            control.view = camera.view();
            let mut mission = Mission::new(0, 1);
            mission.register_player(&mut player.actor);
            let mut port = Port::default();
            for left in [[127, 127], stick] {
                port.update(Pad {
                    buttons: SQUARE,
                    left,
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
            }
            assert_eq!(player.actor.motion, motion);
            let sight = control.view.target - control.view.eye;
            let direction = sight.x.atan2(sight.z) - port.angle;
            assert!((player.move_direction - direction).abs() < 1e-6);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_combos() {
    fixture(|stage, data, _, control| {
        let ayame = data.definition.hero == Hero::Ayame;
        for (back_after, expected) in if ayame {
            [
                (None, &[(1, 84), (19, 85), (34, 86), (54, 87), (143, 0)][..]),
                (
                    Some(20),
                    &[(1, 84), (19, 85), (34, 89), (93, 94), (162, 0)][..],
                ),
                (
                    Some(46),
                    &[(1, 84), (19, 85), (34, 86), (54, 90), (157, 0)][..],
                ),
                (
                    Some(65),
                    &[(1, 84), (19, 85), (34, 86), (54, 87), (90, 88), (177, 0)][..],
                ),
            ]
        } else {
            [
                (None, &[(1, 84), (16, 85), (40, 86), (105, 0)][..]),
                (
                    Some(20),
                    &[
                        (1, 84),
                        (16, 85),
                        (40, 88),
                        (68, 90),
                        (77, 91),
                        (115, 145),
                        (176, 0),
                    ][..],
                ),
                (
                    Some(46),
                    &[(1, 84), (16, 85), (40, 86), (63, 87), (144, 0)][..],
                ),
                (
                    Some(65),
                    &[(1, 84), (16, 85), (40, 86), (66, 87), (147, 0)][..],
                ),
            ]
        } {
            let mut player = Player::new(data, stage.start).unwrap();
            player.actor.abilities = unlocked_abilities(data.definition.hero, 1 << 8);
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            let mut transitions = Vec::new();
            for tick in 0..=180 {
                let old = player.actor.motion;
                let back = back_after.is_some_and(|start| tick > start);
                port.update(Pad {
                    buttons: if tick % 8 == 0 && tick < 124 {
                        SQUARE
                    } else {
                        0
                    },
                    left: [127, if back { 0 } else { 127 }],
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                if player.actor.motion != old {
                    transitions.push((tick, player.actor.motion));
                }
                if player.actor.action == 1 {
                    break;
                }
            }
            assert_eq!(transitions, expected);
            assert!(!player.actor.strike.active());
            if back_after.is_none() {
                assert_eq!(mission.combat.attack_id, if ayame { 4 } else { 3 });
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_step_cancel_and_spear_window() {
    fixture(|stage, data, _, control| {
        for spear in [false, true] {
            let mut player = Player::new(data, stage.start).unwrap();
            if spear {
                player.weapons.equip(19).unwrap();
            }
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            let cancel = if data.definition.hero == Hero::Ayame {
                19
            } else {
                16
            };
            for tick in 0..=35 {
                let buttons = match tick {
                    0 | 8 => SQUARE,
                    10..=24 => CROSS,
                    _ => 0,
                };
                let left = if tick >= 10 { [254, 127] } else { [127, 127] };
                port.update(Pad {
                    buttons,
                    left,
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                if spear {
                    if tick >= 1 {
                        assert_eq!(player.actor.motion, if tick < 35 { 84 } else { 85 });
                    }
                } else if tick == cancel {
                    assert_eq!(player.actor.action, 0xb);
                    assert_eq!(player.actor.action_flags2 & 0x20, 0);
                } else if tick == cancel + 1 {
                    assert_eq!(player.actor.motion, 103);
                }
            }
        }
    });
}

fn opponent(id: usize, position: Vec3, action_flags: u64) -> Opponent {
    Opponent {
        id,
        position,
        stage_position: position,
        action_flags,
        category: 1000,
        radius: 30.0,
        life: 100.0,
        ..Default::default()
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_combo_assist() {
    use tenchu_kurenai::combat::Hit;
    fixture(|stage, data, _, control| {
        let mut start = stage.start;
        start.yaw = 0.;
        let origin = Vec3::from(start.position);
        let target = |id, delta| {
            let center = origin + delta;
            Opponent {
                body: Hit::Cylinder {
                    center,
                    offset: Vec3::ZERO,
                    radius: 30.,
                    height: -150.,
                },
                ..opponent(id, center, 0)
            }
        };
        for (enabled, cover) in [(false, false), (true, false), (true, true)] {
            let mut p = Player::new(data, start).unwrap();
            let mut m = Mission::new(0, 1);
            m.practice.attack_assist = enabled;
            m.combat.targets = vec![
                target(8, Vec3::new(-70., 0., -78.)),
                target(9, Vec3::new(0., 0., -120.)),
            ];
            let mut port = Port::default();
            // Let the character establish the normal standing cylinder.
            for _ in 0..2 {
                p.tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
            }
            let mut heading = 0.;
            for tick in 0..=6 {
                if tick == 3 {
                    m.combat.targets[0] = target(8, Vec3::new(0., 0., -125.));
                    m.combat.targets[1] = target(9, Vec3::new(20., 0., -120.));
                }
                if tick == 4 {
                    if cover {
                        // The wall behind the start position crosses this ray.
                        m.combat.targets[1] = target(9, Vec3::new(0., 0., -215.));
                    } else {
                        m.combat.targets[1].life = 0.;
                    }
                }
                if tick == 5 {
                    m.combat.targets[1] = target(9, Vec3::new(-60., 0., -120.));
                }
                port.update(Pad {
                    buttons: if tick == 0 { SQUARE } else { 0 },
                    ..Pad::default()
                });
                p.tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                if tick > 0 {
                    assert_eq!(p.actor.motion, 84);
                    assert_eq!(
                        p.attack.target,
                        if enabled {
                            (tick < 4).then_some(9)
                        } else {
                            Some(8)
                        }
                    );
                    if enabled && tick == 3 {
                        heading = p.actor.rotation.y;
                        assert!((-0.21..0.).contains(&heading));
                    }
                    if enabled && tick > 3 {
                        assert_eq!(p.actor.rotation.y, heading);
                    }
                }
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_target_order() {
    fixture(|stage, data, _, control| {
        let mut start = stage.start;
        start.yaw = 0.0;
        let origin = Vec3::from(start.position);
        let mut mission = Mission::new(0, 1);
        let mut port = Port::default();
        port.update(Pad {
            buttons: SQUARE,
            ..Pad::default()
        });
        for reverse in [false, true] {
            let mut player = Player::new(data, start).unwrap();
            mission.combat.targets = vec![
                opponent(8, origin + Vec3::Z * 40.0, 0x10000),
                opponent(9, origin - Vec3::Z * 40.0, 0x10000),
            ];
            if reverse {
                mission.combat.targets.reverse();
            }
            player
                .tick(data, stage, &port, control, &mut mission, &mut || 0)
                .unwrap();
            assert_eq!(player.actor.action, if reverse { 0x37 } else { 0x33 });
        }
        let mut player = Player::new(data, start).unwrap();
        mission.combat.targets = vec![
            opponent(8, origin + Vec3::new(-100.0, 0.0, -100.0), 0),
            opponent(9, origin + Vec3::new(100.0, 0.0, -100.0), 0),
            opponent(10, origin + Vec3::new(0.0, 300.0, -10.0), 0),
        ];
        player
            .tick(data, stage, &port, control, &mut mission, &mut || 0)
            .unwrap();
        mission.combat.targets[2].stage_position.y = player.actor.position.y + 300.0;
        for _ in 0..4 {
            port.update(Pad::default());
            player
                .tick(data, stage, &port, control, &mut mission, &mut || 0)
                .unwrap();
        }
        assert_eq!(player.attack.target, Some(8));
        assert!((player.actor.rotation.y - 0.62831855).abs() < 1e-6);
        player.actor.strike.hit_object = Some(9);
        mission.combat.targets[0].life = 0.0;
        player
            .tick(data, stage, &port, control, &mut mission, &mut || 0)
            .unwrap();
        assert_eq!(player.attack.target, Some(9));
        assert!((player.actor.rotation.y - 0.41887903).abs() < 1e-6);
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_arcana() {
    fixture(|stage, data, _, control| {
        if data.definition.hero != Hero::Ayame {
            return;
        }
        for press in [None, Some(14), Some(15), Some(25), Some(26)] {
            let mut player = Player::new(data, stage.start).unwrap();
            let mut mission = Mission::new(0, 1);
            let mut port = Port::default();
            player.actor.change_action(0x3d);
            for tick in 0..=59 {
                port.update(Pad {
                    buttons: if press == Some(tick - 31) { SQUARE } else { 0 },
                    ..Default::default()
                });
                if tick == 57 && press.is_some() {
                    let p = player.actor.stage_position;
                    mission.combat.targets = vec![
                        opponent(1, p + Vec3::Z * 100.0, 0x400),
                        opponent(2, p - Vec3::X * 100.0, 0),
                    ];
                    player.actor.action_flags2 |= 0x200000000;
                    player.actor.damage.target = Some(1);
                }
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                if tick == 31 {
                    assert_eq!(player.actor.strike.flags, 0x281);
                    assert!(matches!(player.actor.strike.hits[0], Hit::Box { .. }));
                }
            }
            let c = &player.actor;
            if matches!(press, Some(15 | 25)) {
                assert_eq!(
                    (c.step, c.motion, c.strike.id, c.strike.flags),
                    (3, 142, 2, 0x20281)
                );
                assert!((c.rotation.y - std::f32::consts::FRAC_PI_2).abs() < 0.001);
            } else if press.is_none() {
                assert_eq!((c.step, c.motion), (7, 143));
            } else {
                assert_eq!(c.step, 6);
                for _ in 0..61 {
                    player
                        .tick(data, stage, &port, control, &mut mission, &mut || 0)
                        .unwrap();
                }
                assert_eq!((player.actor.step, player.actor.motion), (7, 143));
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_squat_and_turn_strikes() {
    fixture(|stage, data, _, control| {
        for crouched in [true, false] {
            let mut player = Player::new(data, stage.start).unwrap();
            if !crouched {
                player.actor.change_action(0x35);
            }
            player.actor.abilities = unlocked_abilities(data.definition.hero, 2);
            let mut port = Port::default();
            let mut mission = Mission::new(0, 1);
            for tick in 0..=96 {
                port.update(Pad {
                    buttons: if crouched {
                        R1 | if tick == 10 { SQUARE } else { 0 }
                    } else {
                        0
                    },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                if tick == 11 {
                    assert_eq!(player.actor.motion, if crouched { 105 } else { 93 });
                }
                if !crouched && player.actor.strike.active() {
                    assert_eq!(player.actor.strike.flags & 0x3c0, 0x380);
                }
            }
            assert!(mission.combat.attack_id > 0);
            assert_eq!(player.actor.action, if crouched { 8 } else { 1 });
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_first_contact() {
    for enabled in [false, true] {
        fixture(|stage, data, mut player, control| {
            let mut mission = Mission::new(0, 1);
            mission.practice.multi_target = enabled;
            let mut draws = 0;
            let mut port = Port::default();
            let target = |id| tenchu_kurenai::character::Character {
                id,
                control_type: 2,
                category: 1000,
                radius: 30.0,
                height: -150.0,
                life: 100.0,
                action_flags2: 0x1000,
                position: Vec3::new(2620.0, -1508.0, -7773.0),
                ..Default::default()
            };
            let mut enemy = target(10);
            let mut second = target(11);
            second.stage_position = second.position;
            enemy.stage_position = enemy.position;
            let mut start = stage.start;
            start.position = enemy.position.to_array();
            let mut model = Player::new(data, start).unwrap().model;
            enemy.enter_hit_list(&mut mission.combat, false);
            second.enter_hit_list(&mut mission.combat, false);
            player.actor.enter_hit_list(&mut mission.combat, true);
            let mut hit_ticks = Vec::new();
            for tick in 0..25 {
                mission.check_contacts();
                port.update(Pad {
                    buttons: if tick == 0 { SQUARE } else { 0 },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                enemy.read_contact(&mut mission.combat, false);
                second.read_contact(&mut mission.combat, false);
                if let Some(id) = player.actor.strike.hit_object {
                    assert_eq!(id, 10);
                    assert_eq!(
                        (enemy.last_hit, enemy.hit_confirmed),
                        (Some(player.actor.id), 1)
                    );
                    hit_ticks.push(tick);
                    assert_eq!(second.hit_confirmed == 1, enabled);
                    for enemy in [&mut enemy, &mut second]
                        .into_iter()
                        .take(1 + usize::from(enabled))
                    {
                        assert_eq!(enemy.last_hit, Some(player.actor.id));
                        let applied = mission.damage_hit(
                            enemy,
                            &mut model,
                            stage,
                            0,
                            &data.rates,
                            &mut || {
                                draws += 1;
                                0
                            },
                        );
                        assert_eq!(applied, hit_ticks.len() == 1);
                        assert_eq!((enemy.life, enemy.action), (96.5, 0x24));
                        enemy.update_contact(&mut mission.combat, false);
                    }
                }
            }
            assert_eq!(
                (draws, mission.score.enemy_hits),
                if enabled { (2, 2) } else { (1, 1) }
            );
            assert_eq!(second.life, if enabled { 96.5 } else { 100. });
            assert_eq!(enemy.damage.owner, Some(player.actor.id));
            match data.definition.hero {
                Hero::Rin => assert_eq!(hit_ticks, [16, 17, 18, 19]),
                Hero::Ayame => assert_eq!(hit_ticks, [15]),
            }
            enemy.leave_hit_list(&mut mission.combat, false);
            second.leave_hit_list(&mut mission.combat, false);
            player.actor.leave_hit_list(&mut mission.combat, true);
            assert!(mission.combat.players[0].is_none() && mission.combat.targets.is_empty());
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_window() {
    fixture(|stage, data, mut player, control| {
        let mut mission = Mission::new(0, 1);
        let mut port = Port::default();
        for tick in 0..405 {
            port.update(Pad {
                buttons: if matches!(tick, 400 | 402) { CIRCLE } else { 0 },
                ..Pad::default()
            });
            player
                .tick(data, stage, &port, control, &mut mission, &mut || 0)
                .unwrap();
        }
        let c = &mut player.actor;
        assert_eq!((c.guard.remaining, c.guard.cling), (405, 400));
        assert_eq!((c.guard.window, c.guard.cooldown), (2, 24));
        let mut attack = Opponent {
            position: c.stage_position - Vec3::Z * 20.0,
            category: 1000,
            ..Default::default()
        };
        attack.strike.impact_time = 200;
        c.rotation.y = 0.0;
        c.abilities = 0x2800;
        let mut m = Mission::new(0, 1);
        let mut block = |attacker: &Opponent| {
            c.guard_response(attacker, CIRCLE, &mut m, &data.rates, &mut || panic!())
        };
        assert_eq!(block(&attack), 3);
        attack.position.z += 40.0;
        assert_eq!(block(&attack), 0);
        attack.position.z -= 40.0;
        attack.category = 0x2713;
        attack.strike.flags = 0x4020000;
        assert_eq!(block(&attack), 8);
        attack.strike.flags = 0;
        assert_eq!(block(&attack), 1);
        assert_eq!(block(&attack), 2);
        assert_eq!(c.guard.remaining, 800);
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_chance() {
    fixture(|_, data, mut player, _| {
        let c = &mut player.actor;
        c.control_type = 2;
        c.category = 1000;
        c.guard.rate = 20.0;
        c.guard.remaining = 100;
        c.rotation.y = 0.0;
        let attack = Opponent {
            position: c.stage_position - Vec3::Z * 50.0,
            category: 2,
            ..Default::default()
        };
        let mut m = Mission::new(15, 2);
        c.action = 0x1d;
        c.motion = 0x75;
        assert_eq!(
            c.guard_response(&attack, 0, &mut m, &data.rates, &mut || panic!()),
            0
        );
        c.motion = 0x49;
        for (episode, level, expected) in [(15, 2, 1), (15, 1, 0), (20, 2, 0), (99, 2, 0)] {
            m = Mission::new(episode, level);
            assert_eq!(
                c.guard_response(&attack, 0, &mut m, &data.rates, &mut || 32768),
                expected
            );
        }
        c.guard.boost = 29;
        m.difficulty = 0;
        assert_eq!(
            c.guard_response(&attack, 0, &mut m, &data.rates, &mut || panic!()),
            1
        );
        assert_eq!(c.guard.boost, 60);
        c.flags |= 0x20;
        m.mode = tenchu_kurenai::mission::GameMode::Survival;
        assert_eq!(
            c.guard_response(&attack, 0, &mut m, &data.rates, &mut || panic!()),
            0
        );
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_counter_and_deflection() {
    use tenchu_kurenai::mission::{ActorResponse, HitEvent, ItemResponse};
    fixture(|stage, data, mut player, _| {
        let mut m = Mission::new(0, 1);
        let mut other = Player::new(data, stage.start).unwrap();
        let a = &mut other.actor;
        a.id = 11;
        a.position.z -= 20.0;
        a.stage_position = a.position;
        a.control_type = 2;
        a.strike.id = 1;
        a.strike.damage = 20.0;
        a.enter_hit_list(&mut m.combat, false);
        let c = &mut player.actor;
        c.enter_hit_list(&mut m.combat, true);
        c.last_hit = Some(a.id);
        c.rotation.y = 0.0;
        c.hit_confirmed = 1;
        c.abilities = 0x2800;
        c.guard.window = 1;
        c.guard.remaining = 400;
        let life = c.life;
        assert!(m.damage_hit(
            c,
            &mut player.model,
            stage,
            CIRCLE,
            &data.rates,
            &mut || panic!()
        ));
        assert_eq!(
            (c.action, c.life, c.damage.target, c.damage.owner),
            (0x1e, life, Some(11), Some(c.id))
        );
        let HitEvent::Actor(11, response @ ActorResponse::Counter { .. }) = m.hit_events[0] else {
            panic!()
        };
        m.apply_response(a, &mut other.model, response);
        assert_eq!(
            (a.action, a.damage.target, a.damage.owner),
            (0x1f, Some(a.id), Some(c.id))
        );
        c.change_action(1);
        m.hit_events.clear();
        let item = &mut m.combat.targets[0];
        item.category = 0x2713;
        item.strike.id = 2;
        item.strike.flags = 0x4020000;
        assert!(m.damage_hit(
            c,
            &mut player.model,
            stage,
            CIRCLE,
            &data.rates,
            &mut || panic!()
        ));
        assert_eq!(c.action, 0x3c);
        assert!(
            m.hit_events
                .contains(&HitEvent::Item(11, ItemResponse::Reflect(c.id)))
        );
        assert!(
            !m.hit_events
                .contains(&HitEvent::Item(11, ItemResponse::Destroy))
        );
        // Both boss deflections transfer ownership without a normal damage response.
        for (strike, extra) in [(3, 0), (4, 0x4000000000000)] {
            c.action_flags = 0x400000000000 | extra;
            m.hit_events.clear();
            m.combat.targets[0].strike.id = strike;
            m.combat.targets[0].owner = Some(0x101);
            assert!(!m.damage_hit(
                c,
                &mut player.model,
                stage,
                0,
                &data.rates,
                &mut || panic!()
            ));
            assert_eq!(m.combat.targets[0].owner, Some(c.id));
            assert!(
                m.hit_events
                    .contains(&HitEvent::Item(11, ItemResponse::Deflect(c.id)))
            );
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_clinging_hits() {
    fixture(|stage, data, mut player, _| {
        let c = &mut player.actor;
        c.status = 1;
        c.action = 0x1a;
        c.action_flags = 0x44;
        c.action_flags2 |= 0x8000000;
        c.guard.cling = 100;
        c.last_hit = Some(1);
        c.hit_confirmed = 1;
        let life = c.life;
        let mut m = Mission::new(0, 1);
        let mut item = Opponent {
            id: 1,
            category: 0x2713,
            ..Default::default()
        };
        item.strike.id = 1;
        item.strike.damage = 20.0;
        item.strike.impact_time = 50;
        item.strike.flags = 0x40000;
        m.combat.targets.push(item);
        player.model.shapes[2].set(3, 0.);
        player.model.shapes[3].set(1, 0.);
        assert!(!m.damage_hit(c, &mut player.model, stage, 0, &data.rates, &mut || 0));
        assert_eq!((c.action, c.life, c.guard.cling), (0x1a, life - 14.0, 50));
        assert_eq!(
            (c.poison_flags, c.poison_owner, m.player_life.status),
            (2, None, 0x20)
        );
        m.combat.targets[0].strike.id = 2;
        m.random = Default::default();
        assert!(m.damage_hit(c, &mut player.model, stage, 0, &data.rates, &mut || 0));
        assert_eq!(
            (c.action, c.life, c.guard.cling),
            (0x2c, life - 14.0 - 4.2, 0)
        );
        let [eyes, mouth, left, right] = player.model.shapes;
        assert_eq!((eyes.animation, mouth.animation), (3, 5));
        assert_eq!(
            (left.target, right.target, left.step, right.step),
            (0, 0, 1., 1.)
        );
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_reaction_ticks() {
    use tenchu_kurenai::combat::Strike;
    fixture(|stage, data, _, control| {
        for (buttons, abilities, flags, action, motion, returned) in [
            (0, 0, 1, 0x24, 31, 42),
            (0, 0, 0x1001, 0x24, 34, 52),
            (0, 0, 0x181, 0x28, 29, 122),
            (CIRCLE, 0, 1, 0x1d, 16, 20),
            (CIRCLE, 0x800, 1, 0x1e, 15, 34),
            (CIRCLE, 0, 0x10001, 0x1f, 17, 81),
            (CIRCLE, 0x2000, 0x4020000, 0x3c, 0x97, 20),
        ] {
            let mut start = stage.start;
            start.yaw = 0.0;
            let mut player = Player::new(data, start).unwrap();
            let mut mission = Mission::new(0, 1);
            player.actor.guard.remaining = 100;
            player.actor.abilities = abilities;
            player.actor.last_hit = Some(1);
            player.actor.hit_confirmed = 1;
            let initial = player.actor.position;
            let life = player.actor.life;
            mission.combat.targets.push(Opponent {
                id: 1,
                category: if action == 0x3c { 0x2713 } else { 1000 },
                position: initial - Vec3::Z * 80.0,
                strike: Strike {
                    id: 1,
                    damage: 10.0,
                    impact_time: 20,
                    flags,
                    ..Default::default()
                },
                ..Default::default()
            });
            let mut port = Port::default();
            let mut draws = 0;
            for tick in 0..=returned {
                port.update(Pad {
                    buttons: if tick == 0 { buttons } else { 0 },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || {
                        draws += 1;
                        0
                    })
                    .unwrap();
                if tick == 0 {
                    if action == 0x24 {
                        assert_eq!(player.actor.position.z - initial.z, 9.0);
                        assert_eq!(
                            super::audio_tests::actor_sounds(&mission, player.actor.id),
                            [if motion == 31 { 1002 } else { 1004 }, 46, 30]
                        );
                        assert_eq!(player.actor.damage.invulnerable, 4);
                    }
                    if action == 0x1d {
                        assert_eq!(player.actor.position.z - initial.z, 7.0);
                        assert_eq!(
                            super::audio_tests::actor_sounds(&mission, player.actor.id),
                            [38]
                        );
                    }
                    assert_eq!((player.actor.action, player.actor.motion), (action, motion));
                }
                assert_eq!(
                    player.actor.action,
                    if tick == returned { 1 } else { action }
                );
            }
            assert_eq!(draws, if buttons == 0 { 3 } else { 0 });
            assert_eq!(
                player.actor.life,
                if buttons == 0 { life - 7.0 } else { life }
            );
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_knockback() {
    use tenchu_kurenai::combat::Strike;
    fixture(|stage, data, _, control| {
        let spin_landing = if data.definition.hero == Hero::Ayame {
            40
        } else {
            41
        };
        for (side, flags, roll, action, expected) in [
            (
                1.0,
                0x41,
                false,
                0x2c,
                &[(0, 44), (32, 45), (69, 63), (129, 64), (182, 0)][..],
            ),
            (
                -1.0,
                0x1041,
                false,
                0x2c,
                &[(0, 41), (30, 42), (67, 61), (127, 62), (180, 0)],
            ),
            (
                -1.0,
                0x81,
                false,
                0x2d,
                &[
                    (0, 46),
                    (6, 47),
                    (spin_landing, 48),
                    (spin_landing + 49, 63),
                    (spin_landing + 109, 64),
                    (spin_landing + 162, 0),
                ],
            ),
            (
                -1.0,
                0x41,
                true,
                0x2c,
                &[(0, 41), (31, 42), (68, 61), (128, 260), (170, 0)],
            ),
            (
                1.0,
                0x1041,
                true,
                0x2c,
                &[(0, 44), (33, 45), (70, 63), (130, 260), (172, 0)],
            ),
            (
                -1.0,
                1,
                false,
                0x67,
                &[(0, 223), (29, 45), (69, 63), (129, 64), (182, 0)],
            ),
        ] {
            let mut start = stage.start;
            start.yaw = 0.0;
            let mut player = Player::new(data, start).unwrap();
            let mut mission = Mission::new(0, 1);
            let initial = player.actor.position;
            let mut port = Port::default();
            let c = &mut player.actor;
            c.last_hit = Some(1);
            c.hit_confirmed = 1;
            if flags == 1 {
                c.action_flags = 0x80000004;
            }
            mission.combat.targets.push(Opponent {
                id: 1,
                category: 1000,
                position: initial + Vec3::Z * side * 80.0,
                strike: Strike {
                    id: 1,
                    damage: 10.0,
                    flags,
                    ..Default::default()
                },
                ..Default::default()
            });
            let mut track = Vec::new();
            let mut peak = 0_f32;
            let end = expected.last().unwrap().0;
            for tick in 0..=end {
                port.update(Pad {
                    left: if roll { [127, 254] } else { [127, 127] },
                    ..Pad::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                if track.last().is_none_or(|&(_, a)| a != c.motion) {
                    track.push((tick, c.motion));
                }
                assert_eq!(c.action, if tick == end { 1 } else { action });
                peak = peak.min(c.position.y - initial.y);
            }
            if flags == 0x41 && !roll {
                assert_eq!(
                    peak,
                    if data.definition.hero == Hero::Ayame {
                        -106.0
                    } else {
                        -118.53125
                    }
                );
            }
            assert_eq!(track, expected);
            assert_eq!(player.offset_prohibition, 60);
            assert_eq!(player.actor.life, 93.0);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_followup_hit() {
    use tenchu_kurenai::combat::Strike;
    fixture(|stage, data, mut player, control| {
        let mut mission = Mission::new(0, 1);
        mission.combat.targets.push(Opponent {
            id: 1,
            category: 1000,
            position: player.actor.position + Vec3::Z * 80.0,
            strike: Strike {
                id: 1,
                damage: 10.0,
                flags: 0x41,
                ..Default::default()
            },
            ..Default::default()
        });
        for tick in 0..230 {
            if tick == 0
                || (player.actor.action_flags & 0x10000 != 0
                    && mission.combat.targets[0].strike.id == 1)
            {
                if tick > 0 {
                    mission.combat.targets[0].strike = Strike {
                        id: 2,
                        damage: 200.0,
                        flags: 0x8001,
                        ..Default::default()
                    };
                }
                player.actor.last_hit = Some(1);
                player.actor.hit_confirmed = 1;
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
            if player.actor.action == 0x29 {
                assert_eq!(player.actor.life, 0.0);
                assert!(matches!(player.actor.motion, 65 | 66));
                continue;
            }
            if player.actor.action == 0x21 {
                assert!(matches!(player.actor.motion, 67 | 68));
                return;
            }
        }
        panic!("Missed downed strike");
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_heavy_hits() {
    use tenchu_kurenai::combat::Strike;
    fixture(|stage, data, _, control| {
        let ayame = i32::from(data.definition.hero == Hero::Ayame);
        for (flags, front, end, motions) in [
            (0xc1, false, 187 - ayame, &[53, 49, 50, 42, 61, 62, 0][..]),
            (0xc1, true, 171 - ayame, &[52, 49, 50, 51, 42, 61, 62, 0]),
            (0x341, false, 155 - ayame, &[40, 41, 42, 61, 62, 0]),
            (0x341, true, 160 - ayame, &[43, 44, 45, 63, 64, 0]),
            (0x381, false, 179 - ayame, &[43, 44, 45, 63, 64, 0]),
            (0x381, true, 174 - ayame, &[40, 41, 42, 61, 62, 0]),
            (0x101, false, 204 - ayame, &[57, 58, 59, 61, 62, 0]),
            (0x101, true, 183, &[54, 55, 56, 63, 64, 0]),
            (0, false, 158 - 2 * ayame, &[49, 50, 42, 61, 62, 0]),
        ] {
            let mut start = stage.start;
            start.yaw = 0.0;
            let mut player = Player::new(data, start).unwrap();
            let mut m = Mission::new(0, 1);
            let c = &mut player.actor;
            let position =
                c.stage_position + Vec3::new(-40.0, 0.0, if front { -95.0 } else { 95.0 });
            if flags != 0 {
                c.last_hit = Some(1);
                c.hit_confirmed = 1;
            } else {
                c.change_action(0x2f);
                c.damage.owner = Some(1);
                c.damage.successive = 1;
                if front {
                    c.flags |= 0x40000000;
                }
            }
            m.combat.targets.push(Opponent {
                id: 1,
                category: 1000,
                position,
                stage_position: position,
                radius: 35.0,
                strike: Strike {
                    id: 1,
                    damage: 10.0,
                    flags,
                    ..Default::default()
                },
                ..Default::default()
            });
            let mut trace = Vec::new();
            for tick in 0..=end {
                player
                    .tick(data, stage, &Port::default(), control, &mut m, &mut || 0)
                    .unwrap();
                let c = &player.actor;
                if trace.last() != Some(&c.motion) {
                    trace.push(c.motion);
                }
                if tick == 1 && matches!(flags, 0xc1 | 0) {
                    assert_eq!(c.rotation.y, if front { 0.0 } else { -1.1415925 });
                    if flags == 0 {
                        assert_eq!((c.status_delay, c.movement.y), (2, -3.988));
                    }
                }
                if flags == 0x101 && tick == if front { 7 } else { 13 } {
                    assert_eq!(c.step, 11);
                }
                assert_eq!(c.action == 1, tick == end);
            }
            assert_eq!(trace, motions);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stowed_unarmed_attacks() {
    use tenchu_kurenai::input::R3;
    fixture(|stage, data, _, control| {
        for disable in [false, true] {
            let mut player = Player::new(data, stage.start).unwrap();
            let weapon = player.weapons.primary.kind;
            let mut port = Port::default();
            let mut m = Mission::new(0, 1);
            m.practice.actions.sheathing.controls.enabled = true;
            m.practice.actions.sheathing.controls.unarmed = true;
            let mut run = |player: &mut Player, m: &mut Mission, buttons| {
                port.update(Pad {
                    buttons,
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, player, &mut || 0);
            };
            for _ in 0..6 {
                run(&mut player, &mut m, 0);
            }
            for _ in 0..=usize::from(data.definition.hero == Hero::Rin) {
                run(&mut player, &mut m, R3);
                run(&mut player, &mut m, 0);
            }
            assert!(m.weapon_stowed(player.actor.id));
            let mut changes = Vec::new();
            let mut hits = Vec::new();
            for tick in 0..=145 {
                if disable && tick == 9 {
                    m.set_practice(Default::default());
                }
                let previous = player.actor.motion;
                run(
                    &mut player,
                    &mut m,
                    if tick % 8 == 0 && tick < 55 {
                        SQUARE
                    } else {
                        0
                    },
                );
                if player.actor.motion != previous {
                    changes.push((tick, player.actor.motion));
                }
                for event in &player.events {
                    if let Event::AttackOn(a) = event {
                        hits.push((a.shape, a.damage));
                    }
                }
                if player.actor.action == 1 {
                    break;
                }
                assert_eq!(m.weapon_override(&player), Some(false));
            }
            assert_eq!(changes, [(1, 84), (16, 85), (40, 86), (105, 0)]);
            assert_eq!(hits, [(7, 5), (3, 5), (5, 10)]);
            assert_eq!(player.weapons.primary.kind, weapon);
            assert_eq!(m.weapon_stowed(player.actor.id), !disable);
            if !disable {
                run(&mut player, &mut m, R3);
                run(&mut player, &mut m, 0);
            }
            run(&mut player, &mut m, SQUARE);
            run(&mut player, &mut m, 0);
            assert!(!player.unarmed_combo());
            assert_eq!(
                player.selected_motion,
                data.definition.motion(84, false).unwrap()
            );
        }
    });
}
