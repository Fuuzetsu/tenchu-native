use super::*;
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_kurenai::{
    Stage,
    enemy::Roster,
    mission::{GameMode, HitEvent, Mission},
    player::{Player, Resources},
};

fn fixture(
    assets: &Assets<impl ReadAt>,
    stage: &Stage,
    hero: Hero,
    offsets: &[Vec3],
) -> (Resources, Player, Mission, Roster) {
    let mut data = Resources::load(assets, hero).unwrap();
    let mut start = stage.start;
    start.yaw = 0.;
    start.position[1] = Ground::new(stage).height(start.position.into()).y;
    let mut p = Player::new(&data, start).unwrap();
    let mut m = Mission::new(0, 1);
    m.register_player(&mut p.actor);
    let mut layout = assets.enemy_layout(0, 0).unwrap();
    layout.initial = offsets.len();
    for (row, offset) in layout.placements.iter_mut().zip(offsets.iter().rev()) {
        row.selector = 15;
        row.guard_mode = 17;
        row.position = (p.actor.stage_position + *offset).extend(1.).into();
        row.yaw_degrees = 0;
    }
    data.load_enemies(assets, &layout).unwrap();
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    for _ in 0..2 {
        roster
            .initialize(&data, stage, &mut m, |_| true, &mut || 0)
            .unwrap();
    }
    (data, p, m, roster)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stealth_search() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    for hero in [Hero::Rin, Hero::Ayame] {
        let (data, mut p, mut m, _) =
            fixture(&assets, &stage, hero, &[-Vec3::Z * 175., Vec3::X * 100.]);
        // At -π the strict forward cone includes the guard exactly to
        // the right. A single unit towards the rear takes him outside.
        p.actor.rotation.y = -PI;
        let side = p.stealth_target(&data, &stage, &m).unwrap();
        assert_eq!((side.id, side.technique), (0x100, 3));
        m.combat.targets[1].stage_position.z -= 1.;
        assert!(p.stealth_target(&data, &stage, &m).is_none());
        m.combat.targets[1].stage_position.z += 1.;
        p.actor.rotation.y = 0.;
        for (yaw, technique) in [(0., 4), (PI, 1), (-FRAC_PI_2, 2), (FRAC_PI_2, 3)] {
            m.combat.targets[0].yaw = yaw;
            let first = p.stealth_target(&data, &stage, &m).unwrap();
            assert_eq!((first.id, first.technique), (0x101, technique));
            let second = p.second_stealth_target(&stage, &m, first).unwrap();
            assert_eq!(
                (
                    second.id,
                    second.player_motion,
                    second.first_motion,
                    second.second_motion
                ),
                (0x100, 0xaa, 0xa7, 0xab)
            );
        }
        for (x, z, motion) in [(-100., 0., 0xac), (0., 120., 0xa8)] {
            m.combat.targets[1].stage_position = p.actor.stage_position + Vec3::new(x, 0., z);
            let first = p.stealth_target(&data, &stage, &m).unwrap();
            assert_eq!(
                p.second_stealth_target(&stage, &m, first)
                    .unwrap()
                    .player_motion,
                motion
            );
        }
        m.combat.targets[0].stage_position.z -= 1.;
        assert!(p.stealth_target(&data, &stage, &m).is_none());
        m.combat.targets[0].stage_position.z += 1.;
        m.combat.targets[0].stage_position.y += 10.;
        let first = p.stealth_target(&data, &stage, &m).unwrap();
        assert_eq!(first.technique, 6);
        assert!(p.second_stealth_target(&stage, &m, first).is_none());
        m.combat.targets[0].stage_position.y -= 10.;
        p.actor.action_flags |= 4;
        p.actor.stage_position.y -= 250.;
        let first = p.stealth_target(&data, &stage, &m).unwrap();
        assert_eq!(first.technique, 5);
        assert_eq!(
            p.second_stealth_target(&stage, &m, first)
                .unwrap()
                .player_motion,
            0xb0
        );
        p.actor.stage_position.y -= 1.;
        assert!(p.stealth_target(&data, &stage, &m).is_none());
        p.actor.stage_position.y += 251.;
        p.actor.action_flags = 0;
        m.master.precaution = 17;
        assert!(p.stealth_target(&data, &stage, &m).is_none());
        m.master.precaution = 13;
        m.mode = GameMode::Survival;
        assert!(p.stealth_target(&data, &stage, &m).is_none());
        m.mode = GameMode::Story;
        p.actor.status = 0x80;
        assert!(p.stealth_target(&data, &stage, &m).is_none());
        p.actor.status = 0;
        for i in 0..6 {
            m.tick_stealth_indicator(&p, &data, &stage, i == 5);
        }
        assert_eq!((m.stealth.timer, m.stealth.opacity), (6, 1.));
        assert_eq!(m.hit_events, [HitEvent::SimpleEffect(51)]);
        m.stealth.enabled = false;
        m.tick_stealth_indicator(&p, &data, &stage, true);
        assert_eq!((m.stealth.timer, m.stealth.opacity), (0, 0.9));
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stealth_landing_memory() {
    use tenchu_assets::kurenai::collision::{Face, Group, Sphere};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    let (data, mut p, mut m, _) = fixture(
        &assets,
        &stage,
        Hero::Rin,
        &[Vec3::Z * (-165.), Vec3::new(120., -40., -5.)],
    );
    p.actor.action_flags |= 4;
    p.actor.stage_position.y -= 120.;
    let first = p.stealth_target(&data, &stage, &m).unwrap();
    assert_eq!((first.id, first.technique), (0x101, 5));
    // A vertical panel blocks the first candidate after the landing probe.
    let center = p.actor.position - Vec3::Z * 80.;
    let sphere = Sphere {
        center: center.into(),
        radius: 1200.,
    };
    stage.groups = vec![Group {
        flags: 0,
        object: 0,
        index: 0,
        minimum: (center - Vec3::splat(1200.)).into(),
        maximum: (center + Vec3::splat(1200.)).into(),
        origin: center.into(),
        sphere,
        faces: vec![Face {
            vertices: [[-600., 600., 0.], [600., 600., 0.], [0., -600., 0.]]
                .map(|v| (center + Vec3::from(v)).into()),
            flags: 0x800000,
            plane_offset: center.z,
            normal_squared: 1.,
            normal: Vec3::NEG_Z.into(),
            sphere,
        }],
    }];
    let next = p.stealth_target(&data, &stage, &m).unwrap();
    assert_eq!((next.id, next.technique), (0x100, 5));
    m.combat.targets.remove(0);
    let alone = p.stealth_target(&data, &stage, &m).unwrap();
    assert_eq!(
        (alone.id, alone.technique, alone.floor),
        (0x100, 6, next.floor)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stealth_entry() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let offsets = [-Vec3::Z * 140., Vec3::X * 120.];
    for (count, frames, prior, expected, points) in [
        (1, 5, false, (1, 10, 0x4d), 2),
        (1, 6, false, (1, 0, 0x4d), 1),
        (2, 5, false, (2, 15, 0x57), 3),
        (2, 6, true, (0, 0, 0x57), 1),
    ] {
        let (data, mut p, mut m, mut roster) =
            fixture(&assets, &stage, Hero::Ayame, &offsets[..count]);
        m.stealth.timer = frames;
        p.model.shapes[2].set(3, 0.);
        for slot in 0..count {
            roster.get_mut(slot).unwrap().unit.model.shapes[1].animate(5, true);
        }
        if prior {
            let c = &mut roster.get_mut(0).unwrap().unit.actor;
            c.action_flags2 |= 0x100000000;
            c.update_contact(&mut m.combat, false);
        }
        m.game.shift_locks = 1;
        let mut rolls = 0;
        assert!(p.start_stealth(&data, &stage, &mut m, &mut || {
            rolls += 1;
            0
        }));
        assert_eq!(
            (m.score.stealth_kills, m.score.extra_stealth, p.actor.action),
            expected
        );
        assert_eq!(rolls, count);
        let hand = p.model.shapes[2];
        assert_eq!((hand.source, hand.target, hand.step), (3, 0, 1.));
        assert_eq!(m.game.shift_locks, 2);
        assert_eq!(m.evaluation.stealth_kills, 0);
        assert!(m.game.timer_stopped);
        assert!(p.stealth_target(&data, &stage, &m).is_none());
        assert_eq!(
            m.hit_events.contains(&HitEvent::SimpleEffect(52)),
            frames < 6
        );
        roster.apply_responses(&data, &mut m, 0).unwrap();
        for slot in 0..count {
            let e = roster.get(slot).unwrap();
            let c = &e.unit.actor;
            assert_eq!(
                (c.life, c.action, c.kaiden_points, c.think),
                (0., expected.2 + 1, points, 6)
            );
            let mouth = e.unit.model.shapes[1];
            assert_eq!((mouth.animation, mouth.flags & 5), (2, 1));
            assert_eq!(c.action_flags2 & 0x100000000 != 0, !prior || slot == 0);
            assert!(c.body_disabled && c.previous_life > 0.);
            assert_eq!(c.damage.target_motions, Some(1));
            assert_eq!(c.damage.source, Some(p.actor.id));
        }
        roster.tick_stealth_event(&data, &p, &mut m, false).unwrap();
        assert!(m.hit_events.contains(&HitEvent::StealthBlur(64)));
        if count == 1 {
            p.actor.change_action(1);
        } else {
            p.actor.action_flags &= !0x200;
        }
        roster.tick_stealth_event(&data, &p, &mut m, false).unwrap();
        assert!(m.hit_events.contains(&HitEvent::KillTechCamera(0)));
        if count == 1 {
            let c = &roster.get(0).unwrap().unit.actor;
            assert_eq!((c.action, c.motion), (0x21, 0x43));
            roster.tick_stealth_event(&data, &p, &mut m, false).unwrap();
            assert!(m.hit_events.contains(&HitEvent::StealthFlash));
            assert_eq!(m.game.shift_locks, 2);
        }
        roster.tick_stealth_event(&data, &p, &mut m, false).unwrap();
        assert!(m.stealth.event.is_none());
        assert!(!m.game.timer_stopped);
        assert_eq!(m.game.shift_locks, 1);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stealth_single() {
    use tenchu_kurenai::input::{CIRCLE, Pad, Port, SQUARE};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    for hero in [Hero::Rin, Hero::Ayame] {
        use tenchu_kurenai::practice::StealthStyle::*;
        let ordinary = [
            (PI, 0.),
            (0., 0.),
            (-FRAC_PI_2, 0.),
            (FRAC_PI_2, 0.),
            (0., 120.),
            (0., 20.),
            (0., 0.),
            (0., 0.),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (yaw, height))| (i, yaw, height, Approach));
        // Reuse the complete pair, camera, effect and recovery checks
        // with an approach different from the selected animation.
        let overrides = [
            (0, 0., 0., Front),
            (1, PI, 0., Back),
            (2, 0., 0., Left),
            (3, 0., 0., Right),
            (4, 0., 0., FromAbove),
            (5, 0., 0., Uneven),
            (4, 0., 120., Front),
            (5, 0., 20., Back),
        ];
        for (i, yaw, height, style) in ordinary.chain(overrides) {
            let (data, mut p, mut m, mut roster) =
                fixture(&assets, &stage, hero, &[-Vec3::Z * 140.]);
            m.practice.actions.stealth_style = style;
            let enemy = &mut roster.get_mut(0).unwrap().unit;
            enemy.actor.rotation.y = yaw;
            enemy.model.set_direction(enemy.actor.rotation);
            enemy.actor.update_contact(&mut m.combat, false);
            m.combat.poses.get_mut(&enemy.actor.id).unwrap().rotation.y = yaw;
            p.actor.stage_position.y -= height;
            p.actor.position = p.actor.stage_position;
            p.model.set_position(p.actor.position);
            if height == 120. {
                p.actor.action_flags |= 4;
            }
            m.stealth.timer = 6;
            assert!(p.start_stealth(&data, &stage, &mut m, &mut || 0));
            if style != Approach {
                let credit = match (yaw, height) {
                    (_, 120.) => 4,
                    (_, 20.) => 5,
                    (PI, _) => 0,
                    _ => 3,
                };
                assert_eq!(m.score.stealth_types[credit], 1, "{hero:?} {style:?}");
            }
            roster.apply_responses(&data, &mut m, 0).unwrap();
            let mut port = Port::default();
            let mut active_frame = None;
            let mut effect = false;
            let mut done = false;
            let mut victim_motions = Vec::new();
            let mut camera = tenchu_kurenai::camera::Camera::new(&p, &data.camera);
            // The motion fixtures count actor ticks. Let group 3 finish any
            // intervening pauses before dispatching another actor tick.
            for tick in 1..=600 {
                for _ in 0..180 {
                    if m.game.player_pauses == 0 {
                        break;
                    }
                    m.stealth.tick_early(&mut m.game, &port, Default::default());
                    m.stealth.tick_negate(&mut m.game, &p, &roster);
                    m.stealth.tick_cuts(&mut m.game, &port, Default::default());
                }
                assert_eq!(m.game.player_pauses, 0);
                m.hit_events.clear();
                m.combat.contacts(0);
                roster.tick_stealth_event(&data, &p, &mut m, false).unwrap();
                let buttons = match i {
                    6 if tick == 8 => CIRCLE,
                    7 if p.actor.drop_step == 1 => SQUARE,
                    0..=5 if p.actor.drop_step == 1 && p.motion_event < 0 => SQUARE,
                    _ => 0,
                };
                port.update(Pad {
                    buttons,
                    ..Default::default()
                });
                let before = m.particles.tasks.len();
                p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
                    .unwrap();
                let mut layers = Vec::new();
                for event in &p.events {
                    if let tenchu_assets::kurenai::sequence::Event::Hit { kind, .. } = *event {
                        assert!(
                            super::audio_tests::actor_sounds(&m, p.actor.id)
                                .contains(if kind == 0 { &46 } else { &45 })
                        );
                        if kind != 55 {
                            layers.extend(341u16..=346);
                        }
                    }
                }
                let spawned = m.particles.tasks[before..]
                    .iter()
                    .filter_map(|task| match task {
                        tenchu_kurenai::particles::Task::Animation(a)
                            if (341..=346).contains(&a.kind) =>
                        {
                            Some(a.kind)
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert_eq!(spawned, layers);
                roster.apply_responses(&data, &mut m, 0).unwrap();
                roster
                    .tick_enemy(0, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                let c = &roster.get(0).unwrap().unit.actor;
                camera
                    .tick(
                        (&p, &roster),
                        &data.camera,
                        &stage,
                        &port,
                        &mut m,
                        &mut || 0,
                    )
                    .unwrap();
                if victim_motions.last() != Some(&c.motion) {
                    victim_motions.push(c.motion);
                }
                if tick == 1 {
                    let technique = [0, 1, 2, 3, 5, 4, 1, 1][i];
                    assert_eq!(p.actor.action, 0x4b + 2 * [0, 1, 2, 3, 4, 5, 1, 1][i]);
                    assert_eq!(c.action, p.actor.action + 1);
                    assert_eq!(p.model.lod, 0);
                    assert_eq!(camera.scripted(), m.tech_camera_enabled);
                    if m.tech_camera_enabled {
                        assert!(m.hit_events.iter().any(|e|matches!(*e,HitEvent::TechCamera{target:Some(0x100),mode,..} if mode==technique+14*u8::from(hero==Hero::Ayame))));
                    }
                }
                if m.hit_events.contains(&HitEvent::SimpleEffect(51)) {
                    active_frame = Some(tick);
                    if i < 6 {
                        assert_eq!((c.kaiden_points, m.score.extra_stealth), (2, 5));
                    }
                }
                if m.hit_events.iter().any(|e| matches!(e, HitEvent::Xray(_))) {
                    assert!(m.game.player_pauses > 0);
                    assert!(m.game.timer_stopped);
                }
                effect |= match hero {
                    Hero::Rin => m
                        .hit_events
                        .contains(&HitEvent::Xray([2, 1, 5, 3, 6, 7, 1, 1][i])),
                    Hero::Ayame => p
                        .events
                        .contains(&tenchu_assets::kurenai::sequence::Event::Neate(30)),
                };
                if i == 6 && tick == 9 {
                    assert_eq!((c.action, c.motion, p.actor.action), (0x21, 0x43, 0x4d));
                }
                if i == 6 && tick == 13 {
                    assert_eq!((p.actor.action, m.game.shift_locks), (1, 1));
                }
                if p.actor.action < 0x4b
                    && c.action == 0x21
                    && c.step >= 1
                    && m.stealth.event.is_none()
                {
                    if i == 6 {
                        assert_eq!(tick, 14);
                    }
                    done = true;
                    break;
                }
            }
            assert!(done, "{hero:?} case {i}");
            assert!(!camera.scripted());
            assert_eq!(m.camera_flags & 4, 0);
            assert_eq!(m.game.shift_locks, 0);
            assert_eq!(m.evaluation.stealth_kills, 1);
            assert_eq!(p.actor.offset_partner, None);
            let frames = match hero {
                Hero::Rin => [93, 65, 179, 116, 87, 89, 0, 65],
                Hero::Ayame => [71, 156, 62, 67, 134, 64, 0, 156],
            };
            assert_eq!(active_frame.unwrap_or(0), frames[i]);
            assert_eq!(effect, i < 6);
            if i == 7 {
                assert_eq!((p.actor.drop_step, m.score.extra_stealth), (6, 0));
            }
            if i == 0 {
                if hero == Hero::Rin {
                    assert_eq!(victim_motions, [157, 244, 182]);
                } else {
                    assert_eq!(victim_motions, [157, 244]);
                }
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stealth_double() {
    use tenchu_kurenai::input::{CIRCLE, Pad, Port, SQUARE};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    // BOH group 234 blocks the rear victim at the default spawn.
    stage.start.position[0] += 300.;
    stage.start.position[2] -= 200.;
    for hero in [Hero::Rin, Hero::Ayame] {
        for (variant, side) in [Vec3::Z, Vec3::X, -Vec3::X, Vec3::X]
            .into_iter()
            .enumerate()
        {
            for jump in [false, true] {
                let (data, mut p, mut m, mut roster) =
                    fixture(&assets, &stage, hero, &[-Vec3::Z * 140., side * 80.]);
                let cancel = variant == 3;
                if cancel {
                    m.practice.actions.stealth_style =
                        tenchu_kurenai::practice::StealthStyle::Front;
                }
                if jump {
                    p.actor.action_flags |= 4;
                    p.actor.stage_position.y -= 120.;
                    p.actor.position = p.actor.stage_position;
                    p.model.set_position(p.actor.position);
                }
                m.stealth.timer = 6;
                assert!(p.start_stealth(&data, &stage, &mut m, &mut || 0));
                let initial = if jump { 174 } else { 166 };
                assert_eq!(p.actor.action, if jump { 0x59 } else { 0x57 });
                roster.apply_responses(&data, &mut m, 0).unwrap();
                for slot in [1, 0] {
                    roster
                        .tick_enemy(slot, &data, &stage, &mut p, &mut m, &mut || 0)
                        .unwrap();
                }
                assert_eq!(roster.get(1).unwrap().unit.actor.motion, initial + 1);
                assert_eq!(roster.get(0).unwrap().unit.actor.step, 0);
                let mut port = Port::default();
                let mut effects = Vec::new();
                let mut finished = false;
                let mut follow = false;
                let mut second_airborne = false;
                for tick in 1..=800 {
                    m.hit_events.clear();
                    m.combat.contacts(0);
                    roster.tick_stealth_event(&data, &p, &mut m, false).unwrap();
                    let buttons = if cancel && tick == 10 {
                        CIRCLE
                    } else if !cancel && p.actor.drop_step == 1 && p.motion_event < 0 {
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
                    for slot in [1, 0] {
                        roster
                            .tick_enemy(slot, &data, &stage, &mut p, &mut m, &mut || 0)
                            .unwrap();
                    }
                    for event in &m.hit_events {
                        if let HitEvent::Ranbu(definition, mode) = event {
                            effects.push((*definition, *mode));
                            let count = m.game.player_pauses;
                            assert!(count > 0);
                            for _ in 0..30 {
                                m.stealth.tick_cuts(
                                    &mut m.game,
                                    &Port::default(),
                                    Default::default(),
                                );
                                assert_eq!(m.game.player_pauses, count);
                            }
                            m.stealth
                                .tick_cuts(&mut m.game, &Port::default(), Default::default());
                            assert_eq!(m.game.player_pauses, count - 1);
                        }
                    }
                    let a = &roster.get(1).unwrap().unit.actor;
                    let b = &roster.get(0).unwrap().unit.actor;
                    if tick == 1 {
                        assert_eq!(p.actor.motion, initial);
                        assert_eq!(
                            b.motion,
                            initial + 3 + 2 * if cancel { 1 } else { variant as i32 }
                        );
                    }
                    if cancel {
                        if tick == 10 {
                            second_airborne = b.action_flags & 4 != 0;
                        }
                        if tick == 11 {
                            assert_eq!((a.action, a.motion), (0x21, 0x43));
                            assert_eq!(b.action == 0x21, !second_airborne);
                        }
                    } else {
                        follow |= p.actor.motion == initial + 2 + 2 * variant as i32;
                    }
                    if m.stealth.event.is_none()
                        && p.actor.action < 0x4b
                        && a.action == 0x21
                        && b.action == 0x21
                    {
                        finished = true;
                        break;
                    }
                }
                assert!(finished);
                assert_eq!(
                    (
                        m.score.stealth_kills,
                        m.evaluation.stealth_kills,
                        m.game.shift_locks
                    ),
                    (2, 1, 0)
                );
                if cancel {
                    assert!(effects.is_empty());
                    assert_eq!(m.score.extra_stealth, 0);
                } else {
                    assert!(follow);
                    let base = 12 * u8::from(hero == Hero::Ayame)
                        + 6 * u8::from(!jump)
                        + variant as u8 * 2;
                    assert_eq!(effects, [(15, base), (15, base + 1)]);
                    assert_eq!(m.score.extra_stealth, 10);
                }
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stealth_controls() {
    use tenchu_kurenai::input::{Pad, Port, R1, SQUARE};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    for (action, enabled, alert, expected) in [
        (1, true, false, 0x4d),
        (1, false, false, 0x33),
        (1, true, true, 0x33),
        (8, true, false, 0x4d),
        (8, false, false, 0x36),
        (0x19, true, false, 0x53),
        (0x19, true, true, 0x32),
    ] {
        let (data, mut p, mut m, mut roster) =
            fixture(&assets, &stage, Hero::Ayame, &[-Vec3::Z * 140.]);
        p.actor.change_action(action);
        m.stealth.enabled = enabled;
        if alert {
            m.master.precaution = 17;
        }
        let mut port = Port::default();
        if action == 0x19 {
            p.actor.position.y -= 150.;
            p.actor.stage_position = p.actor.position;
            p.model.set_position(p.actor.position);
            p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
                .unwrap();
        }
        port.update(Pad {
            buttons: SQUARE | if action == 8 { R1 } else { 0 },
            ..Default::default()
        });
        p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
            .unwrap();
        roster.apply_responses(&data, &mut m, 0).unwrap();
        assert_eq!(p.actor.action, expected, "{action} {enabled} {alert}");
        if !enabled || alert {
            assert!(m.stealth.event.is_none());
            assert!(roster.get(0).unwrap().unit.actor.life > 0.);
            continue;
        }
        assert_eq!(m.score.extra_stealth, 10);
        assert_eq!(p.actor.step, 0);
        roster
            .tick_enemy(0, &data, &stage, &mut p, &mut m, &mut || 0)
            .unwrap();
        assert_eq!(roster.get(0).unwrap().unit.actor.step, 1);
        let mut finished = false;
        for _ in 0..450 {
            port.update(Pad::default());
            m.hit_events.clear();
            m.combat.contacts(0);
            roster.tick_stealth_event(&data, &p, &mut m, false).unwrap();
            p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
                .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(0, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            if m.stealth.event.is_none()
                && p.actor.action == 1
                && roster.get(0).unwrap().unit.actor.action == 0x21
            {
                finished = true;
                break;
            }
        }
        assert!(finished);
        assert_eq!(
            (
                m.evaluation.stealth_kills,
                m.score.extra_stealth,
                m.game.shift_locks
            ),
            (1, 10, 0)
        );
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_carry() {
    use tenchu_kurenai::input::{CIRCLE, Pad, Port, R1};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.position[0] += 300.;
    stage.start.position[2] -= 200.;
    for hero in [Hero::Rin, Hero::Ayame] {
        let (data, mut p, mut m, mut roster) =
            fixture(&assets, &stage, hero, &[Vec3::X * 300., -Vec3::Z * 100.]);
        let body = &mut roster.get_mut(0).unwrap().unit.actor;
        body.life = 0.;
        body.change_action(0x20);
        body.update_contact(&mut m.combat, false);
        for _ in 0..360 {
            m.hit_events.clear();
            roster
                .tick_enemy(0, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            if roster.get(0).unwrap().unit.actor.action_flags2 & 0x40000000 != 0 {
                break;
            }
        }
        let body = &roster.get(0).unwrap().unit.actor;
        let id = body.id;
        assert_eq!(m.combat.corpses.ids().collect::<Vec<_>>(), [id]);
        assert!(m.combat.target(Some(id)).is_none());
        p.actor.position = body.position + Vec3::Z * 30.;
        p.actor.stage_position = p.actor.position;
        p.model.set_position(p.actor.position);
        p.actor.change_action(8);
        roster.get_mut(1).unwrap().state.corpse_memory = 3;
        let mut port = Port::default();
        let walk_end = if hero == Hero::Ayame { 105 } else { 94 };
        for tick in 0..250 {
            p.actor.can_carry = tick > 0;
            let buttons = if tick >= 120 { R1 } else { R1 | CIRCLE };
            port.update(Pad {
                buttons,
                left: if (80..walk_end).contains(&tick) {
                    [255, 127]
                } else {
                    [127, 127]
                },
                ..Default::default()
            });
            m.combat.contacts(0);
            m.hit_events.clear();
            p.tick(&data, &stage, &port, Default::default(), &mut m, &mut || 0)
                .unwrap();
            roster.apply_responses(&data, &mut m, 0).unwrap();
            roster
                .tick_enemy(0, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let c = &roster.get(0).unwrap().unit.actor;
            match tick {
                0 => assert_eq!(p.actor.action, 8),
                1 => {
                    assert_eq!((p.actor.action, c.action, c.motion), (0x40, 0x41, 0xd4));
                    assert_eq!(m.combat.corpses.ids().count(), 0);
                    assert_eq!(roster.get(1).unwrap().state.corpse_memory, 3);
                }
                2 => {
                    assert_eq!(p.actor.offset_partner, Some(id));
                    assert_eq!((p.actor.motion, c.motion), (0xd3, 0xd4));
                    assert_eq!(roster.get(1).unwrap().state.corpse_memory, 2);
                }
                63 => assert_eq!((p.actor.motion, c.motion), (0xd9, 0xda)),
                81..=93 => {
                    assert_eq!((p.actor.motion, c.motion), (0xd7, 0xd8));
                    assert_eq!(c.position, p.actor.position);
                }
                // The longer walk goes over the roof edge before Circle is released.
                104 if hero == Hero::Ayame => {
                    assert_eq!((p.actor.action, c.motion, c.step), (0x19, 0xd6, 5))
                }
                120 if hero == Hero::Rin => {
                    assert_eq!((p.actor.motion, c.motion, c.step), (0xd5, 0xd6, 5))
                }
                _ => (),
            }
        }
        assert_eq!((p.actor.action, p.actor.offset_partner), (8, None));
        assert_eq!(m.combat.corpses.ids().collect::<Vec<_>>(), [id]);
        assert!(m.combat.target(Some(id)).is_none());
        assert_eq!(roster.get(0).unwrap().unit.actor.offset_partner, None);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stealth_atlases() {
    use tenchu_assets::kurenai::{
        hud::HudData,
        ui::{Blend, Quad, RANBU, SOLID, TECHNIQUE},
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    for (episode, hero, partner, offset) in [
        (0, Hero::Rin, Hero::Ayame, 0),
        (17, Hero::Ayame, Hero::Rin, 18),
    ] {
        let textures = assets
            .scene_textures_for(episode, hero, Some(partner))
            .unwrap();
        let slot = |page| Quad::rect(page, [0.; 4], [0.; 4], [128; 4], Blend::Alpha).slot();
        let image = |page| match slot(page) {
            Some(id) => textures.iter().find(|t| t.slot == id).unwrap(),
            None => HudData::texture(&textures, page).unwrap(),
        };
        assert_eq!(slot(SOLID), None);
        assert_eq!(slot(100), Some(100));
        assert_eq!(image(RANBU[0]).id, 5 + offset + u16::from(episode));
        assert_eq!(image(RANBU[1]).id, 23 - offset + u16::from(episode));
        for (i, id) in if offset == 0 { [1, 2] } else { [2, 1] }
            .into_iter()
            .enumerate()
        {
            let name = image(TECHNIQUE[i]);
            assert_eq!((name.id, name.page, name.image.size), (id, 1, [256, 256]));
            assert!(
                name.image
                    .rgba
                    .chunks_exact(4)
                    .any(|p| p[3] > 0 && p[3] < 255)
            );
        }
        assert_eq!(textures.iter().filter(|t| t.slot == 7).count(), 1);
        assert_eq!(textures.iter().filter(|t| t.slot == 8).count(), 1);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stealth_impact_pauses_actors_and_round_trips() -> tenchu_assets::Result<()> {
    use crate::rewind::Recorder;
    use tenchu_kurenai::{
        audio::Event,
        game::Request,
        input::{CIRCLE, Port},
        items::Rack,
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut mission = Mission::new(0, 1);
    mission.mode = GameMode::Direct;
    let mut world = World::load(
        &assets,
        Hero::Ayame,
        0,
        mission,
        0,
        &Rack::from_save([-1; 100]),
    )?;
    let mut port = Port::default();
    let tick = |w: &mut World, port: &Port| w.tick(port, Default::default(), &mut || 0);
    for _ in 0..5 {
        tick(&mut world, &port)?;
    }
    world.mission.stealth_effects = 1;
    tick(&mut world, &port)?;
    assert!(
        world
            .mission
            .game
            .requests
            .contains(&Request::Audio(Event::Sound(0x14)))
    );
    assert_eq!(world.mission.game.player_pauses, 0);
    tick(&mut world, &port)?;
    assert_eq!(world.mission.game.player_pauses, 1);
    let frames = |w: &World| (w.player.model.frame, w.mission.stage_ticks);
    let before = frames(&world);
    let mut checkpoint = Recorder::default();
    world.capture(&mut checkpoint)?;
    let state = checkpoint.finish()?;
    for _ in 0..30 {
        tick(&mut world, &port)?;
        assert_eq!(frames(&world), before);
    }
    tick(&mut world, &port)?;
    assert_eq!(world.mission.game.player_pauses, 0);
    assert!(!world.mission.game.timer_stopped);
    world.restore(state.decode()?)?;
    assert_eq!(world.mission.game.player_pauses, 1);
    port.digital.held = CIRCLE;
    tick(&mut world, &port)?;
    assert_eq!(world.mission.game.player_pauses, 0);
    assert_eq!(world.mission.stage_ticks, before.1);
    tick(&mut world, &port)?;
    assert_eq!(world.mission.stage_ticks, before.1 + 1);
    Ok(())
}
