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
    for hero in [Hero::Ayame, Hero::Rin] {
        let (data, mut p, mut m, _) =
            fixture(&assets, &stage, hero, &[-Vec3::Z * 175., Vec3::X * 100.]);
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
        Hero::Ayame,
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
            fixture(&assets, &stage, Hero::Rin, &offsets[..count]);
        m.stealth.timer = frames;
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
        assert_eq!(m.game.shift_locks, 2);
        assert_eq!(m.evaluation.stealth_kills, 0);
        assert!(p.stealth_target(&data, &stage, &m).is_none());
        assert_eq!(
            m.hit_events.contains(&HitEvent::SimpleEffect(52)),
            frames < 6
        );
        roster.apply_responses(&mut m, 0);
        for slot in 0..count {
            let e = roster.get(slot).unwrap();
            let c = &e.unit.actor;
            assert_eq!(
                (c.life, c.action, c.kaiden_points, c.think),
                (0., expected.2 + 1, points, 6)
            );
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
        assert_eq!(m.game.shift_locks, 1);
    }
}
