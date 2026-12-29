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
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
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
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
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
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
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
    roster.tick_master(&data, &mut m, &p.actor).unwrap();
    assert_eq!(
        (m.master.grace, m.master.previous, m.pending_precaution),
        (14, 17, 1)
    );
    m.pending_precaution = 12;
    roster.tick_master(&data, &mut m, &p.actor).unwrap();
    assert_eq!(
        (m.master.precaution, m.master.frames, m.master.level),
        (12, 960, 5)
    );
    p.actor.status = 0x38;
    roster.tick_master(&data, &mut m, &p.actor).unwrap();
    assert_eq!((m.master.precaution, m.master.frames), (12, 959));
    p.actor.status = 0x20;
    roster.tick_master(&data, &mut m, &p.actor).unwrap();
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
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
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
            roster.apply_responses(&mut m, 0);
            if tick >= 65 {
                let e = roster.get_mut(0).unwrap();
                e.tick(&data, &stage, &mut p, &mut m, &mut || 0).unwrap();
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
