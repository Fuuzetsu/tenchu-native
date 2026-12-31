use super::*;
use tenchu_kurenai::{
    enemy::Roster,
    mission::{GameMode, Mission},
    player::{Player, Resources},
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_creation() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let layout = assets.enemy_layout(0, 2).unwrap();
    data.load_enemies(&assets, &layout).unwrap();
    let mut m = Mission::new(0, 0);
    let mut p = Player::new(&data, stage.start).unwrap();
    m.register_player(&mut p.actor);
    let mut calls = 0;
    let mut roster = Roster::make(layout, &mut m, &mut || {
        calls += 1;
        u16::MAX
    })
    .unwrap();
    assert_eq!((calls, m.enemies.alive), (19, 19));
    roster
        .initialize(&data, &stage, &mut m, |model| model != 16, &mut || 0)
        .unwrap();
    assert_eq!(m.enemies.alive, 12);
    assert!(m.combat.targets.is_empty());
    assert_eq!(roster.add(9, &mut m, &mut || 0).unwrap(), Some(3));
    roster
        .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
        .unwrap();
    assert_eq!(m.combat.targets.len(), 11);
    assert_eq!(
        m.combat.targets[0].id,
        roster.get(18).unwrap().unit.actor.id
    );
    assert!(roster.get(0).is_none());
    roster
        .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
        .unwrap();
    assert_eq!(m.combat.targets.len(), 13);
    assert_eq!(m.combat.poses.len(), 13);
    assert_eq!(m.score.enemies, 12);
    let boss = &roster.get(0).unwrap().unit;
    assert_eq!(boss.actor.status_delay, 49);
    assert_eq!(boss.actor.life, 100.0);
    assert_eq!(boss.weapons.restore, 1);
    for model in [&boss.model, &roster.get(3).unwrap().unit.model] {
        let [eyes, mouth, ..] = model.shapes;
        assert_eq!((eyes.animation, mouth.animation), (0, 2));
        assert_eq!((eyes.flags, mouth.flags), (5, 5));
    }
    let secret = boss.actor.inventory.active()[0];
    assert_eq!((secret.item, secret.count), (10091, 0));
    let guard = roster.get(3).unwrap();
    assert_eq!(guard.state.placement, 9);
    let c = &guard.unit.actor;
    assert_eq!(c.target, Some(p.actor.id));
    assert_eq!(m.combat.targets[11].id, c.id);
    assert_eq!(guard.unit.weapons.flags, 1);
    assert_eq!(
        (c.motion, c.action, c.life, c.inventory.active()[0].item),
        (8, 5, 35.0, 10063)
    );
    assert_eq!(c.inventory.active()[1].count, 4);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_population() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    let mut total = 0;
    let mut dead = 0;
    let mut falling = 0;
    for episode in (0..=17).chain(20..=39) {
        let stage = assets.stage(episode).unwrap();
        for pattern in 0..if episode < 18 { 3 } else { 1 } {
            let layout = assets.enemy_layout(episode, pattern).unwrap();
            data.load_enemies(&assets, &layout).unwrap();
            let mut m = Mission::new(i16::from(episode), 2);
            if episode >= 34 {
                m.mode = GameMode::Survival;
            }
            let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
            for i in roster.layout.initial..roster.layout.placements.len() {
                roster.add(i, &mut m, &mut || 0).unwrap();
            }
            for _ in 0..2 {
                roster
                    .initialize(&data, &stage, &mut m, |_| true, &mut || 1)
                    .unwrap();
            }
            assert_eq!(m.combat.targets.len(), m.enemies.alive as usize);
            for i in 0..roster.slot_count() {
                let Some(e) = roster.get(i) else {
                    continue;
                };
                let c = &e.unit.actor;
                total += 1;
                if c.guard.mode == 53 {
                    assert_eq!((c.life, c.action), (0.0, 0x21));
                    assert!(c.maximum_life > 0.0);
                    dead += 1;
                }
                if episode >= 34 {
                    assert_eq!(c.action == 0x19, i >= roster.layout.initial);
                    if c.action == 0x19 {
                        falling += 1;
                    }
                    if c.definition == 15 {
                        assert_eq!(c.life, 17.5);
                    }
                }
                if c.guard.mode == 45 {
                    assert!(e.state.ignore_rice && m.enemy_control & 0x40 != 0);
                }
                assert!(m.combat.poses[&c.id].bones.iter().all(|b| b.is_finite()));
            }
        }
    }
    assert_eq!((total, dead, falling), (1067, 2, 126));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_activity_and_alert() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let layout = assets.enemy_layout(0, 0).unwrap();
    data.load_enemies(&assets, &layout).unwrap();
    let mut m = Mission::new(0, 1);
    let mut p = Player::new(&data, stage.start).unwrap();
    m.register_player(&mut p.actor);
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    for _ in 0..2 {
        roster
            .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
            .unwrap();
    }
    let e = roster.get_mut(1).unwrap();
    let id = e.unit.actor.id;
    stage.object_visibility.fill(u32::MAX);
    assert!(e.begin_tick(&data, &stage, &mut m, &p.actor));
    stage.object_visibility.fill(0);
    for _ in 0..10 {
        assert!(e.begin_tick(&data, &stage, &mut m, &p.actor));
    }
    assert!(!e.begin_tick(&data, &stage, &mut m, &p.actor));
    assert!(m.combat.object(Some(id)).is_none());
    assert!(!m.combat.poses.contains_key(&id));
    stage.object_visibility.fill(u32::MAX);
    assert!(e.begin_tick(&data, &stage, &mut m, &p.actor));
    assert_eq!(m.combat.targets.last().unwrap().id, id);
    assert!(m.combat.poses.contains_key(&id));
    e.state.sleep = true;
    assert!(!e.begin_tick(&data, &stage, &mut m, &p.actor));
    e.state.sleep = false;
    assert!(e.begin_tick(&data, &stage, &mut m, &p.actor));
    for _ in 0..2 {
        m.alert(&data, &mut e.unit.actor, 17, 3).unwrap();
    }
    assert_eq!(m.score.detections, 1);
    assert_eq!(m.master.frames, 600);
    roster.tick_master(&data, &mut m, &p.actor, None).unwrap();
    assert_eq!(
        (m.master.grace, m.master.previous, m.pending_precaution),
        (14, 17, 1)
    );
    m.pending_precaution = 12;
    roster.tick_master(&data, &mut m, &p.actor, None).unwrap();
    assert_eq!(
        (m.master.precaution, m.master.frames, m.master.level),
        (12, 960, 5)
    );
    p.actor.status = 0x38;
    roster.tick_master(&data, &mut m, &p.actor, None).unwrap();
    assert_eq!((m.master.precaution, m.master.frames), (12, 959));
    p.actor.status = 0x20;
    roster.tick_master(&data, &mut m, &p.actor, None).unwrap();
    assert_eq!((m.master.precaution, m.master.status), (1, 2));
    m.alert(&data, &mut roster.get_mut(1).unwrap().unit.actor, 17, 0)
        .unwrap();
    assert_eq!(m.score.detections, 2);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_snare_pair() {
    use glam::Vec3;
    use tenchu_kurenai::{
        combat::Hit,
        input::{Pad, Port, TRIANGLE},
        player::Control,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    for (alert, interrupt) in [(false, false), (true, false), (true, true)] {
        let mut layout = assets.enemy_layout(0, 0).unwrap();
        layout.initial = 1;
        layout.placements.remove(0);
        layout.placements.truncate(1);
        layout.placements[0].position = [2620., -1508., -7773., 1.];
        data.load_enemies(&assets, &layout).unwrap();
        let mut m = Mission::new(0, 1);
        let mut p = Player::new(&data, stage.start).unwrap();
        m.register_player(&mut p.actor);
        p.actor.inventory.add(0x2748, 1);
        let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
        for _ in 0..2 {
            roster
                .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
                .unwrap();
        }
        let e = roster.get_mut(0).unwrap();
        if alert {
            e.unit.actor.flags |= 0x8000;
        }
        let mut port = Port::default();
        let mut control = Control::default();
        control.view.eye = p.actor.position - Vec3::Y * 100.;
        control.view.target = control.view.eye + Vec3::new(-60., -4., -80.);
        let mut finished = None;
        let mut impact = None;
        for tick in 0..720 {
            m.combat.contacts(0);
            m.hit_events.clear();
            port.update(Pad {
                buttons: if tick < 48 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            if interrupt && tick == 120 {
                p.actor.change_action(1);
            }
            p.tick(&data, &stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            if tick >= 65 {
                roster
                    .tick_enemy(0, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                let e = roster.get(0).unwrap();
                let c = &e.unit.actor;
                if c.life != 35.0 {
                    impact.get_or_insert(tick);
                }
                if tick == 66 {
                    assert_eq!((p.actor.motion, c.motion), (227, 228));
                    assert_eq!(c.flags & 0x400, 0);
                    let cord = e.unit.cord.as_ref().unwrap();
                    assert_eq!(cord.points().count(), 16);
                    assert_eq!(cord.segment, Vec3::NEG_Y * 20.);
                    assert_eq!(p.cord.as_ref().unwrap().count, 16);
                }
                if tick == 120 && interrupt {
                    assert_eq!((c.step, c.motion), (10, 229));
                    assert!(p.cord.is_none());
                }
                if tick == 413 {
                    assert!(p.cord.is_none());
                    assert_eq!(e.unit.cord.as_ref().unwrap().points().count(), 15);
                }
                if c.action != 0x47 {
                    finished = Some((tick, c.action, c.life));
                    assert!(e.unit.cord.is_none());
                    break;
                }
            }
            m.tick_items(&stage, &data, &mut p, &mut || 0);
            if tick == 64 {
                let item = &m.items.items[0];
                let o = m
                    .combat
                    .object_mut(Some(roster.get(0).unwrap().unit.actor.id))
                    .unwrap();
                o.position = item.body.position;
                o.body = Hit::Sphere {
                    center: o.position,
                    radius: 10.,
                };
            }
        }
        assert_eq!(impact, (!interrupt).then_some(345));
        assert_eq!(
            finished,
            Some(if interrupt {
                (197, 1, 35.0)
            } else if alert {
                (536, 1, 21.0)
            } else {
                (475, 33, 0.0)
            })
        );
        assert_eq!(m.score.stealth_types[7], i16::from(!alert));
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_sight() {
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let mut layout = assets.enemy_layout(0, 0).unwrap();
    layout.initial = 2;
    let mut p = Player::new(&data, stage.start).unwrap();
    let mut m = Mission::new(0, 1);
    m.register_player(&mut p.actor);
    layout.placements[1].position = (p.actor.position + Vec3::Z * 200.).extend(1.).to_array();
    layout.placements[1].yaw_degrees = 0;
    data.load_enemies(&assets, &layout).unwrap();
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    for _ in 0..2 {
        roster
            .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
            .unwrap();
    }
    let mut group = assets.enemy_layout(0, 0).unwrap();
    group.initial = 3;
    group.placements[2].position = (p.actor.position + Vec3::Z * 100.).extend(1.).to_array();
    let mut separate = Mission::new(0, 1);
    let mut others = Roster::make(group, &mut separate, &mut || 0).unwrap();
    for _ in 0..2 {
        others
            .initialize(&data, &stage, &mut separate, |_| true, &mut || 0)
            .unwrap();
    }
    let e = roster.get_mut(1).unwrap();
    use tenchu_kurenai::enemy::SightStance;
    let preview = |stance| e.sight(&data, &m, &p, stance).unwrap();
    let stand = preview(SightStance::Stand);
    let sneak = preview(SightStance::Sneak);
    assert!(stand.range > 0. && stand.horizontal < std::f32::consts::PI);
    assert_eq!(sneak.range, stand.range * 0.6666667);
    assert!(preview(SightStance::Player).sees(&stage));
    m.practice.damage_escalation.increment = 10;
    m.total_count = 14;
    e.select_target(&others, &data, &stage, &mut m, &p);
    assert_eq!(e.unit.actor.target_distance, 10000000.);
    m.total_count = 15;
    e.select_target(&others, &data, &stage, &mut m, &p);
    assert_ne!(e.unit.actor.flags & 0x80000000, 0);
    assert_eq!(
        e.unit.actor.target_distance,
        (40000. + (0.3 * p.actor.height).powi(2)).sqrt()
    );
    assert_eq!(m.detections(e.unit.actor.id), Some((0, 0)));
    m.alert(&data, &mut e.unit.actor, 17, 5).unwrap();
    assert_eq!(m.detections(e.unit.actor.id), Some((1, 0)));
    m.master.precaution = 1;
    e.unit.model.set_direction(Vec3::Y * std::f32::consts::PI);
    let locked = e.sight(&data, &m, &p, SightStance::Player).unwrap();
    assert_eq!(
        (locked.horizontal, locked.vertical),
        (std::f32::consts::PI, std::f32::consts::FRAC_PI_2)
    );
    assert!(locked.sees(&stage));
    assert!(e.sees_player(&data, &stage, &m, &p));
    e.unit.actor.flags &= !0x80000000;
    assert!(!e.sees_player(&data, &stage, &m, &p));
    m.master.precaution = 17;
    assert!(e.sees_player(&data, &stage, &m, &p));
    p.actor.status = 0x20;
    assert!(!e.sees_player(&data, &stage, &m, &p));
    assert_ne!(e.unit.actor.flags & 0x8000000, 0);
    m.game.cutscene_status = 4;
    assert!(e.sees_player(&data, &stage, &m, &p));
    assert_eq!(e.unit.actor.flags & 0x8000000, 0);
    m.game.fade.alpha = 127.5;
    assert!(e.sees_player(&data, &stage, &m, &p));
    m.game.fade.tick(true);
    assert!(!e.sees_player(&data, &stage, &m, &p));
    m.game.fade.alpha = 0.;
    m.game.fade.tick(true);
    e.unit.actor.flags |= 0x200;
    assert!(!e.sees_player(&data, &stage, &m, &p));

    let other_id = others.get(2).unwrap().unit.actor.id;
    assert_eq!(e.nearest(&others, &stage, &p, 10.), other_id);
    assert_eq!(e.unit.actor.target_distance, 100.);
    assert_eq!(e.nearest(&others, &stage, &p, 9.), p.actor.id);
    let candidate = &mut others.get_mut(2).unwrap().unit;
    candidate.actor.stage_position = e.unit.actor.stage_position + Vec3::Y * 900.;
    candidate.actor.behavior_state = 7;

    assert_eq!(e.nearest(&others, &stage, &p, 1.), other_id);
    assert_eq!(e.unit.actor.target_distance, 900.);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tail_failure() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(3).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let layout = assets.enemy_layout(3, 0).unwrap();
    data.load_enemies(&assets, &layout).unwrap();
    let mut m = Mission::new(3, 1);
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    for _ in 0..2 {
        roster
            .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
            .unwrap();
    }
    let mut p = Player::new(&data, stage.start).unwrap();
    let e = roster.get_mut(0).unwrap();
    m.game.judgment = 1;
    p.actor.stage_position = e.unit.actor.stage_position + glam::Vec3::X * 1200.;
    e.check_tailing(&mut m, &p.actor);
    assert_eq!(e.unit.actor.status_time, 0);
    m.enemy_control &= !0x40;
    for _ in 0..301 {
        e.check_tailing(&mut m, &p.actor);
    }
    assert!(!m.game.special_end);
    e.check_tailing(&mut m, &p.actor);
    assert!(m.game.special_end);
    m.game.special_end = false;
    p.actor.stage_position.x -= 1.;
    e.unit.actor.life -= 1.;
    e.unit.actor.poison_flags = 3;
    e.check_tailing(&mut m, &p.actor);
    assert!(m.game.special_end);
    assert_eq!(
        (e.unit.actor.status_time, e.unit.actor.poison_flags),
        (0, 0)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_actions() {
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let mut layout = assets.enemy_layout(0, 0).unwrap();
    layout.initial = 2;
    layout.placements[1].yaw_degrees = 0;
    data.load_enemies(&assets, &layout).unwrap();
    let mut p = Player::new(&data, stage.start).unwrap();
    let mut m = Mission::new(0, 1);
    m.register_player(&mut p.actor);
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    for _ in 0..2 {
        roster
            .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
            .unwrap();
    }
    let e = roster.get_mut(1).unwrap();
    let mut action = |e: &mut tenchu_kurenai::enemy::Enemy, buttons| {
        e.unit.actor.movement = Vec3::ZERO;
        e.state.buttons = buttons;
        e.patrol_action(&data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
    };
    action(e, 0x1000);
    assert_eq!((e.unit.actor.action, e.unit.actor.motion), (6, 8));
    action(e, 0x1002);
    assert_eq!(e.unit.actor.motion, 10);
    assert_eq!(e.unit.actor.movement.z, -1.3);
    action(e, 0x1004);
    assert_eq!(e.unit.actor.motion, 9);
    assert_eq!(e.unit.actor.movement.z, -6.5);
    action(e, 0);
    assert_eq!((e.unit.actor.action, e.unit.actor.motion), (5, 8));
    assert_eq!(e.unit.actor.movement.z, -1.3);
    e.unit.actor.step = 4;
    action(e, 0x2000);
    action(e, 0x2000);
    assert_eq!((e.unit.actor.action, e.unit.actor.motion), (7, 13));
    assert_eq!(e.unit.actor.rotation.y, 0.66 * 0.08726646);
    action(e, 0x8000);
    assert_eq!(e.unit.actor.rotation.y, 0.);
    action(e, 0);
    e.unit.actor.step = 4;
    e.state.selected_item = 10091;
    action(e, 0x10);
    assert_eq!(e.unit.actor.inventory.count(10091), 3);
    assert_eq!((e.unit.actor.action, e.state.selected_item), (0x61, 10003));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_patrol_branches() {
    use glam::Vec3;
    use tenchu_kurenai::enemy::Patrol;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(1).unwrap();
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    let mut m = Mission::new(1, 1);
    let layout = assets.enemy_layout(1, 2).unwrap();
    data.load_enemies(&assets, &layout).unwrap();
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    for _ in 0..2 {
        roster
            .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
            .unwrap();
    }
    let e = roster.get_mut(10).unwrap();
    let layout = assets.enemy_layout(1, 2).unwrap();
    let row = &layout.placements[10];
    let route = &row.routes[0];
    assert_eq!((route.declared, route.commands.len()), (31, 45));
    assert_eq!(
        e.state.patrol.nearest(row, Vec3::ZERO, &m.master).unwrap(),
        42
    );
    e.state.placement_flags |= 0x400;
    e.unit.actor.action_flags2 |= 0x80000000000;
    e.start_command(row, &mut m, &mut || 0).unwrap();
    assert_eq!(e.state.patrol.index, 0);
    assert_eq!(e.state.goal, Vec3::new(12230., 0., -530.));
    assert_eq!(e.unit.actor.action_flags2 & 0x80000000000, 0);
    for (y, to) in [(1799., 0), (1800., 28)] {
        let mut calls = 0;
        e.unit.actor.position.y = y;
        e.state.patrol.index = 27;
        e.start_command(row, &mut m, &mut || {
            calls += 1;
            0
        })
        .unwrap();
        assert_eq!((calls, e.state.patrol.index), (2, to));
    }
    e.state.patrol.index = 30;
    e.start_command(row, &mut m, &mut || 0).unwrap();
    assert_eq!(e.state.patrol.index, 9);
    for expected in [0, 18, 0] {
        e.state.patrol.index = 17;
        e.start_command(row, &mut m, &mut || 0).unwrap();
        e.state.patrol.branch(row, &mut m.master).unwrap();
        assert_eq!(e.state.patrol.index, expected);
    }
    let second = assets.enemy_layout(12, 2).unwrap();
    let row = &second.placements[8];
    for expected in [10, 0, 10] {
        let mut p = Patrol {
            index: 9,
            command: 19,
            ..Default::default()
        };
        p.branch(row, &mut m.master).unwrap();
        assert_eq!(p.index, expected);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_obstacles() {
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let mut layout = assets.enemy_layout(0, 0).unwrap();
    layout.initial = 2;
    layout.placements[1].yaw_degrees = 90;
    data.load_enemies(&assets, &layout).unwrap();
    let mut p = Player::new(&data, stage.start).unwrap();
    let mut m = Mission::new(0, 1);
    m.register_player(&mut p.actor);
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    for _ in 0..2 {
        roster
            .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
            .unwrap();
    }
    let layout = assets.enemy_layout(0, 0).unwrap();
    let row = &layout.placements[1];
    let e = roster.get_mut(1).unwrap();
    e.start_command(row, &mut m, &mut || 0).unwrap();
    assert_eq!(e.state.patrol.command, 5);
    let turn = 0.08726646;
    let mut walk = |e: &mut tenchu_kurenai::enemy::Enemy| {
        e.walk_to_goal(&stage, row, turn, &mut m, &mut || 0)
            .unwrap()
    };
    e.unit.actor.flags |= 0x1000;
    e.unit.actor.action_flags2 |= 0x400;
    e.unit.actor.wall_normal = Vec3::X;
    assert!(!walk(e));
    assert_eq!((e.state.buttons, e.state.patrol.wall_step), (0x1000, 10));
    e.unit.actor.action_flags2 &= !0x400;
    let yaw = e.unit.actor.rotation.y;
    assert!(walk(e));
    assert_eq!((e.state.patrol.wall_step, e.state.patrol.probe), (11, 17));
    assert!(((e.unit.actor.rotation.y - yaw).abs() - turn * 1.66).abs() < 1e-6);
    e.unit.actor.footstep_count = 21;
    assert!(!walk(e));
    assert_eq!(
        (e.unit.actor.footstep_count, e.unit.actor.behavior_step),
        (0, 80)
    );
    e.unit.actor.stage_position = Vec3::new(10462.5, -919., -8962.5);
    assert!(e.danger(&stage, &m, 0., 200.));
    assert!(!e.jump_wall(&stage, &m, 0.));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_patrol_execution() {
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (slots, interrupt, last) in [
        (&[1][..], false, 979),
        (&[4, 3][..], false, 733),
        (&[4, 3][..], true, 200),
    ] {
        let mut layout = assets.enemy_layout(0, 0).unwrap();
        layout.initial = 5;
        data.load_enemies(&assets, &layout).unwrap();
        let mut p = Player::new(&data, stage.start).unwrap();
        let mut m = Mission::new(0, 1);
        p.actor.action_flags |= 0x100;
        p.actor.position = Vec3::new(1155., -1200., -9550.);
        p.actor.stage_position = p.actor.position;
        m.register_player(&mut p.actor);
        let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
        for _ in 0..2 {
            roster
                .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
                .unwrap();
        }
        for tick in 0..=last {
            if interrupt && tick == 200 {
                roster.get_mut(4).unwrap().unit.actor.motion = 10;
            }
            if tick == 4 {
                p.actor.stage_position.z -= 1.;
            }
            m.combat.contacts(0);
            m.hit_events.clear();
            roster.tick_master(&data, &mut m, &p.actor, None).unwrap();
            if interrupt && tick == 200 {
                assert!(
                    m.hit_events
                        .contains(&tenchu_kurenai::mission::HitEvent::StopSound(3098))
                );
            }
            for &slot in slots {
                roster
                    .tick_enemy(slot, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                let e = roster.get(slot).unwrap();
                let c = &e.unit.actor;
                let route = &e.state.patrol;
                match (slot, tick) {
                    (1, 557) => {
                        assert_eq!((c.action, c.footstep_count, route.frames), (5, 15, 59));
                        assert!((c.position.x - 1868.1962).abs() < 0.01);
                    }
                    (1, 617) => assert_eq!((route.index, route.frames), (1, -1)),
                    (1, 619) => assert_eq!((c.action, c.motion), (7, 13)),
                    (1, 693) => {
                        assert_eq!(route.index, 2);
                        assert_eq!(c.rotation.y, std::f32::consts::PI * 0.75);
                    }
                    (1, 907) => assert_eq!((c.footstep_count, c.behavior_step), (0, 80)),
                    (1, 939) => assert_eq!(c.behavior_step, 82),
                    (1, 978) => assert_eq!((c.behavior_step, c.motion), (83, 14)),
                    (1, _) => (),
                    (_, 3) => assert_eq!(m.master.talk.step, 1),
                    (_, 4) => assert_eq!(m.master.talk.step, 2),
                    (4, 186) => {
                        assert_eq!(
                            (
                                c.motion,
                                super::audio_tests::actor_sounds(&m, c.id).as_slice()
                            ),
                            (144, &[3098][..])
                        )
                    }
                    (3, 342) => {
                        assert_eq!(
                            (
                                c.motion,
                                super::audio_tests::actor_sounds(&m, c.id).as_slice()
                            ),
                            (144, &[3099][..])
                        )
                    }
                    (_, 200 | 670) if interrupt || tick == 670 => {
                        assert_eq!((c.motion, c.behavior_step, route.index), (8, 1, 1));
                        assert_eq!(m.master.talk.step, 100);
                    }
                    (4, 733) => assert_eq!(c.motion, 13),
                    (3, 733) => assert_eq!(c.motion, 12),
                    _ => (),
                }
            }
            m.total_count += 1;
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_evidence() {
    use glam::Vec3;
    use tenchu_kurenai::enemy::Noise;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let origin = Vec3::from(stage.start.position);
    for (seen, fireworks, body, script, state) in [
        (true, true, true, true, 7),
        (false, true, true, true, 4),
        (false, true, true, false, 11),
        (false, false, true, true, 11),
        (false, false, false, true, 8),
    ] {
        let mut layout = assets.enemy_layout(0, 0).unwrap();
        layout.initial = 3;
        let row = &mut layout.placements[1];
        row.position = (origin + Vec3::Z * 200.).extend(1.).into();
        row.yaw_degrees = 0;
        if !script {
            row.routes.clear();
        }
        let body_position = origin + Vec3::Z * 100.;
        layout.placements[2].position = body_position.extend(1.).into();
        data.load_enemies(&assets, &layout).unwrap();
        let mut p = Player::new(&data, stage.start).unwrap();
        if !seen {
            p.actor.action_flags |= 0x100;
        }
        let mut m = Mission::new(0, 1);
        m.register_player(&mut p.actor);
        let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
        for _ in 0..2 {
            roster
                .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
                .unwrap();
        }
        if body {
            let t = &mut roster.get_mut(2).unwrap().unit.actor;
            t.life = 0.;
            t.behavior_state = 0;
            m.combat.corpses.enter(t.id);
            if !seen && !fireworks {
                let (_, _, mut observers) =
                    attacking_guard(&assets, &stage, &mut data, 24, 1, 200.);
                let observer = observers.get_mut(1).unwrap();
                let position = roster.get(2).unwrap().unit.model.position;
                // The original anchor is visible while the animated body is below ground.
                roster
                    .get_mut(2)
                    .unwrap()
                    .unit
                    .model
                    .set_position(position + Vec3::Y * 300.);
                m.practice.strict_corpse_sight = true;
                assert_eq!(observer.find_body(&roster, &data, &stage, &m), None);
                assert_eq!(observer.state.corpse_memory, 0);
                m.practice.strict_corpse_sight = false;
                assert_eq!(
                    observer.find_body(&roster, &data, &stage, &m),
                    Some(body_position)
                );
                roster.get_mut(2).unwrap().unit.model.set_position(position);
                m.practice.strict_corpse_sight = true;
            }
        }
        m.items.fireworks_frames = i16::from(fireworks) * 300;
        let sound = origin + Vec3::Y * 3000.;
        m.master.noises[0] = Noise {
            position: sound,
            range_squared: 40000.,
            kind: 2,
            frames: 5,
        };
        m.total_count = 31;
        m.enemy_control |= 0x40;
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        let e = roster.get(1).unwrap();
        assert_eq!(
            e.unit.actor.behavior_state, state,
            "seen={seen} fireworks={fireworks} body={body} script={script}"
        );
        assert_eq!(m.enemy_control & 0x40, if script { 0x40 } else { 0 });
        assert_eq!(
            m.master.precaution,
            if state == 4 { 1 } else { state as u8 }
        );
        match state {
            7 => assert_eq!(e.state.alert_range, 800.),
            11 => {
                assert_eq!(e.state.goal, body_position);
                assert_eq!(e.state.corpse_memory, 1 << 2);
            }
            8 => assert_eq!(e.state.goal, sound),
            4 => {
                m.total_count += 1;
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                assert_eq!(roster.get(1).unwrap().state.buttons, 0x2000000);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_confirmation() {
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (level, wait, confirm) in [(0, 3600, 20), (1, 480, 20), (2, 360, 10)] {
        let mut p = Player::new(&data, stage.start).unwrap();
        let mut layout = assets.enemy_layout(0, 0).unwrap();
        layout.initial = 2;
        layout.placements[1].position = (p.actor.position + Vec3::Z * 200.).extend(1.).into();
        layout.placements[1].yaw_degrees = 0;
        data.load_enemies(&assets, &layout).unwrap();
        let mut m = Mission::new(0, level);
        m.register_player(&mut p.actor);
        let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
        for _ in 0..2 {
            roster
                .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
                .unwrap();
        }
        for tick in 0..=confirm + 1 {
            m.total_count = 15 + tick;
            m.combat.contacts(0);
            m.hit_events.clear();
            roster.tick_master(&data, &mut m, &p.actor, None).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let e = roster.get(1).unwrap();
            if tick <= confirm {
                assert_eq!(e.unit.actor.behavior_state, 7);
                assert!(m.score.undetected);
                if tick > 0 {
                    assert_eq!(e.state.investigation_frames, (confirm - tick) as i16);
                    assert_eq!(
                        e.unit.actor.item_evasion_cooldown,
                        wait - if level == 0 { 0 } else { tick as i32 }
                    );
                }
            } else {
                assert_eq!((m.master.precaution, m.score.detections), (17, 1));
                assert_eq!((e.unit.actor.action, e.state.buttons), (1, 0x4000000));
                assert_eq!(e.state.goal, p.actor.position);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_battle_actions() {
    use glam::Vec3;
    use std::f32::consts::PI;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let mut p = Player::new(&data, stage.start).unwrap();
    p.model.set_direction(Vec3::Y * PI);
    let mut layout = assets.enemy_layout(0, 0).unwrap();
    layout.initial = 2;
    layout.placements[1].position = (p.actor.position + Vec3::Z * 105.).extend(1.).into();
    layout.placements[1].yaw_degrees = 0;
    data.load_enemies(&assets, &layout).unwrap();
    let mut m = Mission::new(0, 1);
    m.register_player(&mut p.actor);
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    let mut separate = Mission::new(0, 1);
    let other = Roster::make(Default::default(), &mut separate, &mut || 0).unwrap();
    for _ in 0..2 {
        roster
            .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
            .unwrap();
    }
    let e = roster.get_mut(1).unwrap();
    e.unit.actor.flags |= 0x8000;
    e.unit.actor.change_action(1);
    let mut run = |e: &mut tenchu_kurenai::enemy::Enemy, p: &mut Player, buttons| {
        e.unit.actor.movement = Vec3::ZERO;
        e.state.buttons = buttons;
        e.battle_action(&other, &data, &stage, p, &mut m, &mut || 0)
            .unwrap();
    };
    run(e, &mut p, 0x2000);
    assert_eq!(e.unit.actor.action, 4);
    run(e, &mut p, 0x2000);
    let yaw = e.unit.actor.rotation.y;
    assert!(yaw > 0.);
    run(e, &mut p, 0x8000);
    assert_eq!(
        (e.unit.actor.motion, e.unit.actor.rotation.y),
        (6, 2. * yaw)
    );
    e.unit.actor.rotation.y = 0.;
    run(e, &mut p, 0x4002);
    run(e, &mut p, 0x4002);
    assert_eq!((e.unit.actor.action, e.unit.actor.movement.z), (2, 1.8));
    run(e, &mut p, 0x1000);
    run(e, &mut p, 0x1000);
    assert_eq!((e.unit.actor.action, e.unit.actor.movement.z), (3, -6.5));
    run(e, &mut p, 0x1080);
    assert_eq!(e.unit.actor.action, 0x34);
    e.unit.actor.change_action(1);
    e.unit.actor.step = 4;
    p.offset_prohibition = 1;
    run(e, &mut p, 0x20);
    assert_eq!(e.unit.actor.action, 1);
    p.offset_prohibition = 0;
    run(e, &mut p, 0x20);
    assert_eq!((e.unit.actor.action, p.actor.action), (0x42, 0x43));
    assert_eq!(p.actor.damage.target_motions, Some(24));
    assert_eq!(p.actor.damage.source, Some(0x101));
    assert_eq!(e.unit.actor.damage.target, Some(p.actor.id));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_air() {
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (action, distance) in [(0xb, 0.), (0xd, 0.), (0x14, 0.), (0x37, 199.), (0x37, 200.)] {
        let mut p = Player::new(&data, stage.start).unwrap();
        let mut layout = assets.enemy_layout(0, 0).unwrap();
        layout.initial = 2;
        layout.placements[1].position = (p.actor.position - Vec3::Z * 300.).extend(1.).into();
        layout.placements[1].yaw_degrees = 0;
        data.load_enemies(&assets, &layout).unwrap();
        let mut m = Mission::new(0, 1);
        m.register_player(&mut p.actor);
        let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
        for _ in 0..2 {
            roster
                .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
                .unwrap();
        }
        let c = &mut roster.get_mut(1).unwrap().unit.actor;
        c.behavior_state = 17;
        c.target_distance = distance;
        c.flags |= 0x8000;
        c.change_action(action);
        m.enemy_control = 1;
        let (start, attack, finish) = match action {
            0xb => (101, None, 24),
            0xd => (103, None, 24),
            0x14 => (72, None, 67),
            _ if distance < 200. => (78, Some(29), 120),
            _ => (71, Some(31), 114),
        };
        let mut strike = None;
        for tick in 0..=finish {
            m.combat.contacts(0);
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            if tick == 0 {
                assert_eq!(c.motion, start);
            }
            if tick == 1 {
                match action {
                    0xb => assert_eq!(c.movement, -12. * Vec3::Z),
                    0xd => assert_eq!(c.movement, 12. * Vec3::X),
                    0x14 => assert_eq!(c.movement.y, -13.7),
                    _ if distance < 200. => assert_eq!(c.movement.y, -10.),
                    _ => assert_eq!(c.movement, Vec3::ZERO),
                }
            }
            if c.action == 0x32 {
                strike.get_or_insert(tick);
            }
            assert_eq!(c.action == 1, tick == finish);
            m.total_count += 1;
        }
        assert_eq!(strike, attack);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_chase_slots() {
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let mut p = Player::new(&data, stage.start).unwrap();
    let mut m = Mission::new(0, 1);
    m.register_player(&mut p.actor);
    let mut layout = assets.enemy_layout(0, 0).unwrap();
    layout.initial = 6;
    for (i, row) in layout.placements[1..6].iter_mut().enumerate() {
        row.position = (p.actor.position + Vec3::Z * 200. + Vec3::X * (120. * i as f32))
            .extend(1.)
            .into();
    }
    data.load_enemies(&assets, &layout).unwrap();
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    for _ in 0..2 {
        roster
            .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
            .unwrap();
    }
    for (slot, distance) in [(1, 300.), (2, 200.), (3, 310.), (4, 150.), (5, 300.)] {
        let c = &mut roster.get_mut(slot).unwrap().unit.actor;
        c.behavior_state = 17;
        c.target_distance = distance;
        c.flags |= 0x80008000;
        c.change_action(1);
        roster
            .tick_enemy(slot, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        let e = roster.get(slot).unwrap();
        if slot < 5 {
            assert_eq!(e.unit.actor.behavior_step, 10);
            assert_eq!(e.state.target_memory, 120);
        } else {
            assert_eq!(
                (e.unit.actor.behavior_state, e.state.behavior_time),
                (13, 40)
            );
        }
    }
    assert_eq!(m.master.combat_slots, [4, 2, 1].map(Some));
    assert_eq!(roster.get(4).unwrap().shot_wait(&roster, &mut m), 40);
    m.practice.independent_attacks = true;
    let c = &mut roster.get_mut(5).unwrap().unit.actor;
    c.behavior_state = 17;
    c.behavior_step = 0;
    c.target_distance = 300.;
    c.flags |= 0x80008000;
    c.change_action(1);
    roster.get_mut(5).unwrap().state.behavior_time = 0;
    roster
        .tick_enemy(5, &data, &stage, &mut p, &mut m, &mut || 0)
        .unwrap();
    assert_eq!(roster.get(5).unwrap().unit.actor.behavior_step, 10);
    assert_eq!(roster.get(5).unwrap().shot_wait(&roster, &mut m), 0);
    assert_eq!(m.master.combat_slots, [4, 2, 1].map(Some));
    m.practice.independent_attacks = false;
    assert_eq!(roster.get(4).unwrap().shot_wait(&roster, &mut m), 40);
    roster.get_mut(2).unwrap().unit.actor.life = 0.;
    assert_eq!(roster.get(4).unwrap().shot_wait(&roster, &mut m), 20);
    assert_eq!(m.master.combat_slots, [Some(4), None, Some(1)]);
    roster.get_mut(1).unwrap().unit.actor.flags &= !0x80000000;
    roster
        .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
        .unwrap();
    let guard = roster.get(1).unwrap();
    assert_eq!(
        (guard.unit.actor.behavior_state, guard.state.target_memory),
        (14, 119)
    );
    roster.get_mut(1).unwrap().unit.actor.flags |= 0x08000000;
    roster
        .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
        .unwrap();
    assert_eq!(roster.get(1).unwrap().state.target_memory, 0);
    m.master.precaution = 1;
    roster
        .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
        .unwrap();
    let e = roster.get(1).unwrap();
    assert_eq!(
        (
            e.unit.actor.behavior_state,
            e.state.behavior_time,
            e.unit.actor.flags & 0x80100
        ),
        (1, 0, 0)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_tactics() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    data.load_enemies(&assets, &assets.enemy_layout(0, 0).unwrap())
        .unwrap();
    for (range, rolls, phases, buttons, action) in [
        (149., &[0, 0, 0][..], &[12, 60, 10][..], 0x4042, 0xc),
        (149., &[40000, 53000, 0], &[40, 40, 35], 0x80, 0x33),
        (500., &[0], &[0], 0, 1),
    ] {
        let mut p = Player::new(&data, stage.start).unwrap();
        let mut m = Mission::new(0, 1);
        m.register_player(&mut p.actor);
        let mut layout = assets.enemy_layout(0, 0).unwrap();
        layout.initial = 2;
        layout.placements[1].position =
            (p.actor.position + glam::Vec3::Z * range).extend(1.).into();
        let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
        for _ in 0..2 {
            roster
                .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
                .unwrap();
        }
        let guard = roster.get_mut(1).unwrap();
        guard.state.behavior_time = 50;
        let c = &mut guard.unit.actor;
        c.flags |= 0x80008000;
        c.behavior_state = 17;
        c.behavior_step = 10;
        c.change_action(1);
        for (&roll, &phase) in rolls.iter().zip(phases) {
            roster.get_mut(1).unwrap().unit.actor.target_distance = range;
            m.random = Default::default();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || roll)
                .unwrap();
            let e = roster.get(1).unwrap();
            assert_eq!(e.unit.actor.behavior_step, phase, "{range} {roll}");
            if phase == 60 {
                assert_eq!(e.unit.actor.item_evasion_cooldown, 30);
            }
        }
        let e = roster.get(1).unwrap();
        assert_eq!((e.state.buttons, e.unit.actor.action), (buttons, action));
    }
}

fn attacking_guard(
    assets: &Assets<impl ReadAt>,
    stage: &tenchu_kurenai::Stage,
    data: &mut Resources,
    id: u8,
    action: i32,
    distance: f32,
) -> (Player, Mission, Roster) {
    let mut p = Player::new(data, stage.start).unwrap();
    let mut m = Mission::new(0, 1);
    m.register_player(&mut p.actor);
    let mut layout = assets.enemy_layout(0, 0).unwrap();
    layout.initial = 2;
    let row = &mut layout.placements[1];
    row.position = (p.actor.position + glam::Vec3::Z * distance)
        .extend(1.)
        .into();
    row.selector = id;
    row.guard_mode = match id {
        49 => 44,
        55..=57 => id - 41,
        ..15 => id - 1,
        _ => id + 2,
    };
    row.yaw_degrees = if distance < 0. { 180 } else { 0 };
    data.load_enemies(assets, &layout).unwrap();
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    for _ in 0..2 {
        roster
            .initialize(data, stage, &mut m, |_| true, &mut || 0)
            .unwrap();
    }
    let e = roster.get_mut(1).unwrap();
    e.unit.actor.flags |= 0x80008000;
    e.unit.actor.behavior_state = 17;
    e.unit.actor.change_action(action);
    (p, m, roster)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_combos() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (id, action) in [
        (15, 0x33),
        (17, 0x33),
        (18, 0x33),
        (22, 0x33),
        (23, 0x33),
        (24, 0x33),
        (25, 0x33),
        (26, 0x33),
        (27, 0x33),
        (28, 0x33),
        (29, 0x33),
        (30, 0x33),
        (30, 0x35),
        (31, 0x33),
        (35, 0x33),
        (35, 0x34),
    ] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, id, action, 250.);
        let mut sequence = vec![];
        let mut previous = 0;
        for tick in 1..=400 {
            if id == 24 && matches!(tick, 10 | 11) {
                let guard = m.combat.targets.iter_mut().find(|o| o.id == 0x101).unwrap();
                guard.strike.hit_object = (tick == 10).then_some(p.actor.id);
                m.combat.players[0].as_mut().unwrap().action_flags = 0x400;
            }
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let e = roster.get(1).unwrap();
            let c = &e.unit.actor;
            if id == 24 && matches!(tick, 10 | 11) {
                assert_eq!(e.state.investigation_frames, if tick == 10 { 0 } else { 3 });
            }
            if c.motion != previous {
                sequence.push((tick, c.motion));
                previous = c.motion;
            }
            if c.action != action {
                break;
            }
        }
        let c = &roster.get(1).unwrap().unit.actor;
        assert_eq!(c.action, if id == 27 { 0x34 } else { 1 }, "guard {id}");
        let expected: &[i32] = match (id, action) {
            (17 | 18, _) | (30, 0x35) => &[84, 85, 0],
            (24, _) => &[84, 85, 89, 0],
            (27, _) => &[84, 85, 89],
            (30, _) => &[84, 85, 87, 0],
            (31, _) => &[84, 85, 86, 87, 0],
            (35, 0x33) => &[84, 85, 93, 92, 0],
            (35, _) => &[93, 92, 0],
            _ => &[84, 85, 86, 0],
        };
        assert!(
            sequence
                .iter()
                .map(|&(_, motion)| motion)
                .eq(expected.iter().copied()),
            "guard {id} {sequence:?}"
        );
        if id == 24 {
            assert_eq!(sequence, [(1, 84), (30, 85), (68, 89), (161, 0)]);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_strikes() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (id, action) in [
        (15, 0x36),
        (18, 0x39),
        (20, 0x35),
        (23, 0x38),
        (24, 0x36),
        (27, 0x35),
        (28, 0x35),
        (31, 0x37),
        (32, 0x33),
        (33, 0x33),
        (34, 0x33),
        (35, 0x35),
        (35, 0x37),
    ] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, id, action, 250.);
        let mut sequence = vec![];
        let mut previous = -1;
        for tick in 1..=400 {
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            if c.motion != previous {
                sequence.push((tick, c.motion));
                previous = c.motion;
            }
            if matches!(c.action, 1 | 5 | 0x42 | 0x19) {
                break;
            }
        }
        let c = &roster.get(1).unwrap().unit.actor;
        assert_eq!((c.action, c.step), (1, 0), "guard {id} {action:#x}");
        match (id, action) {
            (15 | 28, _) => assert!(
                sequence
                    .iter()
                    .map(|&(_, motion)| motion)
                    .eq([0x66, 0x5e, 0])
            ),
            (23, _) => assert_eq!(sequence, [(1, 111), (50, 105), (141, 0)]),
            (32 | 33, _) => assert_eq!(sequence, [(1, 84), (12, 85), (47, 86), (84, 0)]),
            (35, 0x35) => assert_eq!(sequence, [(1, 89), (8, 90), (68, 91), (116, 0)]),
            (35, _) => assert_eq!(sequence, [(1, 86), (10, 88), (97, 0)]),
            _ => assert_eq!(sequence.len(), 2, "guard {id} {sequence:?}"),
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guards_and_rice() {
    use tenchu_kurenai::{
        input::{Pad, Port, TRIANGLE},
        player::{Control, View},
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (selector, alert, interrupt) in [
        (24, false, false),
        (24, true, false),
        (24, false, true),
        (32, false, false),
        (33, false, false),
    ] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, selector, 5, 250.);
        m.enemy_control = 1;
        let mut port = Port::default();
        let control = Control {
            view: View {
                yaw: stage.start.yaw,
                ..Default::default()
            },
            ..Default::default()
        };
        p.actor.inventory.add(0x2719, 1);
        for tick in 0..120 {
            port.update(Pad {
                buttons: if tick == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            p.tick(&data, &stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            m.tick_items(&stage, &data, &mut p, &mut || 0);
        }
        let c = &mut roster.get_mut(1).unwrap().unit.actor;
        c.behavior_state = 1;
        if !alert {
            c.flags &= !0x8000;
        }
        let before = c.life;
        let guard = c.id;
        let rice = &mut m.items.items[0];
        let id = rice.id;
        rice.body.position = c.position;
        m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
            .unwrap();
        let mut meal = Vec::new();
        for tick in 0..260 {
            if tick == 10 && interrupt {
                roster.get_mut(1).unwrap().unit.actor.change_action(1);
            }
            m.combat.contacts(0);
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                .unwrap();
            let e = roster.get(1).unwrap();
            let c = &e.unit.actor;
            if c.action == 0x63 && meal.last().is_none_or(|&(_, step)| step != c.step) {
                meal.push((tick, c.step));
                assert_eq!(c.poison_owner, Some(p.actor.id));
                let it = m.items.item(id).unwrap();
                assert_eq!(it.owner, Some(guard));
                if c.step == 2 {
                    assert_eq!(it.body.flags & 0x1020, 0x1020);
                } else if c.step == 3 {
                    assert!(e.state.ignore_rice);
                    assert_eq!(c.poison_duration, 1020);
                }
            }
            if tick == 179 && matches!(selector, 32 | 33) {
                let motion = if selector == 32 { 32 } else { 24 };
                assert_eq!((c.action, c.motion), (0x2b, motion));
            }
            if tick == 15 && (alert || interrupt) {
                let it = m.items.item(id).unwrap();
                assert_eq!(it.owner, Some(guard));
                assert_eq!(it.body.flags & 0x24, 0);
                assert_eq!(it.body.velocity.y, if alert { 1. } else { -3.5 });
                assert_eq!(c.poison_flags & 3, 0);
                break;
            }
        }
        if alert {
            assert!(meal.is_empty());
        } else if interrupt {
            assert_eq!(meal, [(2, 1)]);
        } else {
            assert_eq!(meal, [(2, 1), (52, 2), (162, 3)]);
            let c = &roster.get(1).unwrap().unit.actor;
            if selector == 32 {
                assert_eq!((c.action, c.damage.owner), (5, Some(p.actor.id)));
                assert!((c.life - (before - 2.1)).abs() < 0.0001);
            } else {
                assert_eq!(
                    (c.action, c.life, c.damage.owner),
                    (0x2b, before - 3.5, None)
                );
            }
            assert!(m.items.item(id).is_none());
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_hits_after_shooter_leaves() {
    use std::f32::consts::PI;
    use tenchu_kurenai::{input::Port, mission::HitEvent, player::Control};

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    // A dart from behind and a frontal gunshot. Both land after the
    // shooter has left the attack list and the retirement task can finish.
    for (selector, action, shot, hit, yaw, clip, hp) in [
        (37, 0x34, 58, 75, 0., 33, 93.),
        (4, 0x35, 62, 81, PI, 31, 96.5),
    ] {
        stage.start.yaw = yaw;
        for remove in [false, true] {
            let (mut p, mut m, mut roster) =
                attacking_guard(&assets, &stage, &mut data, selector, action, 500.);
            let mut projectile = None;
            for t in 0..=hit + 42 {
                m.hit_events.clear();
                m.combat.contacts(0);
                p.tick(
                    &data,
                    &stage,
                    &Port::default(),
                    Control::default(),
                    &mut m,
                    &mut || 0,
                )
                .unwrap();
                roster.apply_responses(&data, &mut m, 0).unwrap();
                if t == shot {
                    projectile = Some(roster.get(1).unwrap().unit.item.held.unwrap());
                } else if t == shot + 1 {
                    if remove {
                        roster.kill_enemy(1);
                    } else {
                        roster.get_mut(1).unwrap().state.sleep = true;
                    }
                }
                if roster.get(1).is_some() {
                    roster
                        .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                        .unwrap();
                }
                m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                    .unwrap();
                if t == hit {
                    assert_eq!(roster.get(1).is_none(), remove);
                    assert!(m.combat.object(Some(0x101)).is_none());
                    assert!(!m.combat.poses.contains_key(&0x101));
                    assert_eq!(p.actor.damage.source, projectile);
                    assert_eq!(p.actor.damage.owner, Some(0x101));
                    assert_eq!(
                        (p.actor.action, p.actor.motion, p.actor.life),
                        (0x24, clip, hp)
                    );
                    assert!(
                        m.hit_events
                            .iter()
                            .any(|e| matches!(e, HitEvent::LifeGauge { actor: 0x101, .. }))
                    );
                }
            }
            assert_eq!((p.actor.action, p.actor.life), (1, hp));
            if !remove {
                roster.get_mut(1).unwrap().state.sleep = false;
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                assert!(m.combat.target(Some(0x101)).is_some());
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_reflected_shots() {
    use tenchu_kurenai::{
        input::{CIRCLE, Pad, Port},
        mission::{HitEvent, ItemResponse},
        player::Control,
    };

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = std::f32::consts::PI;
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (selector, action, hit) in [(37, 0x34, 75), (4, 0x35, 81)] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, selector, action, 500.);
        p.actor.abilities |= 0x2000;
        let mut port = Port::default();
        for t in 0..=hit {
            m.hit_events.clear();
            m.combat.contacts(0);
            port.update(Pad {
                buttons: if t >= hit - 1 { CIRCLE } else { 0 },
                ..Default::default()
            });
            p.tick(&data, &stage, &port, Control::default(), &mut m, &mut || 0)
                .unwrap();
            if t == hit {
                break;
            }
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                .unwrap();
        }

        // Inspect the contact before the item's next task can refresh it.
        let c = &p.actor;
        let shot = c.damage.source.unwrap();
        assert_eq!((c.action, c.motion, c.life), (0x3c, 151, 100.));
        assert_eq!((c.damage.target, c.damage.owner), (Some(c.id), Some(c.id)));
        assert_eq!(m.items.item(shot).unwrap().owner, Some(c.id));
        assert_eq!(m.combat.object(Some(shot)).unwrap().owner, Some(c.id));
        assert!(
            m.hit_events
                .contains(&HitEvent::Item(shot, ItemResponse::Reflect(c.id)))
        );
        assert!(
            !m.hit_events
                .iter()
                .any(|e| matches!(e, HitEvent::LifeGauge { actor: 0x101, .. }))
        );
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_shots() {
    use tenchu_kurenai::{input::Port, player::Control};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (id, action) in [
        (16, 0x33),
        (16, 0x34),
        (20, 0x33),
        (20, 0x34),
        (37, 0x33),
        (37, 0x34),
    ] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, id, action, 250.);
        p.tick(
            &data,
            &stage,
            &Port::default(),
            Control::default(),
            &mut m,
            &mut || 0,
        )
        .unwrap();
        let mut shots = vec![];
        for tick in 0..500 {
            let before = roster.get(1).unwrap().unit.item.held;
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let mut draws = 0;
            m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || {
                draws += 1;
                0
            })
            .unwrap();
            let a = &roster.get(1).unwrap().unit;
            if let Some(projectile) = before
                && a.item.held.is_none()
            {
                let item = m.items.item(projectile).unwrap();
                shots.push((tick, draws, item.code, item.body.velocity));
            }
            if a.actor.action != action {
                break;
            }
        }
        let c = &roster.get(1).unwrap().unit.actor;
        assert_eq!(c.action, 1);
        let expected: &[i32] = match (id, action) {
            (16, 0x33) | (20, 0x34) => &[64, 108, 152],
            (37, 0x33) => &[58, 118],
            (37, _) => &[58],
            _ => &[86],
        };
        assert!(
            shots.iter().map(|s| s.0).eq(expected.iter().copied()),
            "{id} {action:x} {shots:?}"
        );
        for (_, draws, code, v) in shots {
            assert_eq!(
                (draws, code),
                if id == 37 { (0, 0x2770) } else { (2, 0x2765) }
            );
            let velocity = match (id, action) {
                (37, _) => glam::Vec3::new(-0.788932, 4.744363, -23.513159),
                (16, 0x33) | (20, 0x34) => glam::Vec3::new(-0.548852, 5.291471, -19.216377),
                _ => glam::Vec3::new(-0.662189, 6.082508, -18.962616),
            };
            assert!(v.abs_diff_eq(velocity, 0.0001));
            assert!(v.x.atan2(-v.z).abs() <= std::f32::consts::PI / 90. + 0.00001);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_mask_and_top() {
    use tenchu_kurenai::{
        input::{Pad, Port, SQUARE},
        mission::HitEvent,
        player::Control,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (id, escape, distance) in [
        (26, false, 250.),
        (27, false, 250.),
        (27, false, -250.),
        (27, true, -250.),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(
            &assets,
            &stage,
            &mut data,
            id,
            if id == 26 { 0x41 } else { 0x38 },
            distance,
        );
        let mut port = Port::default();
        m.enemy_control = 1;
        let mut attached = None;
        let mut blast = None;
        let mut steps = Vec::new();
        let mut death = None;
        for tick in 0..380 {
            m.hit_events.clear();
            m.combat.contacts(0);
            let pressed = escape && p.actor.action == 0x6a && p.actor.step == 1 && tick % 2 == 0;
            port.update(Pad {
                buttons: if pressed { SQUARE } else { 0 },
                ..Default::default()
            });
            p.tick(&data, &stage, &port, Control::default(), &mut m, &mut || 0)
                .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                .unwrap();
            if let Some(it) = m.items.items.first()
                && it.hit_target == Some(p.actor.id)
            {
                attached.get_or_insert(tick);
            }
            if p.actor.action == 0x6a && steps.last().is_none_or(|&(_, s)| s != p.actor.step) {
                steps.push((tick, p.actor.step));
            }
            if m.hit_events
                .iter()
                .any(|v| matches!(v, HitEvent::Blast { .. }))
            {
                blast = Some(tick);
            }
            if p.actor.action == 0x21 {
                assert!(m.hit_events.contains(&HitEvent::Xray(0)));
                assert_eq!(p.actor.damage.owner, Some(0x101));
                death = Some(tick);
                break;
            }
        }
        assert_eq!(roster.get(1).unwrap().state.special_attack_ready, 2);
        if id == 26 {
            assert_eq!((attached, blast, p.actor.life), (Some(78), Some(319), 72.));
        } else if distance > 0. {
            // Background collision stops this lower throw before it reaches Ayame.
            assert_eq!((attached, death, p.actor.life), (None, None, 100.));
            assert!(m.items.items.is_empty());
        } else if escape {
            assert_eq!(steps, [(30, 1), (92, 2), (130, 3)]);
            assert_eq!((death, p.actor.life, p.actor.action), (None, 100., 1));
        } else {
            assert_eq!((attached, death, p.actor.life), (Some(30), Some(211), 0.));
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_shuriken_evasion() {
    use glam::Vec3;
    use tenchu_kurenai::{
        input::Port,
        player::{Control, View},
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (quick, item, difficulty, fast) in [
        (false, 10003, 1, false),
        (true, 10003, 1, true),
        (true, 10006, 1, false),
        (false, 10003, 2, true),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 24, 1, 650.);
        m.master.precaution = 17;
        m.difficulty = difficulty;
        m.practice.quick_shuriken_dodge = quick;
        let e = roster.get_mut(1).unwrap();
        e.unit.actor.target_distance = 650.;
        e.unit.actor.behavior_step = 1;
        let target = e.unit.model.bone_position(1) + Vec3::X * 10.;
        let control = Control {
            view: View {
                eye: target - Vec3::Z * 650.,
                target,
                ..Default::default()
            },
            ..Default::default()
        };
        p.tick(&data, &stage, &Port::default(), control, &mut m, &mut || 0)
            .unwrap();
        p.actor.action_flags |= 0x20000;
        p.item.code = item;
        m.random = Default::default();
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || u16::MAX)
            .unwrap();
        let e = roster.get(1).unwrap();
        assert_eq!(e.state.buttons & !0x40, 0x2002, "item {item} quick {quick}");
        assert_eq!(
            e.state.buttons & 0x40 != 0,
            fast,
            "item {item} quick {quick}"
        );
        assert_eq!(e.unit.actor.behavior_step == 31, !fast);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_pursuit() {
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (mode, anchor, phase, phases, buttons) in [
        (0, 0., 50, [120, 121, 121], [0; 3]),
        (1, 0., 50, [51; 3], [0x1000; 3]),
        (2, -350., 50, [51; 3], [0x1000; 3]),
        (2, 350., 50, [110, 111, 111], [0; 3]),
        (2, -350., 71, [110, 50, 51], [0, 0, 0x1000]),
        (1, 0., 90, [92; 3], [0x2002; 3]),
        (1, 0., 80, [50, 51, 51], [0x4002, 0x1000, 0x1000]),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 24, 1, 650.);
        m.master.precaution = 17;
        let e = roster.get_mut(1).unwrap();
        let c = &mut e.unit.actor;
        c.target_distance = 650.;
        c.behavior_step = 1;
        e.state.placement_flags = mode << 2;
        e.state.patrol_range_squared = 10000.;
        e.state.anchor = c.position + Vec3::Z * anchor;
        e.state.behavior_time = phase;
        for i in 0..3 {
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let e = roster.get(1).unwrap();
            assert_eq!(
                (e.state.behavior_time, e.state.buttons),
                (phases[i], buttons[i]),
                "mode {mode}, phase {phase}, tick {i}"
            );
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_alert_transitions() {
    use tenchu_kurenai::enemy::Noise;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (id, state, flags, expected) in [
        (24, 12, 0, (12, 2, 0, 12)),
        (24, 9, 0x1000000, (17, 0, 0, 17)),
        (24, 13, 0, (1, 0, 0, 1)),
        (24, 10, 0, (1, 0, 0, 1)),
        (2, 6, 0x80000000, (17, 0, 0x200, 17)),
        (2, 8, 0, (8, 1, 0, 1)),
        (2, 9, 0x1000000, (17, 0, 1, 17)),
        (6, 12, 0, (12, 0, 0x2088, 1)),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, id, 1, 350.);
        let e = roster.get_mut(1).unwrap();
        let c = &mut e.unit.actor;
        c.behavior_state = state;
        c.flags = c.flags & !0x81000000 | flags;
        c.update_contact(&mut m.combat, false);
        m.enemy_control |= 0x10;
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        let e = roster.get(1).unwrap();
        let c = &e.unit.actor;
        assert_eq!(
            (
                c.behavior_state,
                c.behavior_step,
                e.state.buttons,
                m.master.precaution
            ),
            expected,
            "id {id} state {state}"
        );
        assert_eq!(e.state.behavior_history, if state == 6 { 0 } else { 13 });
    }
    let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 24, 1, 350.);
    let e = roster.get_mut(1).unwrap();
    e.unit.actor.flags &= !0x81000000;
    e.unit.actor.behavior_state = 13;
    m.master.noises[0] = Noise {
        position: p.actor.position,
        range_squared: 1e6,
        frames: 20,
        kind: 1,
    };
    for tick in 0..2 {
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        let e = roster.get(1).unwrap();
        assert_eq!(
            (
                e.unit.actor.behavior_state,
                e.state.goal,
                m.master.precaution
            ),
            (8, m.master.noises[0].position, 8)
        );
        assert_eq!(e.state.investigation_frames, 9 * tick);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_friend_chase() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (distance, phase, wait, expected) in [
        (125., 0, 0, (1, 0x1001, 3)),
        (350., 0, 0, (1, 0x1000, 3)),
        (200., 5, 0, (6, 0x1004, 3)),
        (375., 6, 0, (0, 0, 1)),
        (95., 0, 0, (10, 0, 1)),
        (100., 11, 599, (11, 0, 1)),
        (101., 11, 600, (20, 0x2088, 0x41)),
        (250., 40, 0, (41, 0, 1)),
        (260., 42, 0, (40, 0, 1)),
    ] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, 49, 1, distance);
        let c = &mut roster.get_mut(1).unwrap().unit.actor;
        c.chase_exempt = true;
        c.flags &= !0x80000000;
        c.behavior_state = 15;
        c.behavior_step = phase;
        c.item_evasion_cooldown = wait;
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        let e = roster.get(1).unwrap();
        let c = &e.unit.actor;
        assert_eq!(
            (c.behavior_step, e.state.buttons, c.action),
            expected,
            "distance {distance}"
        );
        if c.action == 0x41 {
            let mut asleep = false;
            for _ in 0..100 {
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                let c = &roster.get(1).unwrap().unit.actor;
                if c.motion == 0x98 {
                    asleep = true;
                    break;
                }
            }
            assert!(asleep);
            m.master.precaution = 8;
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            assert_eq!(roster.get(1).unwrap().unit.actor.motion, 0x99);
        }
    }
    let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 49, 1, 350.);
    let c = &mut roster.get_mut(1).unwrap().unit.actor;
    c.chase_exempt = true;
    c.flags &= !0x80000000;
    for tick in 0..=62 {
        if tick == 62 {
            roster.get_mut(1).unwrap().unit.actor.flags |= 0x80000000;
        }
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        let e = roster.get(1).unwrap();
        let state = match tick {
            61 => 15,
            62 => 17,
            _ => 16,
        };
        assert_eq!(e.unit.actor.behavior_state, state, "lost tick {tick}");
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_semimaru_task() {
    use tenchu_kurenai::{
        input::{Pad, Port, TRIANGLE},
        mission::HitEvent,
        player::{Control, View},
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let mut p = Player::new(&data, stage.start).unwrap();
    let mut layout = assets.enemy_layout(0, 0).unwrap();
    layout.initial = 0;
    data.load_enemies(&assets, &layout).unwrap();
    let mut m = Mission::new(0, 1);
    m.register_player(&mut p.actor);
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    for ready in [false, true, true] {
        roster
            .initialize(&data, &stage, &mut m, |_| ready, &mut || 0)
            .unwrap();
    }
    let id = m.enemies.semimaru.unwrap();
    assert!(m.combat.targets.is_empty());
    let mut port = Port::default();
    let control = Control {
        view: View {
            yaw: stage.start.yaw,
            ..Default::default()
        },
        ..Default::default()
    };
    p.actor.inventory.add(0x274b, 2);
    for hidden in [false, true] {
        let mut called = None;
        let mut slept = false;
        let mut dismissed = None;
        for tick in 0..2500 {
            m.hit_events.clear();
            m.combat.contacts(0);
            port.update(Pad {
                buttons: if tick == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            roster
                .tick_semimaru(&data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            p.tick(&data, &stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            roster.tick_master(&data, &mut m, &p.actor, None).unwrap();
            m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                .unwrap();
            let e = roster.semimaru.as_mut().unwrap();
            let c = &e.unit.actor;
            if let Some(pos) = m.hit_events.iter().find_map(|ev| match ev {
                HitEvent::Summon {
                    actor, position, ..
                } if *actor == id => Some(*position),
                _ => None,
            }) {
                assert_eq!(called, None);
                called = Some(tick);
                assert_eq!(
                    (c.position, c.motion, c.action, m.semimaru_frames),
                    (pos, 0x45, 0x19, 2400)
                );
                assert!(
                    m.combat
                        .targets
                        .iter()
                        .any(|t| t.id == id && t.chase_exempt)
                );
                if hidden {
                    e.state.sleep = true;
                    m.semimaru_frames = 1;
                }
            }
            slept |= c.motion == 0x98;
            assert_eq!(
                (m.pending_precaution, m.enemies.alive, m.score.enemies),
                (1, 0, 0)
            );
            if called.is_some() && m.enemy_control & 4 == 0 {
                dismissed = Some(tick);
                assert_eq!((c.action, c.motion), (-1, -1));
                assert_eq!(
                    super::audio_tests::actor_sounds(&m, id).contains(&0x3e),
                    !hidden
                );
                assert!(!m.combat.targets.iter().any(|t| t.id == id));
                break;
            }
        }
        assert_eq!(called, Some(52));
        assert_eq!(dismissed, Some(if hidden { 54 } else { 2453 }));
        assert_eq!(slept, !hidden);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_partner_loss() {
    use tenchu_kurenai::mission::HitEvent;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for interrupt in [false, true] {
        let mut p = Player::new(&data, stage.start).unwrap();
        let mut m = Mission::new(0, 1);
        m.register_player(&mut p.actor);
        let mut layout = assets.enemy_layout(0, 0).unwrap();
        layout.initial = 2;
        for (row, id) in layout.placements.iter_mut().zip([7, 6]) {
            row.selector = id;
            row.guard_mode = id - 1;
            row.position = (p.actor.position + glam::Vec3::Z * 350.).extend(1.).into();
        }
        data.load_enemies(&assets, &layout).unwrap();
        let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
        for _ in 0..2 {
            roster
                .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
                .unwrap();
        }
        let other = &mut roster.get_mut(0).unwrap().unit.actor;
        assert!(m.lose_life(other, 10000., None, 0, &mut || 0));
        assert_ne!(m.enemy_control & 0x10, 0);
        let c = &mut roster.get_mut(1).unwrap().unit.actor;
        c.flags |= 0x80008000;
        c.behavior_state = 17;
        c.change_action(1);
        let mut end = None;
        for tick in 0..600 {
            m.hit_events.clear();
            p.actor.action_flags2 &= !0x100000000000;
            roster.tick_master(&data, &mut m, &p.actor, None).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let a = &roster.get(1).unwrap().unit;
            let c = &a.actor;
            if tick == 0 {
                assert_eq!(c.action, 0x41);
                assert_eq!(m.game.flags & 1, 0);
                continue;
            }
            if tick == 1 {
                assert!(m.hit_events.iter().any(|e| matches!(
                    e,
                    HitEvent::TechCamera {
                        mode: 53,
                        action: 0x41,
                        ..
                    }
                )));
                assert!(
                    m.hit_events
                        .iter()
                        .any(|e| matches!(e, HitEvent::Effect { kind: 0x66, .. }))
                );
                assert_eq!(m.master.play_stop, Some((c.id, 0x41)));
            }
            assert_eq!(
                (
                    m.enemy_control & 0x30,
                    m.game.flags & 1,
                    c.guard.mode,
                    a.model.lod
                ),
                (0x20, 1, 46, 0)
            );
            if c.action != 0x41 {
                assert_eq!((c.action, p.actor.action_flags2 & 0x100000000000), (1, 0));
                end = Some(tick);
                break;
            }
            assert_ne!(p.actor.action_flags2 & 0x100000000000, 0);
            if interrupt && tick == 10 {
                roster.get_mut(1).unwrap().unit.actor.change_action(8);
                end = Some(tick);
                break;
            }
        }
        assert_eq!(end, Some(if interrupt { 10 } else { 472 }));
        roster.tick_master(&data, &mut m, &p.actor, None).unwrap();
        assert_eq!(
            (
                m.game.flags & 1,
                m.enemy_control & 0x20,
                roster.get(1).unwrap().unit.model.lod
            ),
            (0, 0, 1)
        );
        assert!(m.hit_events.contains(&HitEvent::StopSound(3300)));
        roster.clear_precaution(&mut m);
        assert_eq!(roster.get(1).unwrap().unit.actor.behavior_state, 1);
        assert_eq!(m.master.precaution, 1);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_civilian_escape() {
    use tenchu_kurenai::mission::HitEvent;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (id, injured, count, expected) in [
        (38, false, 0, (50, 0)),
        (38, true, 0, (10, 0x400000)),
        (39, false, 43000, (10, 0x400000)),
        (39, true, 43000, (50, 0)),
        (40, true, 49000, (40, 0)),
        (41, false, 56000, (30, 0)),
        (41, true, 65000, (20, 0)),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, id, 1, 240.);
        let c = &mut roster.get_mut(1).unwrap().unit.actor;
        c.target_distance = 240.;
        if injured {
            c.life -= 1.;
        }
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        let e = roster.get(1).unwrap();
        assert_eq!(
            (e.state.behavior_time, e.state.goal, m.master.precaution),
            (10, p.actor.position, 17)
        );
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || count)
            .unwrap();
        let e = roster.get(1).unwrap();
        assert_eq!(
            (e.state.behavior_time, e.state.buttons),
            expected,
            "id {id}, injured {injured}, sample {count}"
        );
        if expected.1 == 0 {
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let e = roster.get(1).unwrap();
            let buttons = match expected.0 {
                50 => 0x1000,
                40 => 0x1004,
                30 => 0x4000,
                _ => 0,
            };
            assert_eq!(e.state.buttons, buttons);
            roster.get_mut(1).unwrap().unit.actor.flags &= !0x80000000;
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let e = roster.get(1).unwrap();
            assert_eq!(
                (e.unit.actor.behavior_state, e.state.behavior_time),
                (13, 50)
            );
        }
    }
    for (dist, phase) in [(28., 45), (29., 101)] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 38, 1, 240.);
        m.master.precaution = 11;
        let e = roster.get_mut(1).unwrap();
        let c = &mut e.unit.actor;
        c.behavior_state = 11;
        c.flags = (c.flags & !0x80000000) | 0x100;
        e.state.goal = c.stage_position - glam::Vec3::Z * dist;
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        let e = roster.get(1).unwrap();
        assert_eq!(e.state.behavior_time, phase);
        assert_eq!(e.unit.actor.flags & 0x100 != 0, phase == 45);
    }
    let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 40, 5, 240.);
    let c = &mut roster.get_mut(1).unwrap().unit.actor;
    c.behavior_state = 1;
    c.flags = 0x2000000;
    c.behavior_step = 1;
    c.item_evasion_cooldown = 5;
    let id = c.id;
    let mut calls = 0;
    roster
        .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || {
            calls += 1;
            0
        })
        .unwrap();
    let e = roster.get(1).unwrap();
    assert_eq!(
        (
            e.unit.actor.behavior_step,
            e.unit.actor.item_evasion_cooldown,
            e.state.movement_buttons
        ),
        (20, 120, 0x2000)
    );
    assert!(m.hit_events.contains(&HitEvent::Shape(id)));
    assert_eq!(calls, 3);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tail_routes() {
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(3).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (pattern, length, nearest, branch, dest) in
        [(0, 68, 2, 67, 65), (1, 72, 4, 71, 67), (2, 87, 5, 2, 7)]
    {
        let mut layout = assets.enemy_layout(3, pattern).unwrap();
        let route = layout.tail_route.as_ref().unwrap();
        assert_eq!(route.declared, length);
        let point = route.commands[nearest];
        let position = Vec3::new(10. * f32::from(point.x), -1000., 10. * f32::from(point.z));
        layout.initial = 1;
        layout.placements[0].position = position.extend(1.).into();
        data.load_enemies(&assets, &layout).unwrap();
        let mut p = Player::new(&data, stage.start).unwrap();
        p.actor.position = position + Vec3::Z * 250.;
        p.actor.stage_position = p.actor.position;
        let mut m = Mission::new(3, 1);
        m.register_player(&mut p.actor);
        let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
        for _ in 0..2 {
            roster
                .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
                .unwrap();
        }
        let e = roster.get_mut(0).unwrap();
        e.unit.actor.flags |= 0x8000;
        e.unit.actor.behavior_state = 13;
        e.unit.actor.change_action(1);
        e.state.patrol.index = 17;
        m.master.precaution = 13;
        m.game.judgment = 1;
        m.total_count = 1;
        for _ in 0..2 {
            roster
                .tick_enemy(0, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
        }
        let e = roster.get_mut(0).unwrap();
        assert_eq!(
            (
                e.state.mission_index,
                e.state.mission_command,
                e.state.patrol.frames
            ),
            (nearest as u16, 5, 0)
        );
        assert_eq!(e.state.patrol.index, 17);
        e.state.mission_index = branch;
        e.state.patrol.flags &= 0x7fffffff;
        let mut calls = 0;
        roster
            .tick_enemy(0, &data, &stage, &mut p, &mut m, &mut || {
                calls += 1;
                0
            })
            .unwrap();
        let e = roster.get_mut(0).unwrap();
        assert_eq!(
            (e.state.mission_index, e.state.patrol.index, calls),
            (dest, 17, 2)
        );
        if pattern == 2 {
            assert_eq!(
                (e.state.goal.x, e.state.goal.z, e.state.buttons),
                (6600., -10430., 0x1000)
            );
        }
        e.unit.actor.flags |= 0x80000000;
        roster
            .tick_enemy(0, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        let e = roster.get(0).unwrap();
        assert_eq!(
            (
                e.unit.actor.behavior_state,
                e.state.buttons,
                m.game.special_end
            ),
            (17, 0, false)
        );
        roster
            .tick_enemy(0, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        assert!(m.game.special_end);
    }
}

#[path = "enemy_tests/bosses.rs"]
mod bosses;
#[path = "enemy_tests/held_rounds.rs"]
mod held_rounds;
#[path = "enemy_tests/item_yaw.rs"]
mod item_yaw;
#[path = "enemy_tests/motions.rs"]
mod motions;
#[path = "enemy_tests/paired.rs"]
mod paired;
#[path = "enemy_tests/particles.rs"]
mod particles;
#[path = "enemy_tests/pickups.rs"]
mod pickups;
#[path = "enemy_tests/recovery.rs"]
mod recovery;
#[path = "enemy_tests/turn_pairs.rs"]
mod turn_pairs;
#[path = "enemy_tests/world.rs"]
mod world;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_profiles() {
    use tenchu_core::ai::profiles::Combat;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();

    for (combat, decision, buttons) in [
        (Combat::Original, 12, 0),
        (Combat::Coward, 85, 0),
        (Combat::Reckless, 40, 0x80),
        (Combat::Cautious, 30, 0x4002),
        (Combat::Flanker, 30, 0x8002),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 15, 1, 149.);
        m.practice.behavior.enabled = true;
        m.practice.behavior.combat = combat;
        m.total_count = if combat == Combat::Cautious { 47 } else { 3 };
        let guard = roster.get_mut(1).unwrap();
        guard.state.behavior_time = 50;
        let c = &mut guard.unit.actor;
        c.step = 4;
        c.think = 0;
        c.behavior_step = 10;
        c.flags &= !0x30000;
        for n in 0..2 {
            let c = &mut roster.get_mut(1).unwrap().unit.actor;
            c.target_distance = 149.;
            c.flags |= 0x80000000;
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let e = roster.get(1).unwrap();
            if n == 0 {
                assert_eq!(e.unit.actor.behavior_step, decision, "{combat:?}");
            } else {
                assert_eq!(e.state.buttons, buttons, "{combat:?}");
            }
            m.total_count += 1;
        }
    }

    let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 15, 1, 535.);
    let inventory = roster.get(1).unwrap().unit.actor.inventory.count(10003);
    m.practice.behavior.combat = Combat::Watchman;
    m.practice.behavior.watchman_shuriken = true;
    for (tick, enabled, throws) in [
        (0, true, true),
        (119, true, false),
        (120, true, true),
        (240, false, false),
        (241, true, true),
        (400, true, false),
    ] {
        m.total_count = tick;
        m.practice.behavior.enabled = enabled;
        let guard = roster.get_mut(1).unwrap();
        guard.state.behavior_time = 50;
        let c = &mut guard.unit.actor;
        c.change_action(1);
        c.step = 4;
        c.think = 0;
        c.behavior_state = 17;
        c.behavior_step = 10;
        c.flags = (c.flags | 0x80008000) & !0x30000;
        c.target_distance = 535.;
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        assert_eq!(
            roster.get(1).unwrap().unit.actor.action == 0x61,
            throws,
            "field {tick}"
        );
        if throws {
            for _ in 0..55 {
                m.total_count += 1;
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
            }
        }
    }
    assert_eq!(
        m.items
            .items
            .iter()
            .filter(|item| item.code == 10003)
            .count(),
        3
    );
    assert_eq!(
        roster.get(1).unwrap().unit.actor.inventory.count(10003),
        inventory
    );
}
