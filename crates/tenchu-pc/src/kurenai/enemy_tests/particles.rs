use super::*;
use glam::Vec3;
use tenchu_kurenai::{combat::Hit, player::View, projection::Projection};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_sand_throw() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for front in [true, false] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 3, 0x36, 150.);
        m.enemy_control = 1;
        let target = p.actor.position;
        let eye = target + Vec3::Z * 1000.;
        let projection = Projection::player(
            View {
                eye,
                target: if front { target } else { eye + Vec3::Z * 1000. },
                ..Default::default()
            },
            450.,
        );
        let mut trace = vec![];
        let mut heights = vec![];
        let mut draws = 0;
        let mut blinded = None;
        for tick in 1..=155 {
            m.combat.contacts(0);
            m.hit_events.clear();
            p.tick(
                &data,
                &stage,
                &Default::default(),
                Default::default(),
                &mut m,
                &mut || 0,
            )
            .unwrap();
            let a = &roster.get(1).unwrap().unit.actor;
            if a.action == 0x36 {
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
            }
            m.tick_particles(&stage, &data, projection, &mut || {
                draws += 1;
                0
            });
            let tasks = m.particles.tasks.len();
            if trace.last().is_none_or(|&(_, n)| n != tasks) {
                trace.push((tick, tasks));
            }
            for o in m.combat.targets.iter().filter(|o| o.category == 10125) {
                if let Hit::Cylinder { height, .. } = o.strike.hits[0] {
                    heights.push((tick, height));
                }
            }
            if p.actor.action == 0x2a && blinded.is_none() {
                blinded = Some(tick);
            }
        }
        assert_eq!(trace, [(1, 0), (23, 3), (45, 2), (131, 0)]);
        assert_eq!(blinded, Some(24));
        assert_eq!(draws, 1292);
        if front {
            assert_eq!(heights.len(), 42);
            assert_eq!(heights[2], (25, -7.));
            assert_eq!(heights[21], (44, -140.));
            assert_eq!(heights.last(), Some(&(64, -140.)));
        } else {
            assert_eq!(heights.len(), 107);
            assert!(heights.iter().all(|&(_, h)| h == 0.));
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_ground_fire() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for front in [true, false] {
        let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 6, 0x38, 150.);
        m.enemy_control = 1;
        let target = p.actor.position;
        let eye = target + Vec3::Z * 1000.;
        let projection = Projection::player(
            View {
                eye,
                target: if front { target } else { eye + Vec3::Z * 1000. },
                ..Default::default()
            },
            450.,
        );
        let mut trace = vec![];
        let mut sizes = vec![];
        let mut draws = 0;
        let mut health = vec![];
        for tick in 1..=125 {
            m.combat.contacts(0);
            m.hit_events.clear();
            p.tick(
                &data,
                &stage,
                &Default::default(),
                Default::default(),
                &mut m,
                &mut || 0,
            )
            .unwrap();
            if roster.get(1).unwrap().unit.actor.action == 0x38 {
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
            }
            m.tick_particles(&stage, &data, projection, &mut || {
                draws += 1;
                7
            });
            let mut tasks = 0;
            for o in m.combat.targets.iter().filter(|o| o.category == 10126) {
                tasks += 1;
                assert_eq!(o.strike.damage, 8.);
                if let Hit::Cylinder {
                    radius,
                    height: -30.,
                    ..
                } = o.strike.hits[0]
                    && sizes.len() < 8
                {
                    sizes.push((tick, o.strike.id, radius));
                }
            }
            let n = (m.particles.tasks.len(), tasks);
            if trace.last().is_none_or(|&(_, v)| v != n) {
                trace.push((tick, n));
            }
            if health.last().is_none_or(|&(_, v)| v != p.actor.life) {
                health.push((tick, p.actor.life));
            }
        }
        assert_eq!(trace[1], (6, (13, 8)));
        if front {
            // The second contact refreshes the first burning body. Its
            // per-flame random draws share the ground-fire stream.
            assert_eq!(draws, 20050);
            assert_eq!(sizes.len(), 8);
            assert!(sizes.iter().all(|s| s.0 == 33));
            sizes.sort_by_key(|s| s.1);
            assert_eq!(sizes[0].2, 0.5);
            assert!((sizes[1].2 - 2.6103668).abs() < 0.0001);
            assert!(trace.contains(&(66, (10, 0))));
            assert_eq!(trace.last(), Some(&(88, (1, 0))));
            let [tenchu_kurenai::particles::Task::Burning(body)] = m.particles.tasks.as_slice()
            else {
                panic!()
            };
            assert_eq!((body.owner, body.remaining), (p.actor.id, 59));
            assert_eq!(health.len(), 3);
            assert_eq!(health[1].0, 37);
            assert!((health[1].1 - 94.117065).abs() < 0.001);
            assert_eq!(health[2].0, 65);
            assert!((health[2].1 - 87.87803).abs() < 0.001);
        } else {
            assert_eq!(trace.last(), Some(&(88, (0, 0))));
            assert_eq!(draws, 4246);
            assert!(sizes.is_empty());
            assert!(trace.contains(&(87, (8, 0))));
            assert_eq!(health, [(1, 100.)]);
        }
    }
}
