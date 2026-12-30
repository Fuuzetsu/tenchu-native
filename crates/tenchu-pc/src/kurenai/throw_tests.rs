use super::*;
use tenchu_kurenai::{input::TRIANGLE, mission::HitEvent};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_ceiling_throw_warning() {
    fixture(|stage, data, _, control| {
        if data.definition.hero != Hero::Ayame {
            return;
        }
        let mut start = stage.start;
        start.position = [1561.1769, -1454.2395, -6334.8433];
        start.yaw = 0.0;
        for code in [0x2714, 0x2715, 0x2719, 0x2723, 0x2737] {
            let mut player = Player::new(data, start).unwrap();
            let mut mission = Mission::new(0, 1);
            mission.register_player(&mut player.actor);
            player.actor.inventory.add(code, 1);
            player.actor.abilities = unlocked_abilities(data.definition.hero, 4);
            player.camera_dummy_height = Some(start.position[1]);
            let mut port = Port::default();
            let mut warnings = Vec::new();
            for tick in 0..=1346 {
                port.update(Pad {
                    buttons: match tick {
                        0 => CROSS,
                        1..=2 => 0,
                        875 => R1 | TRIANGLE,
                        _ => R1,
                    },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || 0)
                    .unwrap();
                mission.tick_items(stage, data, &mut player, &mut || 0);
                let c = &player.actor;
                match tick {
                    21 => {
                        assert_eq!((c.action, c.step), (0x66, 0));
                        assert_eq!(player.attachment_camera_height(), None);
                    }
                    875 => assert_eq!((c.action, c.motion), (0x61, 0xde)),
                    942 => assert_eq!((c.action, c.step, c.motion), (0x66, 2, 0xdd)),
                    1289 => assert_eq!((c.step, player.climb_stamina), (20, -5)),
                    1346 => assert_eq!((c.action, player.climb_stamina), (8, 6000)),
                    _ => (),
                }
                if (875..=942).contains(&tick) {
                    assert_eq!(player.climb_stamina, 1730);
                    assert_eq!(player.attachment_camera_height(), Some(c.ledge.anchor.y));
                }
                if (943..960).contains(&tick) {
                    assert_eq!(player.quake_requests, 0);
                }
                for event in &player.events {
                    if let Event::Vibration { large, frames, .. } = event {
                        warnings.push((tick, *large, *frames, player.quake_requests));
                    }
                }
            }
            assert_eq!(
                &warnings[..3],
                &[(862, 50, 30, 1), (960, 50, 30, 1), (990, 65, 30, 2)]
            );
            assert_eq!(warnings.last(), Some(&(1289, 0, 1, 0)));
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_wall_throw_camera() {
    use std::f32::consts::FRAC_PI_2;
    use tenchu_kurenai::{camera::Camera, items::Rack, world::World};

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    for hero in [Hero::Rin, Hero::Ayame] {
        let w = World::load(
            &assets,
            hero,
            0,
            Mission::new(0, 1),
            0,
            &Rack::from_save([-1; 100]),
        )
        .unwrap();
        let (stage, data) = (&w.stage, &w.data);
        // Each pair of shoulder contacts straddles a cardinal. Adding the
        // camera offset wraps the last bit to the opposite side of the seam.
        let back = f32::from_bits(0x4049_0fda);
        for (axis, x, yaw, motion) in [(254, 4955., -back, 0x8b), (0, 5020., back, 0x8c)] {
            let mut start = stage.start;
            start.position = [x, -1925., -1450.];
            start.yaw = FRAC_PI_2;
            for code in [0x2714, 0x2715, 0x2719, 0x2723, 0x2737] {
                let mut player = Player::new(data, start).unwrap();
                let mut m = Mission::new(0, 1);
                m.register_player(&mut player.actor);
                player.actor.inventory.add(code, 1);
                let mut camera = Camera::new(&player, &data.camera);
                let mut port = Port::default();
                for tick in 0..120 {
                    if tick == 23 {
                        // Supply the corner stop after entering the wall slide.
                        assert_eq!(player.wall_state(), 2);
                        player.actor.attachment.corner = 10;
                    }
                    port.update(Pad {
                        buttons: R1 | if tick == 24 { TRIANGLE } else { 0 },
                        left: [if (21..=23).contains(&tick) { axis } else { 127 }, 127],
                        ..Default::default()
                    });
                    player
                        .tick(data, stage, &port, Control::default(), &mut m, &mut || 0)
                        .unwrap();
                    m.tick_items(stage, data, &mut player, &mut || 0);
                    camera
                        .tick(
                            (&player, &w.roster),
                            &data.camera,
                            stage,
                            &port,
                            &mut m,
                            &mut || 0,
                        )
                        .unwrap();
                    if tick >= 23 {
                        assert_eq!(
                            player.wall_camera_yaw(),
                            Some(yaw),
                            "{hero:?} {code:#x} tick {tick}"
                        );
                    }
                    if tick == 24 {
                        assert_eq!((player.actor.action, player.actor.motion), (0x61, motion));
                    }
                    if tick >= 44 {
                        assert!(camera.yaw.abs() > 3.12, "{hero:?} {code:#x} tick {tick}");
                    }
                }
                assert_eq!((player.actor.action, player.actor.step), (0x1c, 2));
                assert_eq!(player.actor.inventory.count(code), 0);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bombs() {
    for (code, timer) in [(0x2715, 32768), (0x2715, 0), (0x2720, 0), (0x2723, 0)] {
        fixture(|stage, data, mut player, control| {
            let mut m = Mission::new(0, 1);
            let mut port = Port::default();
            player.actor.inventory.add(code, 1);
            m.register_player(&mut player.actor);
            let mut bounces = Vec::new();
            let mut hits = Vec::new();
            let mut effects = Vec::new();
            let mut last = 0;
            let mut released = None;
            let mut end = 0;
            for tick in 0..450 {
                m.combat.contacts(0);
                port.update(Pad {
                    buttons: if tick == 0 { TRIANGLE } else { 0 },
                    ..Default::default()
                });
                m.hit_events.clear();
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || timer);
                for &event in &m.hit_events {
                    if let HitEvent::ItemEffect { kind, .. } | HitEvent::Effect { kind, .. } = event
                    {
                        effects.push((tick, kind));
                    }
                }
                let Some(item) = m.items.items.first() else {
                    end = tick;
                    break;
                };
                if item.body.flags & 0x100 != 0 && released.is_none() {
                    released = Some((tick, item.body.velocity.y));
                }
                if item.bounce_count != last {
                    last = item.bounce_count;
                    bounces.push(tick);
                }
                if let Some(o) = m.combat.object(Some(item.id))
                    && o.strike.hits[0] != Hit::None
                {
                    hits.push(tick);
                }
            }
            let ayame = i32::from(data.definition.hero == Hero::Ayame);
            match code {
                0x2715 => {
                    assert_eq!(released, Some((32, 1.5)));
                    assert_eq!(
                        bounces,
                        if ayame == 1 {
                            [56, 73, 84, 91, 96]
                        } else {
                            [56, 75, 86, 93, 98]
                        }
                    );
                    if timer == 0 {
                        assert_eq!(effects, [(32, 0x70)]);
                        assert!(hits.is_empty());
                        let dud = &m.items.items[0];
                        assert_ne!(dud.body.flags & 4, 0);
                        assert!(matches!(
                            m.combat.object(Some(dud.id)).unwrap().body,
                            Hit::Cylinder { radius: 5., .. }
                        ));
                    } else {
                        assert_eq!(effects, [(32, 0x70), (334, 0x71)]);
                        assert_eq!(hits, [334, 338, 342, 346, 350, 354]);
                        assert_eq!(end, 357);
                    }
                }
                0x2720 => {
                    assert_eq!(released, Some((35 + ayame, 24.5)));
                    assert_eq!(bounces, [37 + ayame, 46 + ayame]);
                    assert_eq!(effects, [(58 + ayame, 0x81)]);
                    assert_eq!(hits, (59 + ayame..=74 + ayame).collect::<Vec<_>>());
                    assert_eq!(end, 76 + ayame);
                }
                _ => {
                    assert_eq!(released, Some((32, 24.5)));
                    assert_eq!(bounces, [39, 48, 54, 58]);
                    assert_eq!(effects, [(48, 0x6c)]);
                    assert_eq!(hits, (50..=346).step_by(4).chain([347]).collect::<Vec<_>>());
                    assert_eq!(end, 431);
                }
            }
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bomb_contact() {
    use tenchu_kurenai::combat::Opponent;
    for block in [false, true] {
        fixture(|stage, data, mut player, control| {
            let mut m = Mission::new(0, 1);
            let mut port = Port::default();
            player.actor.inventory.add(0x2715, 1);
            m.register_player(&mut player.actor);
            for tick in 0..40 {
                m.combat.contacts(0);
                port.update(Pad {
                    buttons: if tick == 0 { TRIANGLE } else { 0 },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                let item = &m.items.items[0];
                if tick == 34 {
                    let center = item.body.position;
                    let delta = item.body.velocity;
                    m.combat.targets.push(Opponent {
                        id: 71,
                        category: 100,
                        position: center,
                        stage_position: center + delta,
                        yaw: delta.x.atan2(delta.z),
                        action_flags: if block { 0x400000000000 } else { 0 },
                        body: Hit::Sphere {
                            center,
                            radius: 20.,
                        },
                        ..Default::default()
                    });
                }
                if tick == 35 {
                    assert_eq!(item.owner == Some(71), block);
                }
            }
            assert_eq!(
                m.hit_events
                    .iter()
                    .any(|e| matches!(e, HitEvent::Blast { .. })),
                !block
            );
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_lures() {
    for (code, available) in [(0x2719, false), (0x274b, false), (0x274b, true)] {
        fixture(|stage, data, mut player, control| {
            let mut m = Mission::new(0, 1);
            m.enemies.semimaru = available.then_some(87);
            m.register_player(&mut player.actor);
            let mut port = Port::default();
            player.actor.inventory.add(code, 1);
            let mut bounces = Vec::new();
            let mut seen = Vec::new();
            let mut end = 0;
            let mut last = 0;
            for tick in 0..160 {
                m.combat.contacts(0);
                port.update(Pad {
                    buttons: if tick == 0 { TRIANGLE } else { 0 },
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
                if item.bounce_count != last {
                    last = item.bounce_count;
                    bounces.push(tick);
                }
                if m.items
                    .visible_rice(stage, &player.actor, &player.model, false)
                    .is_some()
                {
                    seen.push(tick);
                }
            }
            let ayame = i32::from(data.definition.hero == Hero::Ayame);
            if code == 0x2719 {
                assert_eq!(
                    bounces,
                    if ayame == 1 {
                        [56, 73, 83, 88, 91]
                    } else {
                        [56, 73, 82, 89, 92]
                    }
                );
                assert_eq!(seen, (38 - ayame..160).collect::<Vec<_>>());
                let pos = m.items.items[0].body.position;
                assert_eq!(
                    m.items
                        .visible_rice(stage, &player.actor, &player.model, false),
                    Some(pos)
                );
                assert_eq!(m.combat.attack_id, 0);
                assert_eq!(
                    m.items
                        .visible_rice(stage, &player.actor, &player.model, true),
                    None
                );
                player.actor.rotation.y += std::f32::consts::PI;
                assert_eq!(
                    m.items
                        .visible_rice(stage, &player.actor, &player.model, false),
                    None
                );
                m.items.delete_all = true;
                m.tick_items(stage, data, &mut player, &mut || 0);
                assert!(m.combat.targets.is_empty());
            } else if available {
                assert!(bounces.is_empty());
                assert_eq!(end, 54);
                assert_eq!(m.semimaru_frames, 2400);
                assert_ne!(m.enemy_control & 4, 0);
                assert!(
                    m.hit_events
                        .iter()
                        .any(|ev| matches!(ev, HitEvent::Summon { actor: 87, .. }))
                );
            } else {
                assert_eq!(bounces, [83 - ayame, 92 - ayame]);
                assert_eq!(m.semimaru_frames, 0);
                assert_ne!(m.items.items[0].body.flags & 4, 0);
            }
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_incense_firecrackers() {
    for code in [0x2721, 0x2737] {
        fixture(|stage, data, mut player, control| {
            let mut m = Mission::new(0, 1);
            let mut port = Port::default();
            player.actor.inventory.add(code, 1);
            m.register_player(&mut player.actor);
            let mut effects = vec![];
            let mut hit_ticks = vec![];
            let mut scents = vec![];
            let mut sounds = vec![];
            let mut end = 0;
            for tick in 0..800 {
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
                let Some(item) = m.items.items.first() else {
                    end = tick;
                    break;
                };
                for e in &m.hit_events {
                    match e {
                        HitEvent::Effect {
                            kind: kind @ (0x83 | 0x84),
                            ..
                        }
                        | HitEvent::ItemEffect {
                            kind: kind @ 0x82, ..
                        } => effects.push((tick, *kind)),
                        HitEvent::LoopSound { channel: 1, .. } => sounds.push(tick),
                        _ => (),
                    }
                }
                let p = item.body.position;
                if let Some(scent) = m.items.nearest_incense(p + Vec3::Y * 299.) {
                    assert_eq!(scent, p);
                    assert_eq!(m.items.nearest_incense(p + Vec3::Y * 300.), None);
                    scents.push(tick);
                }
                if let Some(o) = m.combat.object(Some(item.id))
                    && let Hit::Cylinder {
                        radius: 60.,
                        height: -80.,
                        ..
                    } = o.strike.hits[0]
                {
                    assert_eq!(o.strike.damage, 7.);
                    assert_eq!(o.strike.flags, 0x22400);
                    hit_ticks.push((tick, o.strike.id));
                }
            }
            let ayame = i32::from(data.definition.hero == Hero::Ayame);
            if code == 0x2721 {
                assert_eq!(effects, [(34, 0x82), (75 + ayame, 0x83)]);
                assert_eq!(end, 257 + ayame);
                assert_eq!(sounds, (34..=255 + ayame).collect::<Vec<_>>());
                // Expiry returns before the phase can clear the last active hit.
                if ayame == 0 {
                    assert_eq!(hit_ticks.pop(), Some((255, 46)));
                }
                assert_eq!(
                    hit_ticks,
                    (78..=254).step_by(4).zip(2..=46).collect::<Vec<_>>()
                );
                assert!(scents.is_empty());
            } else {
                assert_eq!(effects, [(93 + ayame, 0x84)]);
                assert_eq!(scents, (93 + ayame..573 + ayame).collect::<Vec<_>>());
                assert!(sounds.is_empty() && hit_ticks.is_empty());
                assert_eq!(end, 657 + ayame);
            }
            assert_eq!(player.actor.inventory.count(code), 0);
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_hive() {
    fixture(|stage, data, mut player, control| {
        let mut m = Mission::new(0, 1);
        let mut port = Port::default();
        player.actor.inventory.add(0x271c, 2);
        m.register_player(&mut player.actor);
        let mut opened = None;
        let mut swarm = None;
        let mut first = None;
        let mut hits = 0;
        let mut end = None;
        let mut draws = 0;
        let mut sample = None;
        for tick in 0..1600 {
            m.combat.contacts(0);
            m.hit_events.clear();
            port.update(Pad {
                buttons: if matches!(tick, 0 | 155) { TRIANGLE } else { 0 },
                ..Default::default()
            });
            player
                .tick(data, stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            m.tick_items(stage, data, &mut player, &mut || {
                draws += 1;
                0
            });
            if m.items.items.iter().any(|i| i.hive_open()) {
                opened.get_or_insert(tick);
            }
            if let Some(hive) = m.items.swarms.first() {
                if swarm.is_none() {
                    swarm = Some(tick);
                    let p = hive.origin + Vec3::X * 60.;
                    m.combat.targets.push(tenchu_kurenai::combat::Opponent {
                        id: 88,
                        category: 100,
                        position: p,
                        stage_position: p,
                        life: 50.,
                        ..Default::default()
                    });
                    let pose = m.combat.poses.entry(88).or_default();
                    pose.translation = p;
                    pose.height = -160.;
                    pose.body_bottom = 150.;
                }
                assert_eq!(m.items.swarms.len(), 1);
                let mut active = vec![];
                for (i, b) in hive.bees.iter().enumerate() {
                    assert!(b.position.is_finite());
                    if let Some(o) = m.combat.object(Some(b.id))
                        && let Hit::Sphere {
                            center,
                            radius: 10.,
                        } = o.strike.hits[0]
                    {
                        assert_eq!(center, b.position);
                        assert_eq!(o.strike.flags, 0x22413);
                        assert_eq!(o.strike.damage, 10.);
                        active.push(i);
                    }
                }
                if !active.is_empty() {
                    assert_eq!(hive.target, Some(88));
                    assert_eq!(active, [(hits + 2) % 4]);
                    if first.is_none() {
                        first = Some(tick);
                    }
                    if hits == 18 {
                        sample = Some((
                            hive.bees[0].position - hive.origin,
                            hive.bees[3].position - hive.origin,
                        ));
                    }
                    hits += 1;
                }
            } else if swarm.is_some() {
                end = Some(tick);
                break;
            }
        }
        let ready = if data.definition.hero == Hero::Ayame {
            93
        } else {
            95
        };
        assert_eq!(opened, Some(ready));
        assert_eq!(swarm, Some(ready + 10));
        assert_eq!(first, Some(ready + 15));
        assert_eq!(hits, 1199);
        assert_eq!(end, Some(ready + 1301));
        assert_eq!(draws, 216);
        let (a, b) = sample.unwrap();
        assert!((a - Vec3::new(93.278564, 7.027954, -47.39795)).length() < 0.002);
        assert!((b - Vec3::new(101.01538, 7.027954, -64.7749)).length() < 0.002);
        assert_eq!(m.items.items.len(), 1);
        assert_ne!(m.items.items[0].body.flags & 4, 0);
        assert_eq!(m.combat.attack_id, 5);
        assert!(m.combat.targets.iter().all(|o| o.category != 0x271e));
    });
}
