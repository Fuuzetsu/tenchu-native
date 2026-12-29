use super::*;
use tenchu_kurenai::{combat::Opponent, input::TRIANGLE, mission::HitEvent};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_mines() {
    for (code, partner) in [
        (0x2718, false),
        (0x271f, false),
        (0x271f, true),
        (0x2722, false),
    ] {
        fixture(|stage, data, mut player, control| {
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            let mut port = Port::default();
            player.actor.inventory.add(code, 1);
            let mut first = None;
            let mut pose = None;
            let mut hits = vec![];
            let mut effects = vec![];
            for tick in 0..225 {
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
                    if let HitEvent::Effect { kind, .. } = e {
                        effects.push((tick, *kind));
                    }
                }
                if let Some(item) = m.items.items.first() {
                    if item.visible && first.is_none() {
                        first = Some(tick);
                        pose = Some(item.body.position);
                    }
                    if tick == 75 {
                        let p = item.body.position;
                        let (s, c) = item.angles.y.sin_cos();
                        let target = p - Vec3::new(s, 0., c) * 150.;
                        let id = if partner { 1 } else { 88 };
                        m.combat.poses.entry(id).or_default().bones[1] =
                            glam::Mat4::from_translation(target - Vec3::Y * 80.);
                        let contact = Opponent {
                            id,
                            category: if partner { 1 } else { 100 },
                            position: p,
                            stage_position: p,
                            body: Hit::Sphere {
                                center: p,
                                radius: 20.,
                            },
                            ..Default::default()
                        };
                        if partner {
                            m.combat.players[1] = Some(contact);
                        } else {
                            m.combat.targets.push(contact);
                        }
                    }
                    if let Some(o) = m.combat.object(Some(item.id))
                        && let Hit::Cylinder { radius, .. } = o.strike.hits[0]
                    {
                        hits.push((tick, radius));
                    }
                }
            }
            assert_eq!(first, Some(29));
            assert_eq!(pose, Some(Vec3::new(2676.4316, -1508., -7734.817)));
            assert_eq!(player.actor.inventory.count(code), 0);
            match code {
                0x2718 => {
                    assert!(effects.is_empty() && hits.is_empty());
                    assert_eq!(m.items.items[0].rice_color, Some([46, 27, 29]));
                    assert_ne!(m.items.items[0].body.flags & 4, 0);
                }
                0x271f => {
                    assert_eq!(effects, [(93, 0x80)]);
                    assert_eq!(hits.len(), 14);
                    assert_eq!(hits[0], (94, 12.5));
                    assert_eq!(hits[12..], [(106, 162.5), (107, 162.5)]);
                    assert_eq!(m.combat.attack_id, 2);
                    assert!(m.items.items.is_empty());
                }
                _ => {
                    assert_eq!(effects, [(79, 0x72)]);
                    assert_eq!(
                        hits,
                        [(82, 150.), (86, 150.), (90, 150.), (94, 150.), (98, 150.)]
                    );
                    assert_eq!(m.combat.attack_id, 2);
                    assert!(m.items.items.is_empty());
                }
            }
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_placement_return() {
    fixture(|stage, data, _, control| {
        let mut start = stage.start;
        start.position = [4955., -1925., -1450.];
        start.yaw = std::f32::consts::FRAC_PI_2;
        let mut player = Player::new(data, start).unwrap();
        let mut m = Mission::new(0, 1);
        m.register_player(&mut player.actor);
        let mut port = Port::default();
        player.actor.inventory.add(0x2722, 1);
        for tick in 0..90 {
            m.combat.contacts(0);
            port.update(Pad {
                buttons: if tick == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            player
                .tick(data, stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            m.tick_items(stage, data, &mut player, &mut || 0);
            assert_eq!(player.actor.inventory.count(0x2722), u8::from(tick >= 40));
            assert!(m.items.items.iter().all(|i| !i.visible));
        }
        assert!(m.items.items.is_empty());
        assert_eq!(m.combat.attack_id, 0);
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_fireworks() {
    fixture(|stage, data, _, control| {
        for roof in [false, true] {
            let mut start = stage.start;
            start.position = [10570., -1900., 437.5];
            start.yaw = 0.;
            if roof {
                start.position = [1561.1769, -1454.2395, -6334.8433];
                start.yaw = 0.;
            }
            let mut player = Player::new(data, start).unwrap();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            let mut port = Port::default();
            player.actor.inventory.add(0x2745, 1);
            let mut events = vec![];
            let mut volumes = vec![];
            for tick in 0..390 {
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
                    if matches!(
                        e,
                        HitEvent::FireworkLaunch(_)
                            | HitEvent::FireworkBurst(_)
                            | HitEvent::Blast { .. }
                    ) {
                        events.push((tick, *e));
                    }
                }
                if let Some(o) = m.combat.targets.first()
                    && let Hit::Sphere { radius, .. } = o.strike.hits[0]
                {
                    volumes.push((tick, radius));
                }
            }
            assert_eq!(events.len(), 2);
            assert!(matches!(events[0], (209, HitEvent::FireworkLaunch(_))));
            assert_eq!(volumes[0], (211, 60.));
            assert!(m.items.items.is_empty());
            if roof {
                assert!(matches!(events[1], (215, HitEvent::Blast { .. })));
                assert_eq!(m.items.fireworks_frames, 0);
                assert_eq!(m.combat.attack_id, 3);
                assert_eq!(volumes.len(), 14);
                assert_eq!(volumes[13], (224, 100.));
            } else {
                let p = Vec3::new(10570., -5000., 372.5);
                assert_eq!(events[1], (286, HitEvent::FireworkBurst(p)));
                assert_eq!(m.items.fireworks_source, p);
                assert_eq!(m.items.fireworks_frames, 197);
                assert_eq!(m.combat.attack_id, 2);
                assert_eq!(volumes.len(), 75);
                assert_eq!(volumes[74], (285, 60.));
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_mouse() {
    fixture(|stage, data, _, control| {
        for release in [40, 140, 150, 550] {
            let mut start = stage.start;
            if matches!(release, 140 | 150) {
                start.position = [if release == 140 { 10570. } else { 10680. }, -1900., 437.5];
                start.yaw = std::f32::consts::FRAC_PI_2;
            }
            let mut player = Player::new(data, start).unwrap();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            let mut port = Port::default();
            player.actor.inventory.add(0x2736, 1);
            let mut pose = vec![];
            let mut moments = vec![];
            let mut last = 0;
            let mut end = 0;
            for tick in 0..640 {
                m.combat.contacts(0);
                m.hit_events.clear();
                port.update(Pad {
                    buttons: if tick < release { TRIANGLE } else { 0 },
                    left: if release == 150 && (35..80).contains(&tick) {
                        [127, 254]
                    } else {
                        [127, 127]
                    },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                if player.actor.motion != last {
                    last = player.actor.motion;
                    pose.push((tick, last));
                }
                for e in &m.hit_events {
                    if let HitEvent::Effect { kind, .. } | HitEvent::ItemEffect { kind, .. } = e {
                        moments.push((tick, *kind));
                    }
                }
                let Some(item) = m.items.items.first() else {
                    end = tick;
                    break;
                };
                if release == 150 {
                    match tick {
                        35 => assert!((item.angles.y - 1.5009832).abs() < 1e-6),
                        46..=80 => {
                            assert_eq!(item.frames, 866);
                            if tick == 80 {
                                assert!((item.body.position.y + 1509.).abs() < 0.01);
                            }
                        }
                        _ => (),
                    }
                }
            }
            assert_eq!(pose[0], (0, 0x7b));
            match release {
                40 => {
                    assert_eq!(pose[1], (40, 0x7c));
                    assert_eq!(moments, [(29, 0x70), (82, 0x75)]);
                    assert_eq!(end, 95);
                }
                140 => {
                    assert!(moments.is_empty());
                    assert_eq!(end, 42);
                    assert_eq!(player.actor.inventory.count(0x2736), 1);
                }
                150 => {
                    assert_eq!(pose[1], (150, 0x7c));
                    assert_eq!(moments, [(29, 0x70), (198, 0x75)]);
                    assert_eq!(end, 211);
                }
                _ => {
                    assert_eq!(moments, [(29, 0x70), (330, 0x70), (481, 0x74), (522, 0x75)]);
                    assert_eq!(pose[1..], [(481, 0x7c), (483, 0x29), (510, 0x2a)]);
                    assert_eq!(end, 535);
                }
            }
        }
    });
}
