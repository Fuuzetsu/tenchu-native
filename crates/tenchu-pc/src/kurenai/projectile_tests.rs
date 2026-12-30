use super::*;
use tenchu_kurenai::{input::TRIANGLE, mission::HitEvent};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_shuriken() {
    for (release, cancel) in [(1, false), (50, false), (50, true)] {
        fixture(|stage, data, mut player, mut control| {
            let mut port = Port::default();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            player.actor.inventory.add(0x2713, 1);
            control.view.eye = player.actor.position - Vec3::Y * 120.;
            control.view.target = control.view.eye + Vec3::new(-60., 12., -80.);
            let mut first = None;
            let mut pickup = None;
            let mut last = 0;
            let mut poses = Vec::new();
            let mut sight = Vec::new();
            let mut sparks = vec![];
            for tick in 0..180 {
                m.combat.contacts(0);
                m.hit_events.clear();
                port.update(Pad {
                    buttons: if cancel && tick == 13 {
                        TRIANGLE | SQUARE
                    } else if tick < release {
                        TRIANGLE
                    } else {
                        0
                    },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                if player.actor.motion != last {
                    last = player.actor.motion;
                    poses.push((tick, last));
                }
                if player.reticle.is_some() {
                    sight.push(tick);
                }
                if m.hit_events
                    .iter()
                    .any(|e| matches!(e, HitEvent::GroundEffect { kind: 0x68, .. }))
                {
                    sparks.push(tick);
                }
                let Some(item) = m.items.items.first() else {
                    continue;
                };
                if item.body.flags & 0x100 != 0 {
                    first.get_or_insert((
                        tick,
                        item.body.position,
                        item.body.velocity,
                        item.aim_point,
                    ));
                }
                if item.body.flags & 4 != 0 {
                    pickup.get_or_insert((tick, item.body.position));
                }
            }
            assert_eq!(player.actor.inventory.count(0x2713), u8::from(cancel));
            if cancel {
                assert_eq!(sight, (7..13).collect::<Vec<_>>());
                assert_eq!(poses[1], (14, 0));
                assert!(first.is_none() && m.items.items.is_empty());
                return;
            }
            let (launch, p, v, target) = first.unwrap();
            assert_eq!(m.combat.attack_id, 2);
            assert!((v.length() - 23.9988).abs() < 0.00001);
            if release == 1 {
                assert_eq!(poses, [(0, 120), (14, 121), (47, 0)]);
                assert!(sight.is_empty() && target.is_none());
                assert_eq!(launch, 27);
                assert!(
                    (p.y - if data.definition.hero == Hero::Ayame {
                        -1604.5737
                    } else {
                        -1605.3558
                    })
                    .abs()
                        < 0.001
                );
                assert_eq!(sparks, [40]);
                assert_eq!(pickup.unwrap().0, 45);
            } else {
                assert_eq!(poses, [(0, 120), (50, 121), (83, 0)]);
                assert_eq!(sight, (7..50).collect::<Vec<_>>());
                assert_eq!(launch, 63);
                assert_eq!(target, Some(Vec3::new(2406., -1564., -8131.3335)));
                assert_eq!(sparks, [83]);
                assert_eq!(pickup.unwrap().0, 88);
            }
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_shuriken_guard() {
    for guard in [0, 0x400000000, 0x400000000000] {
        fixture(|stage, data, mut player, control| {
            let mut port = Port::default();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            player.actor.inventory.add(0x2713, 1);
            for tick in 0..31 {
                m.combat.contacts(0);
                port.update(Pad {
                    buttons: if tick == 0 { TRIANGLE } else { 0 },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
            }
            let star = &m.items.items[0];
            let previous = star.body.velocity;
            let p = star.body.position;
            let mut defender = Player::new(data, stage.start).unwrap();
            let c = &mut defender.actor;
            c.id = 71;
            c.control_type = 1;
            c.guard.enabled = true;
            c.action_flags = guard;
            c.hit_confirmed = 1;
            c.last_hit = Some(star.id);
            m.damage_hit(c, &mut defender.model, stage, 0, &data.rates, &mut || 0);
            m.tick_items(stage, data, &mut player, &mut || 0);
            let item = &m.items.items[0];
            if guard == 0 {
                assert_eq!(c.action, 0x24);
                assert!(m.combat.object(Some(item.id)).is_none());
                assert_ne!(item.body.flags & 8, 0);
                return;
            }
            assert_eq!(item.owner, Some(71));
            let o = m.combat.object(Some(item.id)).unwrap();
            assert_eq!(o.owner, Some(71));
            assert!(matches!(o.strike.hits[0], Hit::Sphere { radius: 20., .. }));
            let v = item.body.velocity;
            if guard == 0x400000000 {
                assert_eq!(c.action, 0x3c);
                assert!(v.x * previous.x < 0. && v.z * previous.z < 0.);
                assert!((item.body.position.y - p.y - 2.7474365).abs() < 0.001);
            } else {
                assert!((v.with_y(0.).length() - 2.).abs() < 0.00001);
                assert_eq!(v.y, 12.);
                assert_eq!(item.body.flags & 0x200, 0);
            }
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_crawl_shuriken() {
    for code in [0x2713, 0x2716] {
        fixture(|stage, data, _, mut control| {
            let mut start = stage.start;
            start.position = [4955., -1925., -1450.];
            start.yaw = std::f32::consts::FRAC_PI_2;
            let mut player = Player::new(data, start).unwrap();
            player.actor.change_action(8);
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            let mut port = Port::default();
            player.actor.inventory.add(code, 1);
            let mut last = (0, 0);
            let mut changes = vec![];
            let mut launched = None;
            for tick in 0..155 {
                control.view.eye = player.actor.position - Vec3::Y * 30.;
                control.view.target = control.view.eye - Vec3::X * 20.;
                m.combat.contacts(0);
                port.update(Pad {
                    buttons: if tick < 90 {
                        R1
                    } else if tick < 105 {
                        TRIANGLE
                    } else {
                        0
                    },
                    left: [127, if (3..90).contains(&tick) { 0 } else { 127 }],
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                if let Some(item) = m.items.items.first()
                    && item.body.flags & 0x100 != 0
                {
                    launched.get_or_insert((tick, item.mode, item.body.position));
                }
                let state = (player.actor.action, player.actor.step);
                if state != last {
                    changes.push((tick, state));
                    last = state;
                }
            }
            assert_eq!(
                &changes[changes.len() - 5..],
                &[
                    (90, (0x61, 1)),
                    (101, (0x61, 2)),
                    (105, (0x61, 3)),
                    (117, (0x61, 4)),
                    (138, (10, 13))
                ]
            );
            let (tick, mode, p) = launched.unwrap();
            assert_eq!((tick, mode), (118, 3));
            assert!((p.x - 4746.286).abs() < 0.001);
            assert_eq!(player.camera_action, 18);
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_spread() {
    fixture(|stage, data, mut player, control| {
        let mut m = Mission::new(0, 1);
        m.register_player(&mut player.actor);
        player.actor.inventory.add(0x2742, 1);
        let mut port = Port::default();
        let mut impacts = vec![];
        let mut launch = None;
        let mut ids = vec![];
        let mut end = 0;
        for tick in 0..170 {
            m.combat.contacts(0);
            m.hit_events.clear();
            port.update(Pad {
                buttons: if tick == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            player
                .tick(data, stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            m.tick_items(stage, data, &mut player, &mut || 0);
            for e in &m.hit_events {
                if matches!(e, HitEvent::GroundEffect { kind: 0x6b, .. }) {
                    impacts.push(tick);
                }
            }
            if tick < 10 {
                assert_eq!(m.items.items.len(), (tick + 2).min(9));
            }
            if !m.combat.targets.is_empty() && launch.is_none() {
                launch = Some(tick);
                ids = m.combat.targets.iter().map(|o| o.strike.id).collect();
            }
            if m.items.items.is_empty() {
                end = tick;
                break;
            }
        }
        assert_eq!(launch, Some(26));
        assert_eq!(ids, [1; 8]);
        let seventh = if data.definition.hero == Hero::Ayame {
            46
        } else {
            44
        };
        assert_eq!(impacts, [36, 36, 36, 37, 38, 42, seventh, 57]);
        assert_eq!(end, 59);
        assert_eq!(m.combat.attack_id, 9);
        assert!(m.combat.targets.is_empty());
        assert_eq!(player.actor.inventory.count(0x2742), 0);
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_darts() {
    for (release, cancel, code) in [
        (1, false, 0x2716),
        (50, false, 0x2716),
        (50, true, 0x2716),
        (1, false, 0x276b),
    ] {
        fixture(|stage, data, mut player, mut control| {
            let mut port = Port::default();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            player.actor.inventory.add(code, 1);
            control.view.eye = player.actor.position - Vec3::Y * 120.;
            control.view.target = control.view.eye + Vec3::new(-60., 12., -80.);
            let mut first = None;
            let mut last = 0;
            let mut poses = Vec::new();
            let mut sight = Vec::new();
            let mut sparks = vec![];
            for tick in 0..180 {
                m.combat.contacts(0);
                m.hit_events.clear();
                port.update(Pad {
                    buttons: if cancel && tick == 13 {
                        TRIANGLE | R1
                    } else if tick < release {
                        TRIANGLE
                    } else {
                        0
                    },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                if player.actor.motion != last {
                    last = player.actor.motion;
                    poses.push((tick, last));
                }
                if player.reticle.is_some() {
                    sight.push(tick);
                }
                if m.hit_events
                    .iter()
                    .any(|e| matches!(e, HitEvent::GroundEffect { kind: 0x69, .. }))
                {
                    sparks.push(tick);
                }
                if let Some(item) = m
                    .items
                    .items
                    .iter()
                    .find(|i| matches!(i.code, 0x2717 | 0x276b) && i.body.flags & 0x100 != 0)
                {
                    first.get_or_insert((
                        tick,
                        item.body.position,
                        item.body.velocity,
                        item.aim_point,
                    ));
                }
            }
            assert_eq!(player.actor.inventory.count(code), u8::from(cancel));
            assert!(m.items.items.is_empty());
            if cancel {
                assert_eq!(poses, [(0, 127), (14, 0)]);
                assert_eq!(sight, (7..13).collect::<Vec<_>>());
                assert!(first.is_none() && sparks.is_empty());
                assert_eq!(m.combat.attack_id, 0);
                return;
            }
            let (tick, _, v, aim) = first.unwrap();
            let ayame = i32::from(data.definition.hero == Hero::Ayame);
            assert_eq!(m.combat.attack_id, 1);
            if code == 0x276b {
                assert_eq!(tick, 27);
                assert_eq!(sparks, [40]);
                assert!((v.length() - 23.9988).abs() < 0.00001);
            } else {
                assert!((v.length() - 24.).abs() < 0.00001);
                if release == 1 {
                    assert_eq!(poses, [(0, 127), (40, 128), (111, 0)]);
                    assert!(sight.is_empty() && aim.is_none());
                    assert_eq!(tick, 67 - ayame);
                    assert_eq!(v.y, 0.);
                    assert_eq!(sparks, [82 - ayame]);
                } else {
                    assert_eq!(poses, [(0, 127), (50, 128), (121, 0)]);
                    assert_eq!(sight, (7..50).collect::<Vec<_>>());
                    assert_eq!(tick, 77 - ayame);
                    assert_eq!(aim, Some(Vec3::new(2406., -1564., -8131.3335)));
                    assert_eq!(sparks, [98 - ayame]);
                }
            }
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bell() {
    for attach in [false, true] {
        fixture(|stage, data, mut player, control| {
            let mut port = Port::default();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            player.actor.inventory.add(0x271a, 1);
            let mut rings = vec![];
            let mut end = 0;
            for tick in 0..1400 {
                m.combat.contacts(0);
                m.hit_events.clear();
                port.update(Pad {
                    buttons: if tick == 0 { TRIANGLE } else { 0 },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                let Some(item) = m.items.items.last() else {
                    end = tick;
                    break;
                };
                if attach && tick == 72 {
                    let p = item.body.position;
                    m.combat.targets.push(tenchu_kurenai::combat::Opponent {
                        id: 88,
                        category: 100,
                        position: p,
                        stage_position: p,
                        body: Hit::Sphere {
                            center: p,
                            radius: 30.,
                        },
                        ..Default::default()
                    });
                    let pose = m.combat.poses.entry(88).or_default();
                    pose.translation = p;
                    pose.bones[7] = glam::Mat4::from_translation(p);
                    pose.bones[9] = glam::Mat4::from_translation(p - Vec3::Y * 20.);
                    pose.bones[10] = glam::Mat4::from_translation(p + Vec3::X * 20.);
                }
                if attach && tick == 73 {
                    assert_eq!(item.hit_target, Some(88));
                    assert_eq!(item.attached_bone, 9);
                    assert_eq!(item.body.position, Vec3::Y * 14.);
                    m.combat.object_mut(Some(88)).unwrap().stage_position = Vec3::Z * 77.;
                }
                if attach && tick == 83 {
                    assert!(m.items.items.iter().all(|i| i.code != 0x271b));
                }
                if attach && tick == 80 {
                    m.combat.object_mut(Some(88)).unwrap().action_flags2 |= 0x1000000;
                }
                for e in &m.hit_events {
                    if let HitEvent::Noise {
                        range_squared: 810000.,
                        position,
                        kind: 1,
                        difficulty: 7,
                    } = e
                    {
                        assert_eq!(
                            *position,
                            if attach {
                                Vec3::Z * 77.
                            } else {
                                item.body.position
                            }
                        );
                        assert_eq!(item.frames, 1200);
                        rings.push(tick);
                    }
                }
            }
            assert_eq!(rings, [if attach { 74 } else { 118 }]);
            assert_eq!(end, if attach { 113 } else { 1363 });
            assert_eq!(player.actor.inventory.count(0x271a), 0);
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_sticky() {
    use tenchu_kurenai::input::R3;
    for attach in [false, true] {
        fixture(|stage, data, mut player, mut control| {
            control.view.eye = player.actor.position;
            let mut port = Port::default();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            m.practice.actions.sheathing.controls.enabled = !attach;
            player.actor.inventory.add(0x272f, 1);
            m.random.add_seed(42);
            let mut hits = vec![];
            let mut blasts = vec![];
            let mut end = 0;
            for tick in 0..180 {
                m.combat.contacts(0);
                m.hit_events.clear();
                port.update(Pad {
                    buttons: match tick {
                        0 => TRIANGLE,
                        90 if attach => R3,
                        100 | 110 => R3,
                        _ => 0,
                    },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                let Some(item) = m.items.items.first() else {
                    end = tick;
                    break;
                };
                if tick == 12 {
                    assert_eq!(m.items.items[1].code, 0x272e);
                    assert!(m.items.items[1].visible);
                    assert!(m.items.items[1].angles.y > 0.);
                }
                if attach && tick == 32 {
                    let p = item.body.position;
                    m.combat.targets.push(tenchu_kurenai::combat::Opponent {
                        id: 88,
                        category: 100,
                        position: p,
                        stage_position: p,
                        body: Hit::Sphere {
                            center: p,
                            radius: 30.,
                        },
                        ..Default::default()
                    });
                    let pose = m.combat.poses.entry(88).or_default();
                    pose.translation = p;
                    pose.bones[12] = glam::Mat4::from_translation(p - Vec3::Z * 40.);
                    control.view.eye.x += 5000.;
                }
                if attach && tick == 90 {
                    assert!(!item.visible);
                    assert_eq!(item.body.position, Vec3::Z * 14.);
                    assert_ne!(player.input.buttons.pressed & R3, 0);
                    control.view.eye = player.actor.position;
                    m.combat.poses.get_mut(&88).unwrap().bones[12].w_axis.x += 75.;
                }
                if tick == 100 {
                    assert_eq!(m.weapon_display(player.actor.id), None);
                    assert_eq!(player.input.buttons.pressed & R3, 0);
                    if attach {
                        assert_eq!(item.hit_target, Some(88));
                        assert_eq!(
                            item.body.position,
                            m.combat.poses[&88].bones[12].w_axis.truncate() - Vec3::X * 14.
                        );
                    }
                }
                if tick == 110 {
                    assert_eq!(m.weapon_display(player.actor.id).is_some(), !attach);
                    assert_ne!(player.input.buttons.pressed & R3, 0);
                }
                if let Some(o) = m.combat.object(Some(item.id))
                    && let Hit::Sphere {
                        radius: 120.,
                        center,
                    } = o.strike.hits[0]
                {
                    assert_eq!(o.strike.flags, 0x10026051);
                    assert_eq!(o.strike.damage, 45.);
                    hits.push((tick, center));
                }
                for e in &m.hit_events {
                    if let HitEvent::Effect {
                        position,
                        kind: 0x73,
                        ..
                    } = e
                    {
                        blasts.push((tick, *position));
                    }
                }
            }
            assert_eq!(end, 126);
            assert_eq!(blasts.len(), 1);
            let (tick, origin) = blasts[0];
            assert_eq!(tick, 101);
            let center = if attach {
                assert_eq!(origin, m.combat.poses[&88].bones[12].w_axis.truncate());
                origin
            } else {
                assert_eq!(origin.y, -1518.);
                origin + Vec3::X * 10.
            };
            assert_eq!(hits, [102, 106, 110, 114, 118, 122].map(|t| (t, center)));
            assert_eq!(m.combat.attack_id, if attach { 3 } else { 2 });
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guns() {
    for (code, hold) in [(0x2746, 1), (0x2746, 70), (0x2746, -1), (0x2749, 1)] {
        fixture(|stage, data, mut player, mut control| {
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            player.actor.inventory.add(code, 1);
            let mut port = Port::default();
            control.view.eye = player.actor.position - Vec3::Y * 100.;
            control.view.target = control.view.eye + Vec3::new(-60., 12., -80.);
            let mut returned = None;
            let mut effects = vec![];
            let mut body = vec![];
            let mut strikes = vec![];
            let mut first = None;
            for tick in 0..220 {
                m.combat.contacts(0);
                m.hit_events.clear();
                port.update(Pad {
                    buttons: if tick < hold || hold < 0 && tick <= 20 {
                        TRIANGLE | if tick == 20 && hold < 0 { SQUARE } else { 0 }
                    } else {
                        0
                    },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                if player.actor.action != 0x61 {
                    returned.get_or_insert(tick);
                }
                for e in &m.hit_events {
                    if let HitEvent::Effect { kind, .. } = e {
                        effects.push((tick, *kind));
                    }
                }
                if let Some(o) = m
                    .combat
                    .targets
                    .iter()
                    .find(|o| matches!(o.category, 0x276f | 0x2747))
                {
                    first.get_or_insert((tick, o.velocity, o.strike.damage));
                    if let Hit::Sphere { radius, .. } = o.body {
                        body.push((tick, radius));
                    }
                    if let Hit::Sphere { radius, .. } = o.strike.hits[0] {
                        strikes.push((tick, radius));
                    }
                }
            }
            assert!(m.items.items.is_empty());
            assert_eq!(player.actor.inventory.count(code), u8::from(hold < 0));
            if hold < 0 {
                assert_eq!(returned, Some(21));
                assert_eq!(first, None);
                return;
            }
            let ayame = data.definition.hero == Hero::Ayame;
            if code == 0x2746 && ayame {
                // Forced inventory only. Stage placement substitutes the fire arrow.
                assert_eq!(first, None);
                assert!(effects.is_empty());
                assert_eq!(returned, Some(if hold == 1 { 15 } else { 75 }));
                return;
            }
            let (launch, velocity, damage) = first.unwrap();
            if code == 0x2749 {
                let (tick, impact) = if ayame { (90, 91) } else { (56, 62) };
                assert_eq!(effects, [(tick, 0x78), (impact, 0x79)]);
                assert_eq!((launch, damage), (tick, 120.));
                assert!((velocity.length() - 60.).abs() < 0.001);
                assert!(body.is_empty());
                if ayame {
                    assert!(strikes.is_empty());
                } else {
                    assert_eq!(
                        strikes,
                        (56..=62).map(|tick| (tick, 30.)).collect::<Vec<_>>()
                    );
                }
                return;
            }
            let (start, impact, first_body, first_blast) = if hold == 1 {
                (41, 54, 42, 54)
            } else {
                (71, 89, 74, 90)
            };
            assert_eq!((launch, damage), (start, 100.));
            assert!((velocity.length() - 32.).abs() < 0.001);
            assert_eq!(effects, [(start, 0x7a), (impact, 0x7b)]);
            assert_eq!(
                body,
                (first_body..impact)
                    .step_by(4)
                    .map(|tick| (tick, 20.))
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                strikes,
                [0, 4, 8, 12, 16, 20].map(|dt| (first_blast + dt, 150.))
            );
        });
    }
}
