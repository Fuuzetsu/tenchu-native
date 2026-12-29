use super::*;
use tenchu_kurenai::{input::TRIANGLE, mission::HitEvent};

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
                m.tick_items(stage, data, &player, &mut || timer);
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
            let rin = i32::from(data.definition.hero == Hero::Rin);
            match code {
                0x2715 => {
                    assert_eq!(released, Some((32, 1.5)));
                    assert_eq!(
                        bounces,
                        if rin == 1 {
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
                    assert_eq!(released, Some((35 + rin, 24.5)));
                    assert_eq!(bounces, [37 + rin, 46 + rin]);
                    assert_eq!(effects, [(58 + rin, 0x81)]);
                    assert_eq!(hits, (59 + rin..=74 + rin).collect::<Vec<_>>());
                    assert_eq!(end, 76 + rin);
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
                m.tick_items(stage, data, &player, &mut || 0);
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
