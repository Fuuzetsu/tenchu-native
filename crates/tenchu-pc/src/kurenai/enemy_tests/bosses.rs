use super::*;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_attacks() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    type Case = (u8, i32, i32, &'static [(i32, i32)]);
    let cases: &[Case] = &[
        (2, 0x34, 0, &[(1, 94), (64, 0)]),
        (2, 0x35, 0, &[(1, 88), (72, 0)]),
        (2, 0x36, 0, &[(1, 90), (80, 0)]),
        (2, 0x37, 0, &[(1, 89), (72, 0)]),
        (2, 0x38, 0, &[(1, 93), (80, 87), (129, 0)]),
        (3, 0x35, 0, &[(1, 87), (130, 0)]),
        (3, 0x36, 0, &[(1, 88), (87, 0)]),
        (3, 0x37, 0, &[(1, 93), (106, 0)]),
        (4, 0x40, 0, &[(1, 85), (60, 0)]),
        (5, 0x36, 0, &[(1, 90), (12, 91), (103, 92), (142, 0)]),
        (5, 0x39, 0, &[(1, 93), (102, 0)]),
        (6, 0x1e, 0, &[(1, 160), (88, 0)]),
        (6, 0x36, 0, &[(1, 90), (18, 91), (77, 92), (100, 0)]),
        (6, 0x37, 0, &[(1, 89), (144, 0)]),
        (6, 0x38, 0, &[(1, 105), (89, 0)]),
        (6, 0x39, 0, &[(1, 93), (144, 0)]),
        (7, 0x34, 0, &[(1, 94), (80, 0)]),
        (8, 0x35, 0, &[(1, 93), (80, 0)]),
        (8, 0x36, 0, &[(1, 89), (69, 0)]),
        (9, 0x33, 0, &[(1, 84), (184, 85), (265, 86), (389, 0)]),
        (9, 0x33, 185, &[(1, 84), (184, 85), (186, 87), (274, 0)]),
        (9, 0x35, 0, &[(1, 88), (104, 89), (135, 90), (236, 0)]),
        (9, 0x59, 0, &[(1, 88), (104, 89), (135, 90), (236, 0)]),
        (10, 0x35, 0, &[(1, 93), (105, 0)]),
        (10, 0x35, 10, &[(1, 93), (45, 89), (243, 0)]),
        (10, 0x36, 0, &[(1, 90), (14, 91), (103, 92), (220, 0)]),
        (12, 0x35, 0, &[(1, 93), (98, 86), (169, 0)]),
        (12, 0x36, 0, &[(1, 87), (402, 0)]),
        (12, 0x37, 0, &[(1, 92), (159, 0)]),
        (12, 0x38, 0, &[(1, 85), (190, 0)]),
    ];
    for &(id, action, contact, expected) in cases {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, id, action, 250.);
        let mut trace = vec![];
        m.enemy_control = 1;
        for tick in 1..=480 {
            let a = &mut roster.get_mut(1).unwrap().unit;
            if tick == contact {
                p.actor.action_flags = 0x400;
                p.actor.update_contact(&mut m.combat, true);
                a.actor.strike.hit_object = Some(p.actor.id);
                a.actor.update_contact(&mut m.combat, false);
            }
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            if trace.last().is_none_or(|&(_, motion)| motion != c.motion) {
                trace.push((tick, c.motion));
            }
            if c.action != action {
                break;
            }
        }
        let c = &roster.get(1).unwrap().unit.actor;
        assert_eq!(c.action, 1);
        assert_eq!(trace, expected, "boss {id} action {action:#x}");
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_area_attacks() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    use tenchu_kurenai::{
        combat::Hit,
        input::{Pad, Port},
        particles::Task,
        player::View,
        projection::Projection,
    };
    for (id, action, axis) in [
        (5, 0x35, 127),
        (5, 0x35, 254),
        (5, 0x35, 0),
        (12, 0x37, 127),
    ] {
        let escapes = axis == 0;
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, id, action, 250.);
        let view = Projection::player(
            View {
                eye: p.actor.position + glam::Vec3::new(0., -150., -300.),
                target: p.actor.position,
                ..Default::default()
            },
            640.,
        );
        m.enemy_control = 1;
        let mut port = Port::default();
        let mut origin = None;
        let stop = if escapes { 120 } else { 269 };
        let last = if id == 5 { stop + 120 } else { 270 };
        for tick in 0..=last {
            m.combat.contacts(0);
            m.hit_events.clear();
            let mut pad = Pad::default();
            if (31..64).contains(&tick) {
                pad.left = [axis, 127];
            }
            port.update(pad);
            p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
                .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            m.tick_area_hits(&p.actor, false);
            let hit = m.combat.targets.iter().find(|o| o.category == 0x278b);
            if tick == 59 && id == 5 {
                let distance = p.actor.position.distance(hit.unwrap().position);
                assert_eq!(distance > 65. + p.actor.radius, escapes);
            }
            let active = if id == 12 {
                69..74
            } else if escapes {
                30..120
            } else {
                30..60
            };
            assert_eq!(
                hit.is_some(),
                active.contains(&tick),
                "boss {id} tick {tick} axis {axis}"
            );
            if let Some(hit) = hit {
                assert_eq!(hit.position, *origin.get_or_insert(hit.position));
                assert_eq!(hit.strike.hits[0] != Hit::None, tick >= 59);
                assert_eq!(hit.owner, Some(roster.get(1).unwrap().unit.actor.id));
            }
            if id == 12 {
                assert_eq!(p.actor.action == 0x31, (70..189).contains(&tick));
            } else if escapes {
                assert_ne!(p.actor.action, 0x27);
                assert_eq!(m.particles.paralysis, if tick >= 120 { 2 } else { 0 });
            } else {
                assert_eq!(p.actor.action == 0x27, (60..269).contains(&tick));
                assert_eq!(
                    m.particles.paralysis,
                    match tick {
                        60 => 1,
                        269.. => 2,
                        _ => 0,
                    }
                );
            }
            if id == 5 {
                let mut draws = 0;
                m.tick_particles(&stage, &data, view, &mut || {
                    draws += 1;
                    32767
                });
                let layer = |kind| {
                    m.particles.tasks.iter().find_map(|task| match task {
                        Task::Animation(a) if a.kind == kind => Some(a.as_ref()),
                        _ => None,
                    })
                };
                assert_eq!(layer(90).is_some(), (30..stop + 60).contains(&tick));
                assert_eq!(layer(91).is_some(), (30..stop + 120).contains(&tick));
                assert_eq!(
                    layer(92).is_some(),
                    !escapes && (60..stop + 120).contains(&tick)
                );
                if tick == 31 {
                    assert_eq!(draws, 696);
                    let hand = roster.get(1).unwrap().unit.model.bone_position(19);
                    for kind in [86, 87, 88] {
                        assert_eq!(layer(kind).unwrap().position, hand);
                    }
                }
                if !escapes && tick == 61 {
                    assert_eq!(layer(92).unwrap().particles.len(), 16);
                }
                if !escapes && tick == 62 {
                    let ring = layer(92).unwrap();
                    for p in ring.particles.iter().filter(|p| p.life > 1) {
                        let radius = (p.position - ring.position).with_y(0.).length();
                        assert!((radius - p.size.z).abs() < 0.001);
                    }
                }
            }
            assert_eq!(p.actor.life, 100.);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_body_spark() {
    use tenchu_kurenai::{particles::Task, save::Save};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let save = Save::default();
    let mut mission = Mission::new(28, 1);
    mission.mode = GameMode::BossPractice;
    let mut world = save
        .loadout(Hero::Ayame)
        .load_world(&assets, 0, mission, &save)
        .unwrap();
    let mut first = None;
    let mut moved = false;
    for tick in 0..24 {
        world
            .tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap();
        let spark = world
            .mission
            .particles
            .tasks
            .iter()
            .find_map(|task| match task {
                Task::Animation(a) if a.kind == 237 => Some(a),
                _ => None,
            });
        assert_eq!(spark.is_some(), (3..22).contains(&tick));
        if (4..=20).contains(&tick) {
            let spark = spark.unwrap();
            let boss = &mut world.roster.get_mut(0).unwrap().unit;
            assert_eq!(spark.particles.len(), 16);
            let initial = *first.get_or_insert(spark.position);
            if tick == 4 {
                assert_eq!(initial, boss.model.bone_position(18));
            }
            moved |= spark.position != initial;
            if tick == 20 {
                boss.actor.action_flags2 |= 0x800000000;
            }
        }
    }
    assert!(moved);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_defense() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (id, action) in [(2, 0x40), (2, 0x41), (6, 0x3e), (6, 0x3f), (6, 0x40)] {
        for mode in 0..=i16::from(id == 6) {
            let (mut p, mut m, mut roster) =
                attacking_guard(&assets, &stage, &mut data, id, action, 350.);
            m.enemy_control = 1;
            roster.get_mut(1).unwrap().unit.actor.communication_move = mode;
            let mut trace = vec![];
            let mut guarded = 0;
            for tick in 1..=400 {
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                let c = &roster.get(1).unwrap().unit.actor;
                if trace.last().is_none_or(|&(_, motion)| motion != c.motion) {
                    trace.push((tick, c.motion));
                }
                guarded += i32::from(c.action_flags & 0x4000000000000 != 0 && c.motion == 0x12);
                if c.action != action {
                    break;
                }
            }
            let c = &roster.get(1).unwrap().unit.actor;
            if id == 2 {
                assert_eq!((guarded, c.action), (30, 1));
                if action == 0x40 {
                    assert_eq!(trace, [(1, 18), (31, 91), (60, 0)]);
                } else {
                    assert_eq!(trace, [(1, 92), (16, 18), (46, 91), (75, 0)]);
                }
            } else {
                let motion = 0x102 + action - 0x3e;
                if mode == 0 {
                    assert_eq!(trace, [(1, motion)]);
                    assert_eq!(c.action, 8);
                } else {
                    assert_eq!(trace, [(1, motion), (37, 0)]);
                    assert_eq!(c.action, 1);
                }
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_chains() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    type Chain = (u8, i32, i32, i32, &'static [i32]);
    let cases: &[Chain] = &[
        (2, 0, 15, 1, &[84, 85, 104, 90, 0]),
        (2, 4, 4, 1, &[84, 0]),
        (2, 5, 15, 1, &[84, 85, 86, 104, 84, 103, 102, 89, 0]),
        (2, 6, 20, 1, &[84, 85, 86, 103, 84, 85, 86, 90, 0]),
        (5, 0, 19, 1, &[84, 85, 86, 89, 0]),
        (5, 2, 26, 1, &[84, 85, 86, 85, 103, 84, 86, 103, 0]),
        (5, 6, 29, 0x35, &[84, 85, 86, 85, 104, 84, 86, 88]),
        (5, 9, 29, 1, &[84, 85, 86, 103, 84, 86, 88, 87, 0]),
    ];
    for &(id, seed, expected_draws, exit, motions) in cases {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, id, 0x33, 250.);
        let mut trace = vec![];
        m.random.add_seed(seed);
        let mut draws = 0;
        for tick in 1..=780 {
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || {
                    draws += 1;
                    0
                })
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            if trace.last().is_none_or(|&(_, motion)| motion != c.motion) {
                trace.push((tick, c.motion));
            }
            if c.action != 0x33 {
                break;
            }
        }
        let c = &roster.get(1).unwrap().unit.actor;
        assert_eq!(
            (draws, c.action),
            (expected_draws, exit),
            "boss {id} seed {seed}"
        );
        assert!(
            trace
                .iter()
                .map(|&(_, motion)| motion)
                .eq(motions.iter().copied()),
            "boss {id} seed {seed} {trace:?}"
        );
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bowgun_warnings() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (mode, seed, message, yaw, exit) in [
        (5, 0, 0, 0., 1),
        (5, 3, 0, 0., 1),
        (5, 11, 0, 0., 0x34),
        (5, 0, 3, 0., 0x3e),
        (5, 0, 1, 3.1, 0x40),
        (5, 0, 1, -3.1, 0x3f),
        (46, 0, 0, 0., 0x37),
        (46, 4, 0, 0., 0x38),
        (46, 10, 0, 0., 0x35),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 6, 0x33, 200.);
        roster.get_mut(1).unwrap().unit.actor.guard.mode = mode;
        m.random.add_seed(seed);
        if message != 0 {
            m.master.communication_sender = Some(p.actor.id);
            m.master.communication = message;
            p.actor.rotation.y = yaw;
            p.actor.update_contact(&mut m.combat, true);
        }
        let mut trace = vec![];
        let mut signals = vec![];
        let mut draws = 0;
        for tick in 1..=780 {
            m.hit_events.clear();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || {
                    draws += 1;
                    0
                })
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            if trace.last().is_none_or(|&(_, motion)| motion != c.motion) {
                trace.push((tick, c.motion));
            }
            for ev in &m.hit_events {
                if let tenchu_kurenai::mission::HitEvent::Communication { kind, frames, .. } = ev {
                    signals.push((tick, *kind, *frames));
                }
            }
            if c.action != 0x33 {
                break;
            }
        }
        let c = &roster.get(1).unwrap().unit.actor;
        assert_eq!(c.action, exit, "mode {mode} seed {seed}");
        if message != 0 {
            assert!(signals.is_empty());
            assert_eq!(c.communication_move, i16::from(message == 3));
        } else if mode == 5 && seed == 3 {
            assert_eq!(signals, [(21, 11, 40), (104, 11, 40), (133, 12, 10)]);
            assert_eq!(draws, 16);
        } else if mode == 5 && seed == 11 {
            assert_eq!(signals, [(21, 11, 40)]);
            assert_eq!(draws, 10);
        } else if mode == 5 {
            assert_eq!(signals, [(21, 11, 40), (50, 12, 10)]);
        } else if seed == 10 {
            assert_eq!(draws, 21);
            assert_eq!(
                trace,
                [
                    (1, 84),
                    (16, 85),
                    (40, 86),
                    (61, 103),
                    (93, 84),
                    (110, 85),
                    (134, 86),
                    (155, 103),
                    (187, 84),
                    (204, 85)
                ]
            );
        }
    }
    let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 6, 0x33, 200.);
    roster.get_mut(1).unwrap().unit.actor.guard.mode = 46;
    p.actor.action_flags |= 0x10;
    roster
        .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
        .unwrap();
    assert_eq!(roster.get(1).unwrap().unit.actor.action, 0x37);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_rival_attacks() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    for id in [8, 11, 13, 14] {
        let mut data =
            Resources::load(&assets, if id == 8 { Hero::Ayame } else { Hero::Rin }).unwrap();
        for (action, stock) in [
            (0x33, false),
            (0x35, false),
            (0x40, false),
            (0x41, false),
            (0x40, true),
        ] {
            if id == 8 && action != 0x33 {
                continue;
            }
            let (mut p, mut m, mut roster) =
                attacking_guard(&assets, &stage, &mut data, id, action, 350.);
            let requested = if id == 13 { 0x2742 } else { 0x274d };
            let inventory = &mut roster.get_mut(1).unwrap().unit.actor.inventory;
            if stock {
                assert!(inventory.add(requested, 2));
            }
            let before = (inventory.count(requested), inventory.count(0x276b));
            let mut trace = vec![];
            let mut count = 0;
            for tick in 1..=300 {
                m.hit_events.clear();
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                    .unwrap();
                let a = &roster.get(1).unwrap().unit;
                if trace
                    .last()
                    .is_none_or(|&(_, motion)| motion != a.actor.motion)
                {
                    trace.push((tick, a.actor.motion));
                }
                count = count.max(m.items.items.len());
                if a.actor.action == 1 {
                    break;
                }
            }
            let a = &roster.get(1).unwrap().unit;
            assert_eq!(a.actor.action, 1);
            let after = (
                a.actor.inventory.count(requested),
                a.actor.inventory.count(0x276b),
            );
            match action {
                0x33 if id == 8 => assert_eq!(trace, [(1, 84), (18, 85), (44, 86), (109, 0)]),
                0x33 => assert_eq!(trace, [(1, 84), (21, 85), (38, 86), (105, 0)]),
                0x35 => {
                    assert_eq!(before, after);
                    assert_eq!((a.item.code, count), (0x2742, 9));
                }
                _ if stock => {
                    assert_eq!(after, (before.0 - 1, before.1));
                    assert_eq!(a.item.code, requested);
                }
                _ => {
                    assert_eq!(after, (before.0, before.1 - 1));
                    assert_eq!((a.item.code, count), (0x2713, 1));
                    assert_eq!(trace, [(1, 112), (38, 120), (62, 121), (95, 0)]);
                }
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_explosive_kunai() {
    use tenchu_kurenai::mission::HitEvent;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 6, 0x35, 350.);
    p.tick(
        &data,
        &stage,
        &Default::default(),
        Default::default(),
        &mut m,
        &mut || 0,
    )
    .unwrap();
    roster.get_mut(1).unwrap().unit.actor.target = Some(p.actor.id);
    let mut blasts = vec![];
    let mut changes = vec![];
    for tick in 1..=130 {
        m.hit_events.clear();
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
            .unwrap();
        let a = &roster.get(1).unwrap().unit.actor;
        let items: Vec<_> = m
            .combat
            .targets
            .iter()
            .filter(|o| o.category == 0x276a)
            .collect();
        for event in &m.hit_events {
            if matches!(event, HitEvent::Effect { kind: 0x73, .. }) {
                blasts.push(tick);
            }
        }
        if changes.last().is_none_or(|&(_, motion)| motion != a.motion) {
            changes.push((tick, a.motion));
        }
        match tick {
            27 => assert_eq!(m.items.items.len(), 6),
            33 => assert!(items.is_empty()),
            34 => {
                assert_eq!(items.len(), 5);
                assert!(items.iter().all(|o| o.strike.id == items[0].strike.id
                    && o.strike.flags == 0x4026051
                    && o.velocity.y > 15.));
                assert!(
                    items
                        .windows(2)
                        .all(|pair| pair[0].velocity.x < pair[1].velocity.x)
                );
            }
            79 => assert_eq!(items.len(), 4),
            82 => assert!(m.items.items.is_empty()),
            _ => (),
        }
        if a.action == 1 {
            break;
        }
    }
    assert_eq!(changes, [(1, 74), (23, 82), (70, 73), (91, 0)]);
    assert_eq!(blasts, [55, 57, 57, 57, 57]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bs02_bursts() {
    use tenchu_kurenai::mission::HitEvent;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (action, distance) in [
        (0x33, 200.),
        (0x33, 201.),
        (0x41, 180.),
        (0x35, 350.),
        (0x36, 350.),
        (0x37, 350.),
        (0x38, 350.),
        (0x39, 350.),
        (0x3a, 350.),
        (0x3b, 350.),
    ] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, 4, action, distance);
        p.tick(
            &data,
            &stage,
            &Default::default(),
            Default::default(),
            &mut m,
            &mut || 0,
        )
        .unwrap();
        roster.get_mut(1).unwrap().unit.actor.target = Some(p.actor.id);
        let mut shots = vec![];
        let mut changes = vec![];
        let mut spread = vec![];
        for tick in 1..=400 {
            m.hit_events.clear();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                .unwrap();
            let a = &roster.get(1).unwrap().unit.actor;
            for event in &m.hit_events {
                if let HitEvent::ItemEffect { item, kind } = *event {
                    let o = m.combat.targets.iter().find(|o| o.id == item).unwrap();
                    if kind == 0x9e {
                        shots.push((tick, o.strike.id, o.velocity));
                    }
                    if kind == 0x67 {
                        spread.push((tick, o.strike.id));
                    }
                }
            }
            if changes.last().is_none_or(|&(_, motion)| motion != a.motion) {
                changes.push((tick, a.motion));
            }
            if a.action == 1 {
                break;
            }
        }
        match action {
            0x33 if distance == 200. => assert_eq!(changes, [(1, 85), (60, 0)]),
            0x33 | 0x41 => assert_eq!(changes, [(1, 84), (18, 85), (77, 0)]),
            0x35 => {
                assert_eq!(changes, [(1, 93), (54, 88), (89, 91), (134, 0)]);
                assert_eq!(
                    shots
                        .iter()
                        .map(|&(tick, id, _)| (tick, id))
                        .collect::<Vec<_>>(),
                    [(63, 2), (70, 4), (77, 6)]
                );
                assert!(shots.iter().all(|(_, _, v)| v.z < -23.9));
            }
            0x36 | 0x3a => {
                assert_eq!(changes, [(1, 90), (286, 0)]);
                assert_eq!(shots.len(), 20);
                assert!(shots[0].2.x < -19.);
            }
            0x37 | 0x39 => {
                assert_eq!(changes, [(1, 89), (150, 0)]);
                assert_eq!(shots.len(), 11);
                assert!(shots[0].2.y > 14.);
            }
            _ => {
                assert_eq!(changes, [(1, 92), (106, 0)]);
                assert_eq!(spread, [(45, 1); 8]);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bowgun() {
    use tenchu_kurenai::mission::HitEvent;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (action, life) in [
        (0x35, 1.),
        (0x35, 2.),
        (0x36, 2.),
        (0x37, 1.),
        (0x38, 2.),
        (0x3a, 1.),
        (0x3a, 2.),
    ] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, 7, action, 350.);
        p.tick(
            &data,
            &stage,
            &Default::default(),
            Default::default(),
            &mut m,
            &mut || 0,
        )
        .unwrap();
        roster.get_mut(1).unwrap().unit.actor.target = Some(p.actor.id);
        let partner = &mut roster.get_mut(0).unwrap().unit.actor;
        partner.definition = 6;
        partner.life = life;
        let mut shots = vec![];
        let mut changes = vec![];
        let mut signals = vec![];
        let mut idle = None;
        for tick in 1..=400 {
            m.hit_events.clear();
            if idle.is_none() {
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
            }
            m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                .unwrap();
            let a = &roster.get(1).unwrap().unit.actor;
            for event in &m.hit_events {
                if let HitEvent::ItemEffect { item, kind: 0xa9 } = *event {
                    let o = m.combat.targets.iter().find(|o| o.id == item).unwrap();
                    shots.push((tick, o.strike.id, o.strike.flags, o.velocity, o.position));
                }
                if let HitEvent::Communication { kind, frames, .. } = *event {
                    signals.push((tick, kind, frames));
                }
            }
            if changes.last().is_none_or(|&(_, motion)| motion != a.motion) {
                changes.push((tick, a.motion));
            }
            if a.action == 1 && idle.is_none() {
                idle = Some(tick);
            }
            if idle.is_some() && m.items.items.is_empty() {
                break;
            }
        }
        assert!(idle.is_some() && m.items.items.is_empty());
        let times: Vec<_> = shots.iter().map(|s| s.0).collect();
        match action {
            0x35 => {
                assert_eq!(times, [60, 75, 90]);
                assert_eq!(signals, [(1, 1, 30)]);
                let expected = if life == 1. { 0x406000b } else { 0x402000b };
                assert!(
                    shots
                        .iter()
                        .all(|s| s.2 == expected && s.3 == glam::Vec3::NEG_Z * 20.)
                );
            }
            0x36 => {
                assert_eq!(times, [64; 8]);
                assert!(shots.iter().all(|s| s.1 == shots[0].1 && s.2 == 0x402000b));
                assert!(shots.windows(2).all(|pair| pair[0].3.x < pair[1].3.x));
            }
            0x37 => {
                assert_eq!(times, [60, 75, 90, 105, 120]);
                assert!(shots.iter().all(|s| s.3.y > 3.));
            }
            0x38 => {
                assert_eq!(idle, Some(76));
                assert_eq!(signals, [(85, 6, 20)]);
                assert_eq!(times, [25, 87, 88, 89, 90]);
                assert_eq!(shots[0].3.y, -20.);
                assert!(shots[1..].iter().all(|s| s.2 == 0x402800b
                    && s.3.y == 20.
                    && s.4.y == p.actor.stage_position.y - 900.));
                assert_eq!(shots[1].4 - shots[2].4, glam::Vec3::Z * 120.);
                assert_eq!(shots[3].4 - shots[4].4, glam::Vec3::X * 120.);
            }
            _ if life == 1. => {
                assert_eq!(changes[1], (34, 84));
                assert_eq!(times, [93, 108, 123]);
            }
            _ => {
                assert_eq!(changes[1], (34, 87));
                assert_eq!(times, [97; 8]);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_shared_enemy_actions() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (id, action) in [(15, 0x5d), (15, 0x5c), (15, 0x5f), (15, 0x60), (24, 0x18)] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, id, action, 250.);
        m.enemy_control = 1;
        let c = &mut roster.get_mut(1).unwrap().unit.actor;
        c.action_flags |= if action == 0x18 { 4 } else { 0x20000000 };
        let mut trace = vec![];
        for tick in 1..=120 {
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            let s = (c.action, c.motion);
            if trace.last().is_none_or(|&(_, old)| old != s) {
                trace.push((tick, s));
            }
            if c.action == 1 || c.action == 0x5b && c.step == 2 {
                break;
            }
        }
        let expected: &[_] = match action {
            0x5d => &[(1, (action, 206)), (53, (0x5b, 206)), (54, (0x5b, 197))],
            0x5c => &[(1, (action, 196)), (2, (0x5b, 196)), (3, (0x5b, 197))],
            0x5f => &[
                (1, (action, 201)),
                (30, (action, 202)),
                (87, (action, 77)),
                (120, (1, 0)),
            ],
            0x60 => &[(1, (action, 202)), (58, (action, 77)), (91, (1, 0))],
            _ => &[
                (1, (action, 80)),
                (38, (action, 81)),
                (82, (action, 73)),
                (99, (1, 0)),
            ],
        };
        assert_eq!(trace, expected);
    }
}
