use super::*;
use tenchu_kurenai::{
    combat::{Opponent, Strike},
    mission::HitEvent,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_death_ticks() {
    fixture(|stage, data, _, control| {
        for (side, revive) in [(1.0, false), (-1.0, false), (-1.0, true)] {
            let mut mission = Mission::new(0, 1);
            let mut start = stage.start;
            start.yaw = 0.0;
            let mut player = Player::new(data, start).unwrap();
            mission.register_player(&mut player.actor);
            if revive {
                player.actor.inventory.add(10036, 1);
            }
            let pos = player.actor.position + Vec3::Z * side * 80.0;
            mission.combat.targets.push(Opponent {
                id: 11,
                category: 1000,
                position: pos,
                stage_position: pos,
                life: 100.0,
                strike: Strike {
                    id: 1,
                    flags: 1,
                    damage: 200.0,
                    hits: [
                        Hit::Sphere {
                            center: player.actor.position,
                            radius: 20.0,
                        },
                        Hit::None,
                    ],
                    ..Default::default()
                },
                ..Default::default()
            });
            let port = Port::default();
            let (motion, removed, end, camera, expected_draws) = if side > 0.0 {
                (19, 71, 199, 34, 3)
            } else {
                (21, 94, if revive { 243 } else { 245 }, 36, 4)
            };
            let mut draws = 0;
            for tick in 0..=end {
                mission.combat.contacts(0);
                player
                    .tick(data, stage, &port, control, &mut mission, &mut || {
                        draws += 1;
                        0
                    })
                    .unwrap();
                mission.tick_items(stage, data, &mut player, &mut || 0);
                let c = &player.actor;
                assert_eq!(c.motion, motion);
                assert_eq!(mission.combat.players[0].is_some(), tick < removed);
                assert_eq!(c.life, 0.0);
                assert_eq!(c.action, if tick == end && revive { 0x65 } else { 0x20 });
            }
            assert_eq!(draws, expected_draws);
            let cameras: Vec<_> = mission
                .hit_events
                .iter()
                .filter_map(|e| match e {
                    HitEvent::TechCamera { mode, .. } => Some(*mode),
                    _ => None,
                })
                .collect();
            assert_eq!(
                cameras,
                if revive {
                    vec![camera]
                } else {
                    vec![camera, 41]
                }
            );
            assert_eq!(player.actor.time, if revive { 0 } else { 100 });
            assert_eq!(player.actor.inventory.count(10036), 0);
            assert_eq!(player.actor.action, if revive { 0x65 } else { 0x20 });
            assert!(mission.combat.players[0].is_none());
            assert!(
                mission
                    .hit_events
                    .iter()
                    .any(|e| matches!(e, HitEvent::GroundEffect { kind: 55, .. }))
            );
            if revive {
                mission.combat.targets[0].strike = Strike::default();
                for _ in 0..370 {
                    mission.combat.contacts(0);
                    player
                        .tick(data, stage, &port, control, &mut mission, &mut || 0)
                        .unwrap();
                    mission.tick_items(stage, data, &mut player, &mut || 0);
                }
                assert_eq!((player.actor.action, player.actor.life), (1, 100.0));
                assert!(mission.items.items.is_empty());
                assert!(mission.combat.players[0].is_some());
            }
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_death_drops() {
    fixture(|stage, data, mut player, mut control| {
        let mut mission = Mission::new(0, 1);
        control.port = 1;
        let c = &mut player.actor;
        c.life = 0.0;
        c.definition = 0xb;
        c.kaiden_points = 3;
        c.inventory.add(0x2713, 2);
        c.inventory.add(0x2742, 1);
        c.inventory.add(0x274d, 1);
        c.inventory.add(0x276b, 1);
        c.inventory.add(0x2771, 1);
        c.change_action(0x20);
        let mut drops = Vec::new();
        for tick in 0..240 {
            player
                .tick(
                    data,
                    stage,
                    &Port::default(),
                    control,
                    &mut mission,
                    &mut || 0,
                )
                .unwrap();
            for e in mission.hit_events.drain(..) {
                if let HitEvent::Drop { item, points, .. } = e {
                    drops.push((tick, item, points));
                }
            }
            if player.actor.time == 100 {
                break;
            }
        }
        let first = drops[0].0;
        assert_eq!(
            drops,
            [
                (first, 0x277b, 3),
                (first + 1, 0x2713, 0),
                (first + 2, 0x2713, 0),
                (first + 3, 0x2771, 0)
            ]
        );
        assert_eq!(player.actor.inventory.active().len(), 3);
        assert_eq!(mission.enemies.dead, 1);
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_substitution() {
    fixture(|stage, data, _, control| {
        for human in [true, false] {
            let mut mission = Mission::new(0, 1);
            let mut player = Player::new(data, stage.start).unwrap();
            mission.register_player(&mut player.actor);
            let start = player.actor.position;
            let c = &mut player.actor;
            c.leave_hit_list(&mut mission.combat, true);
            c.life = 0.0;
            if human {
                mission.combat.targets.push(Opponent {
                    id: 11,
                    category: 1000,
                    position: start - Vec3::Z * 80.0,
                    ..Default::default()
                });
                c.damage.last_source = Some(11);
                c.damage.last_category = 1000;
            }
            c.change_action(0x65);
            let restore = if human { 208 } else { 210 };
            let mut hits = Vec::new();
            for tick in 0..=restore + 149 {
                mission.combat.contacts(0);
                player
                    .tick(
                        data,
                        stage,
                        &Port::default(),
                        control,
                        &mut mission,
                        &mut || 0,
                    )
                    .unwrap();
                mission.tick_items(stage, data, &mut player, &mut || 0);
                let c = &player.actor;
                let item = mission.items.items.first();
                assert_eq!(mission.combat.players[0].is_some(), tick >= restore);
                assert_eq!(c.action_flags & 0x100 != 0, (18..restore).contains(&tick));
                if (18..restore).contains(&tick) {
                    assert!(!player.weapons.primary.visible);
                }
                if tick == restore {
                    assert_eq!(
                        (c.step, c.motion, c.previous_life, c.life),
                        (7, 0x49, 0.0, 100.0)
                    );
                    assert_eq!(mission.player_life.current, 100.0);
                    let offset = if human {
                        Vec3::new(-200.0, 0.0, -80.0)
                    } else {
                        Vec3::Y
                    };
                    assert_eq!(c.position - start, offset);
                    assert!(player.weapons.primary.visible);
                    assert!(player.effects.contains(&Effect::Fade {
                        kind: 0,
                        frames: 10
                    }));
                }
                assert_eq!(c.action, if tick < restore + 16 { 0x65 } else { 1 });
                assert_eq!(item.is_none(), tick == restore + 149);
                if let Some(i) = item
                    && let Some(o) = mission.combat.object(Some(i.id))
                    && matches!(o.strike.hits[0], Hit::Cylinder { .. })
                {
                    hits.push(tick);
                }
            }
            assert_eq!(hits, (2..=90).step_by(4).collect::<Vec<_>>());
            assert!(!mission.score.no_items);
            assert_eq!(mission.combat.targets.len(), usize::from(human));
            assert!(matches!(
                mission.combat.players[0].as_ref().unwrap().body,
                Hit::Cylinder { .. }
            ));
        }
    });
}
