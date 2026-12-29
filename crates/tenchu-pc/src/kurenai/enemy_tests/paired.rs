use super::*;
use std::f32::consts::PI;
use tenchu_kurenai::{
    Stage,
    input::{CIRCLE, Pad, Port},
    player::{Control, View},
};

fn setup(
    assets: &Assets<impl ReadAt>,
    stage: &Stage,
    data: &mut Resources,
    action: i32,
) -> (Player, Mission, Roster) {
    let (p, mut m, mut roster) = attacking_guard(assets, stage, data, 15, action, -60.);
    m.master.precaution = 17;
    m.pending_precaution = 17;
    let c = &mut roster.get_mut(1).unwrap().unit.actor;
    c.update_contact(&mut m.combat, false);
    (p, m, roster)
}

fn start(
    data: &Resources,
    stage: &Stage,
    p: &mut Player,
    m: &mut Mission,
    roster: &mut Roster,
    level: u8,
) -> usize {
    let mut port = Port::default();
    port.update(Pad {
        buttons: CIRCLE,
        left: [127, level],
        ..Default::default()
    });
    let control = Control {
        view: View {
            yaw: PI,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut draws = 0;
    p.tick(data, stage, &port, control, m, &mut || {
        draws += 1;
        0
    })
    .unwrap();
    roster.apply_responses(data, m, 0).unwrap();
    draws
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_grab_selection() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    for hero in [Hero::Rin, Hero::Ayame] {
        let mut data = Resources::load(&assets, hero).unwrap();
        for (action, level, alert, reverse, expected) in [
            (1, 52, 17, false, 0),
            (1, 51, 16, true, 0),
            (1, 51, 17, false, 0x42),
            (1, 0, 17, true, 0x43),
            (5, 0, 17, true, 0x42),
        ] {
            let (mut p, mut m, mut roster) = setup(&assets, &stage, &mut data, action);
            m.master.precaution = alert;
            data.rates.level[1].offset_reversal = 1.;
            data.rates.episode[0].offset_reversal = if reverse { 100. } else { -100. };
            let draws = start(&data, &stage, &mut p, &mut m, &mut roster, level);
            let c = &roster.get(1).unwrap().unit.actor;
            assert_eq!(
                p.actor.action, expected,
                "{hero:?} action {action} level {level} alert {alert}"
            );
            assert_eq!(draws, usize::from(action == 1 && expected != 0));
            if expected != 0 {
                assert_eq!(c.action, 0x85 - expected);
                assert_eq!(c.damage.target, p.actor.damage.target);
                assert_eq!(
                    p.actor.damage.source,
                    Some(if expected == 0x42 { p.actor.id } else { c.id })
                );
                assert_eq!(c.flags & 0x800000 != 0, action == 5);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_player_throws() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    for hero in [Hero::Rin, Hero::Ayame] {
        let mut data = Resources::load(&assets, hero).unwrap();
        for escape in [false, true] {
            let (mut p, mut m, mut roster) = setup(&assets, &stage, &mut data, 1);
            m.enemy_control = 1;
            data.rates.level[1].offset_reversal = 0.;
            data.rates.level[1].offset_escape = 1.;
            data.rates.episode[0].offset_escape = if escape { 100. } else { -100. };
            start(&data, &stage, &mut p, &mut m, &mut roster, 0);
            let mut hits = Vec::new();
            let mut last = 35.;
            let mut finish = None;
            for tick in 0..500 {
                if tick != 0 {
                    m.combat.contacts(0);
                    m.hit_events.clear();
                    p.tick(
                        &data,
                        &stage,
                        &Port::default(),
                        Default::default(),
                        &mut m,
                        &mut || 0,
                    )
                    .unwrap();
                    roster.apply_responses(&data, &mut m, 0).unwrap();
                }
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                let c = &roster.get(1).unwrap().unit.actor;
                if c.life != last {
                    hits.push((tick, c.life));
                    last = c.life;
                }
                if tick == 1 && !escape {
                    assert_eq!(p.actor.offset_partner, Some(c.id));
                }
                if tick == 3 && escape {
                    assert_eq!((p.actor.motion, c.motion), (193, 192));
                }
                if p.actor.action == 1 && c.action == 1 {
                    finish = Some(tick);
                    break;
                }
            }
            assert_eq!(p.actor.offset_partner, None);
            if escape {
                assert_eq!(finish, Some(58));
                assert!(hits.is_empty());
            } else if hero == Hero::Ayame {
                assert_eq!(hits, [(51, 28.), (54, 21.)]);
                assert_eq!(finish, Some(271));
            } else {
                assert_eq!(hits, [(64, 28.)]);
                assert_eq!(finish, Some(225));
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_victim_banks() {
    use tenchu_kurenai::{items::Rack, mission::ActorResponse, world::World};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    // The episode 3 cast lacks bank 70 and episode 1 lacks 71 without
    // the second hero. Use the same flat throw site for both casts.
    for (episode, guard) in [(3, 15), (1, 22)] {
        let mut w = World::load(
            &assets,
            Hero::for_episode(episode).unwrap(),
            0,
            Mission::new(episode.into(), 1),
            0,
            &Rack::from_save([-1; 100]),
        )
        .unwrap();
        w.enable_coop(&assets, 0).unwrap();
        for second in [true, false] {
            let lead = &mut w.data;
            let peer = &mut w.partner.as_mut().unwrap().data;
            let (owner, other) = if second { (peer, lead) } else { (lead, peer) };
            owner.rates.level[1].offset_reversal = 0.;
            owner.rates.level[1].offset_escape = 0.;
            other.rates.level[1].offset_escape = 0.;
            let hero = owner.definition.hero;
            let (mut p, mut m, mut roster) =
                attacking_guard(&assets, &stage, owner, guard, 1, -60.);
            m.master.precaution = 17;
            m.pending_precaution = 17;
            m.enemy_control = 1;
            roster
                .get_mut(1)
                .unwrap()
                .unit
                .actor
                .update_contact(&mut m.combat, false);
            start(owner, &stage, &mut p, &mut m, &mut roster, 0);
            // Isolate the borrowed table from AI target selection. Change
            // callback resources both at selection and in the middle of a clip.
            let banks = |tick: u32| if tick & 1 == 0 { &*other } else { &*owner };
            let end = match (hero, guard) {
                (Hero::Rin, 15) => 225,
                (Hero::Rin, _) => 212,
                (Hero::Ayame, 15) => 271,
                (Hero::Ayame, _) => 258,
            };
            for tick in 0..=end {
                if tick > 0 {
                    m.combat.contacts(0);
                    m.hit_events.clear();
                    p.tick(
                        owner,
                        &stage,
                        &Port::default(),
                        Control::default(),
                        &mut m,
                        &mut || 0,
                    )
                    .unwrap();
                    roster.apply_responses(owner, &mut m, 0).unwrap();
                }
                roster
                    .tick_enemy(1, banks(tick), &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                let unit = &roster.get(1).unwrap().unit;
                let clip = unit.selected_motion;
                if tick == 0 {
                    let expected = if hero == Hero::Rin {
                        (70, 4, 23)
                    } else {
                        (71, 21, 5)
                    };
                    assert_eq!((clip.resource, clip.id, clip.sole), expected);
                } else if tick == 141 && hero == Hero::Ayame {
                    assert_eq!((clip.resource, clip.id, clip.sole), (71, 22, 5));
                }
                assert_eq!(p.actor.action == 1 && unit.actor.action == 1, tick == end);
            }
            let body = &mut roster.get_mut(1).unwrap().unit;
            body.actor.life = 0.;
            m.apply_response(
                &mut body.actor,
                &mut body.model,
                ActorResponse::Carry {
                    source: p.actor.id,
                    definition: p.actor.definition,
                },
            );
            p.actor.change_action(0x40);
            for tick in 0..=64 {
                if tick == 8 {
                    p.actor.change_action(1);
                }
                roster
                    .tick_enemy(1, banks(tick), &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                let unit = &roster.get(1).unwrap().unit;
                let motion = if tick < 8 { 212 } else { 214 };
                assert_eq!(
                    unit.selected_motion,
                    owner.definition.motion(motion, false).unwrap()
                );
                if tick == 64 {
                    assert_eq!((unit.actor.action, unit.actor.step), (0x41, 6));
                }
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_grab_combo() {
    use tenchu_kurenai::input::SQUARE;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    let (mut p, mut m, mut roster) = setup(&assets, &stage, &mut data, 1);
    m.enemy_control = 1;
    data.rates.level[1].offset_reversal = 0.;
    data.rates.level[1].offset_escape = 0.;
    p.actor.abilities |= 12;
    start(&data, &stage, &mut p, &mut m, &mut roster, 0);
    let mut cut = None;
    let mut port = Port::default();
    for tick in 0..=366 {
        if tick != 0 {
            m.combat.contacts(0);
            m.hit_events.clear();
            let left = match tick {
                67 => [0, 127],
                68 | 176 => [127, 0],
                69 => [255, 127],
                70 | 178 => [127, 255],
                _ => [127, 127],
            };
            let buttons = if tick == 71 || tick == 179 {
                CIRCLE
            } else if tick == 288 {
                SQUARE
            } else {
                0
            };
            port.update(Pad {
                buttons,
                left,
                ..Default::default()
            });
            p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
                .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
        }
        roster
            .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        let c = &roster.get(1).unwrap().unit.actor;
        if m.hit_events
            .contains(&tenchu_kurenai::mission::HitEvent::StealthCut(0, 0))
        {
            assert!(cut.replace(tick).is_none());
        }
        match tick {
            71 => assert_eq!(p.matched_commands, 0x1000000),
            91 => assert_eq!((p.actor.motion, c.motion), (188, 189)),
            164 => assert_eq!(c.life, 24.5),
            179 => assert_eq!(p.matched_commands, 0x4000000),
            181 => assert_eq!((p.actor.motion, c.motion), (190, 191)),
            288 => assert_ne!(p.actor.action_flags2 & 0x200000000, 0),
            292 => assert_eq!((c.life, p.actor.action_flags2 & 0x200000000), (0., 0)),
            366 => assert_eq!((p.actor.action, c.action), (1, 0x21)),
            _ => (),
        }
    }
    assert_eq!(cut, Some(292));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_throws() {
    use tenchu_kurenai::input::R1;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    for (id, escape, end, life) in [
        (15, false, 134, 93.),
        (15, true, 59, 100.),
        (18, false, 230, 89.5),
        (30, false, 286, 86.),
        (31, false, 316, 89.5),
        (3, false, 346, 85.3),
        (4, false, 394, 86.),
        (5, false, 372, 93.),
        (10, false, 420, 86.),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, id, 1, -60.);
        m.master.precaution = 17;
        m.pending_precaution = 17;
        m.enemy_control = 1;
        roster
            .get(1)
            .unwrap()
            .unit
            .actor
            .update_contact(&mut m.combat, false);
        data.rates.level[1].offset_reversal = 1.;
        data.rates.episode[0].offset_reversal = 100.;
        start(&data, &stage, &mut p, &mut m, &mut roster, 0);
        let mut port = Port::default();
        for tick in 0..=end {
            if tick != 0 {
                m.combat.contacts(0);
                m.hit_events.clear();
                let buttons = if escape && p.motion_event & 3 == 1 && p.actor.step == 2 {
                    R1
                } else {
                    0
                };
                port.update(Pad {
                    buttons,
                    ..Default::default()
                });
                p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
                    .unwrap();
                roster.apply_responses(&data, &mut m, 0).unwrap();
            }
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            let pair = (p.actor.action, c.action);
            match tick {
                0 => assert_eq!(pair, (0x43, 0x42)),
                3 if escape => assert_eq!(pair, (0x48, 0x49)),
                80 if id == 18 => assert_eq!(
                    (p.actor.motion, p.actor.step, p.actor.action_flags2 & 0x80),
                    (187, 2, 0)
                ),
                81 if id == 18 => {
                    assert_eq!((p.actor.motion, p.actor.action_flags2 & 0x80), (187, 0x80))
                }
                82 if id == 18 => assert_eq!((p.actor.motion, p.actor.step), (188, 3)),
                _ if tick == end => {
                    assert_eq!(pair, (1, 1));
                    assert!((p.actor.life - life).abs() < 0.00001);
                }
                _ => assert_ne!(pair, (1, 1)),
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_reversal_release() {
    use tenchu_kurenai::input::R1;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    for hero in [Hero::Rin, Hero::Ayame] {
        let mut data = Resources::load(&assets, hero).unwrap();
        data.rates.level[1].offset_reversal = 1.;
        data.rates.episode[0].offset_reversal = 100.;
        for (height, press, expected) in [
            (60., 1, (0x43, 0x42)),
            (60., 3, (0x48, 0x49)),
            (61., 1, (0x49, 1)),
            (-61., 1, (0x49, 1)),
        ] {
            let (mut p, mut m, mut roster) = setup(&assets, &stage, &mut data, 1);
            m.enemy_control = 1;
            start(&data, &stage, &mut p, &mut m, &mut roster, 0);
            let id = roster.get(1).unwrap().unit.actor.id;
            let mut port = Port::default();
            for tick in 0..=3 {
                if tick > 0 {
                    m.combat.contacts(0);
                    m.hit_events.clear();
                    if tick == 3 {
                        // The release check reads the partner's model, before
                        // either body is moved or its contact is rewritten.
                        m.combat.poses.get_mut(&id).unwrap().translation.y =
                            p.model.translation.y + height;
                    }
                    port.update(Pad {
                        buttons: if tick >= press { R1 } else { 0 },
                        ..Default::default()
                    });
                    p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
                        .unwrap();
                    roster.apply_responses(&data, &mut m, 0).unwrap();
                }
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
            }
            let other = &roster.get(1).unwrap().unit.actor;
            assert_eq!((p.actor.action, other.action), expected);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_throws() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (id, action, end, life) in [
        (2, 0x42, 423, 89.5),
        (6, 0x42, 305, 86.),
        (7, 0x42, 416, 88.1),
        (2, 0x44, 364, 72.),
        (3, 0x44, 525, 74.8),
        (5, 0x44, 323, 89.5),
        (6, 0x44, 497, 79.),
        (10, 0x44, 377, 88.8),
        (30, 0x44, 285, 86.),
        (2, 0x46, 423, 89.5),
        (5, 0x46, 303, 82.5),
        (10, 0x46, 311, 89.5),
        (9, 0x44, 227, 100.),
        (6, 0x44, 10, 93.),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, id, 1, -60.);
        m.master.precaution = 17;
        m.pending_precaution = 17;
        m.enemy_control = 1;
        let c = &mut roster.get_mut(1).unwrap().unit.actor;
        c.update_contact(&mut m.combat, false);
        if action == 0x42 || id == 9 {
            data.rates.level[1].offset_reversal = 1.;
            data.rates.episode[0].offset_reversal = 100.;
            start(&data, &stage, &mut p, &mut m, &mut roster, 0);
        } else {
            c.strike.id = 1;
            c.strike.flags = if action == 0x44 { 0x240 } else { 0x280 };
            c.update_contact(&mut m.combat, false);
            p.actor.last_hit = Some(c.id);
            p.actor.hit_confirmed = 1;
            assert!(m.damage_hit(
                &mut p.actor,
                &mut p.model,
                &stage,
                0,
                &data.rates,
                &mut || 0
            ));
            roster.apply_responses(&data, &mut m, 0).unwrap();
        }
        let interrupted = end == 10;
        for tick in 0..=end {
            if interrupted && tick == 10 {
                let c = &mut roster.get_mut(1).unwrap().unit.actor;
                c.change_action(1);
                c.update_contact(&mut m.combat, false);
                p.actor.offset_release = 0;
            }
            m.combat.contacts(0);
            m.hit_events.clear();
            p.tick(
                &data,
                &stage,
                &Port::default(),
                Default::default(),
                &mut m,
                &mut || 0,
            )
            .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            let pair = (p.actor.action, c.action);
            if tick == 1 {
                if id == 9 {
                    assert_eq!(pair, (0x44, 0x45));
                    assert_eq!((p.actor.motion, c.motion), (186, 187));
                    assert_eq!(p.actor.damage.target_motions, Some(9));
                } else {
                    assert_eq!(pair, (action + 1, action));
                    assert_eq!(p.actor.damage.target_motions, Some(id.into()));
                }
            }
            if id == 9 && tick == 146 {
                assert_eq!((pair, c.step), ((1, 0x45), 3));
            }
            if (id, action, tick) == (10, 0x44, 273) {
                assert_eq!(c.clash_frames, 20);
            }
            if (id, action, tick) == (6, 0x44, 385) {
                assert_eq!((p.actor.motion, p.actor.step), (158, 3));
            }
            if tick == end {
                if id == 9 {
                    assert_eq!(pair, (1, 0x45));
                    assert_eq!((c.step, c.action_flags), (4, 0x20));
                } else if interrupted {
                    assert_eq!(p.actor.action, 0x2c);
                } else {
                    assert_eq!(pair, (1, 1));
                }
                assert!((p.actor.life - life).abs() < 0.0001);
            } else {
                assert_ne!(pair, (1, 1));
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_jump_counter() {
    use tenchu_kurenai::input::{CROSS, SQUARE};

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    // Ayame connects in flight. Rin's blade reaches the same guard after landing.
    for (hero, previous, counter_tick, action, flags) in [
        (Hero::Ayame, 0, 42, 0x2f, 0x20c0),
        (Hero::Ayame, 0x40001, 42, 0x2f, 0x20c0),
        (Hero::Rin, 0, 48, 0x1f, 0),
    ] {
        let mut data = Resources::load(&assets, hero).unwrap();
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 6, 0x36, -90.);
        m.master.precaution = 17;
        m.pending_precaution = 17;
        m.enemy_control = 1;
        let boss = &mut roster.get_mut(1).unwrap().unit.actor;
        boss.strike.flags = previous;
        boss.update_contact(&mut m.combat, false);
        let mut port = Port::default();
        for tick in 0..=278 {
            let buttons = match tick {
                0..=1 => CROSS,
                25..=34 => SQUARE,
                _ => 0,
            };
            port.update(Pad {
                buttons,
                ..Default::default()
            });
            m.combat.contacts(0);
            m.hit_events.clear();
            p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
                .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let boss = &roster.get(1).unwrap().unit.actor;
            if tick == counter_tick {
                assert_eq!((p.actor.action, boss.action), (action, 0x1e));
                assert_eq!((p.actor.damage.flags, boss.strike.flags), (flags, flags));
                assert_eq!(p.actor.damage.source, Some(boss.id));
            }
            if tick == counter_tick + 1 {
                assert_eq!(p.actor.poison_flags, 0);
            }
        }
        assert_eq!((p.actor.action, p.actor.life), (1, 89.5));
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_hold() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for mode in 0..3 {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 6, 1, -60.);
        let row = &mut roster.layout.placements[2];
        row.selector = 7;
        row.guard_mode = 6;
        row.position = (p.actor.position + glam::Vec3::X * 600.).extend(1.).into();
        data.load_enemies(&assets, &roster.layout).unwrap();
        let slot = roster.add(2, &mut m, &mut || 0).unwrap().unwrap();
        for _ in 0..2 {
            roster
                .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
                .unwrap();
        }
        m.master.precaution = 17;
        m.pending_precaution = 17;
        m.enemy_control = 1;
        roster
            .get(1)
            .unwrap()
            .unit
            .actor
            .update_contact(&mut m.combat, false);
        data.rates.level[1].offset_reversal = 1.;
        data.rates.episode[0].offset_reversal = 100.;
        start(&data, &stage, &mut p, &mut m, &mut roster, 0);
        roster.get_mut(1).unwrap().unit.actor.alternate_grab = true;
        p.actor.alternate_grab = true;
        let mut port = Port::default();
        let release = if mode == 1 { 188 } else { 376 };
        for tick in 0..=release + 69 {
            m.combat.contacts(0);
            m.hit_events.clear();
            if tick == 180 && mode == 2 {
                let ally = &mut roster.get_mut(slot).unwrap().unit.actor;
                ally.strike.id = 77;
                ally.strike.flags = 1;
                ally.strike.damage = 10.;
                ally.update_contact(&mut m.combat, false);
                let target = m.combat.players[0].as_mut().unwrap();
                target.hit_confirmed = 1;
                target.last_hit = Some(ally.id);
            }
            let buttons = if mode == 1 && tick <= release && tick % 4 < 2 {
                CIRCLE
            } else {
                0
            };
            port.update(Pad {
                buttons,
                ..Default::default()
            });
            p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
                .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            let motions = (p.actor.motion, c.motion);
            match tick {
                0 => {
                    assert_eq!(motions, (167, 166));
                    assert_eq!(
                        c.hold_partner,
                        Some(roster.get(slot).unwrap().unit.actor.id)
                    );
                    assert_eq!(
                        (m.master.communication, m.master.communication_frames),
                        (11, 120)
                    );
                }
                75 => {
                    assert_eq!(motions, (171, 170));
                    assert_eq!(c.hold_frames, if mode == 1 { 228 } else { 300 });
                    assert_eq!(p.camera_action, 0x8000);
                }
                76 => assert_eq!(
                    (m.master.communication, m.master.communication_frames),
                    (14, 10)
                ),
                180 if mode == 2 => {
                    assert_eq!(motions, (169, 168));
                    assert_eq!(p.actor.life, 93.);
                }
                222 if mode == 2 => assert_eq!(motions, (171, 170)),
                _ if tick == release => assert_eq!((motions, c.hold_frames), ((171, 172), -1)),
                _ if tick == release + 1 => assert_eq!(motions, (173, 172)),
                _ if tick == release + 69 => assert_eq!((p.actor.action, c.action), (1, 1)),
                _ => (),
            }
        }
    }
}

fn begin_enemy_pair(m: &mut Mission, p: &mut Player, roster: &mut Roster, action: i32) {
    use tenchu_kurenai::mission::ActorResponse;
    let unit = &mut roster.get_mut(1).unwrap().unit;
    let source = unit.actor.id;
    let target = p.actor.id;
    if action == 0x42 {
        let response = |other| ActorResponse::Grapple {
            source,
            target,
            other,
            special: false,
        };
        m.apply_response(
            &mut unit.actor,
            &mut unit.model,
            response(p.actor.definition),
        );
        m.apply_response(&mut p.actor, &mut p.model, response(unit.actor.definition));
    } else {
        m.apply_response(
            &mut unit.actor,
            &mut unit.model,
            ActorResponse::Grab {
                target,
                action,
                by_item: false,
            },
        );
        p.actor.change_action(action + 1);
        p.actor.damage.source = Some(source);
        p.actor.damage.target = Some(target);
        p.actor.damage.target_motions = Some(unit.actor.definition);
        p.actor.damage.owner = Some(source);
    }
    unit.actor.update_contact(&mut m.combat, false);
    p.actor.update_contact(&mut m.combat, true);
    m.enemy_control = 1;
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_creature_bites() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    assert_eq!(data.dog_release.len(), 257);
    for (id, action, effort, timer, release, frames, end) in [
        (32, 0x42, false, 0, 223, 2, 338),
        (32, 0x42, false, 65535, 1215, 18, 1330),
        (33, 0x42, true, 65535, 347, 4, 462),
        (34, 0x42, false, 0, 207, -2, 460),
        (34, 0x42, true, 0, 148, -7, 401),
        (12, 0x44, false, 0, 207, -2, 460),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, id, 1, -60.);
        p.actor.life = 1000.;
        p.actor.maximum_life = 1000.;
        begin_enemy_pair(&mut m, &mut p, &mut roster, action);
        let mut port = Port::default();
        let dog = matches!(id, 32 | 33);
        for tick in 0..=end {
            // Force the same first roll each tick, including the ninth roll
            // that reads past the seven-row dog table on a long struggle.
            m.random = Default::default();
            m.combat.contacts(0);
            m.hit_events.clear();
            port.update(Pad {
                buttons: if effort && tick % 2 == 0 { CIRCLE } else { 0 },
                ..Default::default()
            });
            p.tick(
                &data,
                &stage,
                &port,
                Default::default(),
                &mut m,
                &mut || timer,
            )
            .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || timer)
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            match tick {
                0 => {
                    assert_eq!((p.actor.motion, c.motion), (187, 186));
                    assert_eq!(p.actor.offset_partner, dog.then_some(c.id));
                    assert_eq!(c.offset_partner, dog.then_some(p.actor.id));
                }
                _ if tick == release - 1 => assert_eq!(p.actor.motion, 189),
                _ if tick == release => {
                    assert_eq!((p.actor.motion, c.motion), (191, 190));
                    assert_eq!(p.actor.offset_partner, dog.then_some(c.id));
                    assert_eq!(p.actor.hold_frames, frames);
                }
                _ if dog && tick == release + 1 => {
                    assert_eq!((p.actor.offset_partner, c.offset_partner), (None, None))
                }
                _ if !dog && tick == release + 69 => assert_eq!(p.actor.action, 0x2c),
                _ if tick == end => {
                    assert_eq!((p.actor.action, c.action), (1, 1));
                    assert!(p.actor.life < 1000.);
                }
                _ => assert_ne!((p.actor.action, c.action), (1, 1)),
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_ambush() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    for (id, mask, second, end, down) in [
        (22, false, 145, 201, 67),
        (23, false, 0, 560, 0),
        (24, false, 143, 233, 68),
        (25, false, 145, 201, 67),
        (26, false, 265, 293, 67),
        (27, false, 143, 233, 68),
        (28, false, 145, 201, 67),
        (29, false, 235, 295, 68),
        (30, false, 265, 293, 67),
        (31, false, 143, 233, 68),
        (25, true, 0, 544, 0),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(
            &assets,
            &stage,
            &mut data,
            id,
            1,
            if mask { -60. } else { 80. },
        );
        m.enemy_control = 1;
        m.master.grace = 1;
        m.difficulty = 2;
        if mask {
            begin_enemy_pair(&mut m, &mut p, &mut roster, 0x44);
        } else {
            roster.get_mut(1).unwrap().unit.actor.step = 50;
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
        }
        let mut held = None;
        for tick in 0..=end {
            m.combat.contacts(0);
            m.hit_events.clear();
            let mut control = Control::default();
            control.view.eye = p.actor.position;
            if tick == 54 {
                control.view.eye.y += 2000.;
            }
            p.tick(&data, &stage, &Port::default(), control, &mut m, &mut || 0)
                .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let a = &roster.get(1).unwrap().unit;
            held = held.or(a.item.held);
            if mask {
                m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                    .unwrap();
            }
            let c = &roster.get(1).unwrap().unit.actor;
            let bone = held
                .and_then(|i| m.items.item(i))
                .map_or(0, |item| item.attached_bone);
            if mask {
                match tick {
                    0 => assert_eq!((p.actor.motion, c.motion, bone), (189, 188, 7)),
                    52 => assert_eq!(bone, 7),
                    53 | 54 | 55 | 435 | 541 => {
                        let item = m.items.item(held.unwrap()).unwrap();
                        assert_eq!(
                            (bone, item.hit_target, item.visible),
                            (11, Some(p.actor.id), tick != 54)
                        );
                    }
                    542 => {
                        assert_eq!((p.actor.action, c.action), (1, 1));
                        assert_ne!(m.items.item(held.unwrap()).unwrap().body.flags & 8, 0);
                    }
                    544 => assert_eq!(bone, 0),
                    _ => (),
                }
            } else if id == 23 {
                // The strike callback selects an absent clip and never
                // receives a completion bit with an initially clear model.
                assert_eq!((p.actor.action, p.actor.motion), (0x4e, 189));
                assert_ne!(p.model.flags & 0x80000000, 0);
                assert!(p.model.bone_position(1).is_finite());
                if tick == 57 {
                    assert_eq!(c.action, 1);
                }
            } else if tick == 0 {
                assert_eq!((p.actor.action, c.action), (0x4e, 0x4d));
                assert_eq!((p.actor.motion, c.motion), (155, 154));
            } else if tick == second {
                assert_eq!((p.actor.motion, p.actor.step), (156, 3));
            } else if tick == end {
                assert_eq!((p.actor.action, c.action), (0x21, 1));
                assert_eq!((p.actor.motion, p.actor.life), (down, 0.));
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_clashes() {
    use tenchu_assets::kurenai::sequence::Attack;
    use tenchu_kurenai::{input::SQUARE, mission::HitEvent};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    let attack = Attack {
        slot: 0,
        shape: 1,
        radius: 10,
        height: 0,
        damage: 1,
        impact: 0,
        offset: [0; 3],
        flags: 0x100000,
        bones: [0; 2],
    };
    for (height, expected) in [(3., 0), (3.01, 0x100000)] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 15, 1, -110.);
        let enemy = &mut roster.get_mut(1).unwrap().unit;
        p.actor.strike.slots[0] = Some(attack);
        p.actor.strike.flags = attack.flags;
        enemy.actor.strike = p.actor.strike;
        enemy.actor.position.y = p.actor.position.y + height;
        enemy.actor.update_contact(&mut m.combat, false);
        m.random = Default::default();
        p.tick(
            &data,
            &stage,
            &Port::default(),
            Default::default(),
            &mut m,
            &mut || 65535,
        )
        .unwrap();
        roster.apply_responses(&data, &mut m, 0).unwrap();
        assert_ne!(p.actor.action, 0x4a);
        assert_eq!(
            roster.get(1).unwrap().unit.actor.strike.flags & 0x100000,
            expected
        );
    }
    for (presses, follow, end) in [
        (0, false, 224),
        (5, false, 224),
        (5, true, 147),
        (0, true, 150),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 15, 1, -110.);
        m.enemy_control = 1;
        let enemy = &mut roster.get_mut(1).unwrap().unit;
        for a in [&mut p, &mut *enemy] {
            a.actor.strike.slots[0] = Some(attack);
            a.actor.strike.flags = attack.flags;
            a.weapons.attach(&a.actor);
        }
        enemy.actor.update_contact(&mut m.combat, false);
        let mut port = Port::default();
        let won = presses > 0;
        for tick in 0..=end {
            m.combat.contacts(0);
            m.hit_events.clear();
            let buttons = if (tick >= 2 && tick < 2 + presses * 4 && tick % 4 < 2)
                || (tick >= 146 && follow)
            {
                SQUARE
            } else {
                0
            };
            port.update(Pad {
                buttons,
                ..Default::default()
            });
            m.random = Default::default();
            p.tick(
                &data,
                &stage,
                &port,
                Default::default(),
                &mut m,
                &mut || if tick == 122 { 32768 } else { 0 },
            )
            .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            m.random = Default::default();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || {
                    if tick > 122 && follow { 65535 } else { 0 }
                })
                .unwrap();
            m.tick_clash_flash(tick == 5, false);
            let c = &roster.get(1).unwrap().unit.actor;
            let actions = (p.actor.action, c.action);
            match tick {
                0 => assert_eq!(actions, (0x4a, 0x4a)),
                1 => assert_eq!((p.actor.motion, c.motion), (37, 37)),
                121 => assert_eq!(
                    (p.actor.clash.presses, c.clash.presses, p.actor.clash_frames),
                    (presses, 2, 0)
                ),
                122 => {
                    assert_eq!(
                        (p.actor.motion, c.motion, c.clash.outcome),
                        if won { (38, 39, 3) } else { (39, 38, 2) }
                    );
                    assert_eq!((p.actor.offset_partner, c.offset_partner), (None, None));
                }
                138 => assert!(
                    crate::kurenai::audio_tests::actor_sounds(
                        &m,
                        if won { p.actor.id } else { c.id }
                    )
                    .contains(&38)
                ),
                _ if tick == end => assert_eq!(
                    actions,
                    match (follow, won) {
                        (true, true) => (0x33, 0x4a),
                        (true, false) => (0x4a, 0x33),
                        _ => (1, 1),
                    }
                ),
                _ => (),
            }
            if tick <= 15 {
                let flashes: Vec<_> = m
                    .hit_events
                    .iter()
                    .filter_map(|e| {
                        if let HitEvent::ClashFlash(alpha) = e {
                            Some(*alpha)
                        } else {
                            None
                        }
                    })
                    .collect();
                let expected: &[u8] = match tick {
                    0 | 15 => &[],
                    1 => &[255, 255],
                    2 | 3 => &[255],
                    // Pausing at tick 5 repeats the first fade level.
                    4 | 5 => &[230],
                    _ => &[(230 - 25 * (tick - 5)) as u8],
                };
                assert_eq!(flashes, expected);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_rin_aerial_pair() {
    use tenchu_kurenai::mission::HitEvent;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    // The hit on motion 91 only accepts a victim already in the air.
    for (id, action, hp, interrupt, end) in [
        (15, 1, 100., false, 108),
        (15, 0x13, 100., false, 341),
        (15, 0x13, 5., false, 225),
        (15, 0x13, 100., true, 216),
        // Boss 9's ground grab uses the same action IDs with different callbacks.
        (9, 0x13, 100., false, 341),
    ] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, id, action, -120.);
        m.enemy_control = 1;
        m.tech_camera_enabled = true;
        let guard = &mut roster.get_mut(1).unwrap().unit.actor;
        guard.guard.enabled = false;
        guard.life = hp;
        guard.maximum_life = 100.;
        guard.update_contact(&mut m.combat, false);
        p.actor.change_action(0x3d);
        for tick in 0..=end {
            if interrupt && tick == 26 {
                let c = &mut roster.get_mut(1).unwrap().unit.actor;
                c.change_action(1);
                c.update_contact(&mut m.combat, false);
            }
            m.combat.contacts(0);
            m.hit_events.clear();
            p.tick(
                &data,
                &stage,
                &Port::default(),
                Default::default(),
                &mut m,
                &mut || 0,
            )
            .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let enemy = &roster.get(1).unwrap().unit;
            let c = &enemy.actor;
            let pair = (p.actor.action, c.action);
            assert_eq!(
                m.hit_events.iter().any(|event| matches!(
                    event,
                    HitEvent::TechCamera { mode: 31, target: Some(id), .. } if *id == c.id
                )),
                tick == 88 && action == 0x13 && !interrupt
            );
            if action == 1 {
                assert_eq!(c.life, hp);
                assert_ne!(p.actor.action, 0x44);
            } else if tick == 18 {
                assert_eq!(pair, (0x44, 0x45));
                assert_eq!((p.actor.motion, c.motion), (91, 142));
            } else if tick == 19 || tick == 88 && !interrupt {
                let (a, b) = (p.selected_motion, enemy.selected_motion);
                assert_eq!((a.resource, b.resource), (70, 70));
                assert_eq!((a.id, b.id), if tick == 19 { (86, 6) } else { (87, 5) });
            } else if interrupt && tick == 26 {
                assert_eq!(pair, (0x2c, 0x19));
            } else if !interrupt && tick == 87 {
                assert_eq!((p.actor.motion, c.motion), (141, 144));
                assert_eq!(c.life, (hp - 14.).max(0.));
            } else if tick == 224 {
                assert_eq!(c.motion, 183);
            } else if tick == 286 {
                assert_eq!(c.motion, 64);
            }
            if tick == end {
                assert_eq!(pair, (1, if hp == 5. { 0x21 } else { 1 }));
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_last_arcana_victims() {
    use tenchu_kurenai::input::SQUARE;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (id, blocked, hp) in [
        (15, true, 100.),
        (15, false, 100.),
        (15, false, 5.),
        (9, false, 100.),
    ] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, id, 1, -160.);
        m.enemy_control = 1;
        let mut port = Port::default();
        let c = &mut roster.get_mut(1).unwrap().unit.actor;
        c.guard.enabled = blocked;
        c.life = hp;
        c.maximum_life = 100.;
        c.update_contact(&mut m.combat, false);
        p.actor.change_action(0x3d);
        let mut reactions = Vec::new();
        for tick in 0..320 {
            m.combat.contacts(0);
            m.hit_events.clear();
            let buttons = if p.actor.motion == 142 && p.model.index == 15 {
                SQUARE
            } else {
                0
            };
            port.update(Pad {
                buttons,
                ..Default::default()
            });
            p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
                .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            if matches!(c.action, 0x1d | 0x45)
                && reactions
                    .last()
                    .is_none_or(|&(_, motion, _)| motion != c.motion)
            {
                reactions.push((tick, c.motion, c.life as i32));
            }
            if p.actor.action == 1 && matches!(c.action, 1 | 0x21) {
                break;
            }
        }
        let c = &roster.get(1).unwrap().unit.actor;
        let expected: &[_] = if blocked {
            &[(43, 16, 100)]
        } else if hp == 5. {
            &[(43, 144, 0), (59, 145, 0), (115, 19, 0)]
        } else {
            &[
                (43, 144, 93),
                (59, 145, 86),
                (101, 144, 79),
                (115, 145, 72),
                (157, 144, 65),
                (171, 35, 65),
            ]
        };
        assert_eq!(reactions, expected);
        assert_eq!(
            (p.actor.action, c.action),
            (1, if hp == 5. { 0x21 } else { 1 })
        );
        assert_eq!(c.flags & 0x40, 0);
        if id == 9 {
            // OFFSET_SPECIAL installs the boss callback while the Arcana
            // motion table is still present. Put Ayame back in grab range.
            assert_eq!(c.damage.target_motions, Some(1));
            p.actor.position = c.position + glam::Vec3::Z * 60.;
            p.actor.stage_position = p.actor.position;
            p.actor.rotation = glam::Vec3::ZERO;
            p.model.set_position(p.actor.position);
            p.model.set_direction(p.actor.rotation);
            m.master.precaution = 17;
            m.pending_precaution = 17;
            start(&data, &stage, &mut p, &mut m, &mut roster, 0);
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let boss = &roster.get(1).unwrap().unit;
            assert_eq!(
                (p.actor.action, boss.actor.action, boss.actor.motion),
                (0x44, 0x45, 187)
            );
            assert_eq!(
                (boss.selected_motion.resource, boss.selected_motion.id),
                (17, 10)
            );
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_paralysis() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    for hero in [Hero::Rin, Hero::Ayame] {
        let mut data = Resources::load(&assets, hero).unwrap();
        for (distance, precaution, ability) in [
            (-175.01, 7, 0x1000),
            (-150., 8, 0x1000),
            (-150., 7, 0),
            (150., 7, 0x1000),
        ] {
            let (mut p, mut m, mut roster) =
                attacking_guard(&assets, &stage, &mut data, 15, 1, distance);
            p.actor.abilities = ability;
            m.master.precaution = precaution;
            let c = &mut roster.get_mut(1).unwrap().unit.actor;
            c.flags &= !0x8000;
            c.update_contact(&mut m.combat, false);
            start(&data, &stage, &mut p, &mut m, &mut roster, 127);
            assert_eq!(p.actor.action, 0);
        }
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 15, 1, -160.);
        m.master.precaution = 7;
        p.actor.abilities = 0x1000;
        let c = &mut roster.get_mut(1).unwrap().unit.actor;
        c.flags &= !0x8000;
        c.poison_flags = 3;
        c.update_contact(&mut m.combat, false);
        let id = c.id;
        m.enemy_control = 1;
        start(&data, &stage, &mut p, &mut m, &mut roster, 127);
        assert_eq!(p.actor.action, 0x68);
        let e = roster.get(1).unwrap();
        assert_eq!(
            (e.unit.actor.poison_flags, e.unit.actor.behavior_state),
            (0, 1)
        );
        assert_ne!(e.state.placement_flags & 0x400, 0);
        let release = if hero == Hero::Ayame { 71 } else { 73 };
        for tick in 0..=295 {
            if tick == 265 {
                if hero == Hero::Rin {
                    m.master.precaution = 8;
                } else {
                    m.master.noises[0].kind = 2;
                    m.master.noises[0].position = roster.get(1).unwrap().unit.actor.stage_position;
                    m.master.noises[0].range_squared = 2500.;
                }
            }
            if tick > 0 {
                m.combat.contacts(0);
                m.hit_events.clear();
                p.tick(
                    &data,
                    &stage,
                    &Port::default(),
                    Default::default(),
                    &mut m,
                    &mut || 0,
                )
                .unwrap();
                roster.apply_responses(&data, &mut m, 0).unwrap();
            }
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            match tick {
                0 => assert_eq!((p.actor.step, c.action, c.motion), (0, 0x69, 234)),
                1..=3 => assert_eq!(m.items.items.len(), 1 + tick),
                t if t == release => {
                    assert_eq!(m.items.items.len(), 3);
                    assert!(m.items.items.iter().all(|i| i.owner == Some(id)
                        && i.attached_bone == 5
                        && i.body.flags & 0x200000 == 0));
                }
                t if t == release + 4 => {
                    let blades = &m.items.items;
                    assert!(blades.iter().all(|i| i.body.flags & 0x200000 != 0));
                    let center = blades[0].body.position;
                    for blade in &blades[1..] {
                        assert!((blade.body.position.distance(center) - 30.).abs() < 0.01);
                    }
                }
                130..=264 => {
                    assert_eq!((p.actor.action, c.motion, m.items.items.len()), (1, 225, 3))
                }
                265 => assert_eq!(c.motion, 226),
                295 => {
                    assert_eq!(c.action, 5);
                    assert!(m.items.items.is_empty());
                }
                _ => (),
            }
        }
    }
}
