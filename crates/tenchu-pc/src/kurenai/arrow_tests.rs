#[path = "arrow_tests/breakable.rs"]
mod breakable;
use super::*;
use tenchu_kurenai::{
    input::TRIANGLE,
    mission::HitEvent,
    particles::{Layer, Task},
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_arrows() {
    for code in [0x2765, 0x274d] {
        for hold in [1, 45, -1] {
            fixture(|stage, data, mut player, mut control| {
                let mut m = Mission::new(0, 1);
                let mut port = Port::default();
                player.actor.inventory.add(code, 1);
                control.view.eye = player.actor.position - Vec3::Y * 120.;
                control.view.target = control.view.eye + Vec3::new(2., 1., 5.) * 100.;
                m.register_player(&mut player.actor);
                let fire = code == 0x274d;
                let mut hit = vec![];
                let mut launch = None;
                let mut blast = None;
                let mut restore = None;
                let mut self_damage = None;
                let mut draws = 0;
                let mut layers = vec![];
                for tick in 0..300 {
                    m.combat.contacts(0);
                    m.hit_events.clear();
                    port.update(Pad {
                        buttons: if tick < hold || (hold < 0 && tick < 21) {
                            TRIANGLE | if tick == 20 && hold < 0 { SQUARE } else { 0 }
                        } else {
                            0
                        },
                        ..Default::default()
                    });
                    player
                        .tick(data, stage, &port, control, &mut m, &mut || 0)
                        .unwrap();
                    m.tick_items(stage, data, &mut player, &mut || 0);
                    if hold < 0 && data.definition.hero == Hero::Rin && tick == 40 {
                        assert!(player.events.contains(&Event::Dash(10)));
                    }
                    let c = &player.actor;
                    if c.action != 0x61 {
                        restore.get_or_insert(tick);
                    }
                    if c.action == 0x2e {
                        self_damage.get_or_insert(tick);
                    }
                    let weapon = if !fire && restore.is_none() {
                        20
                    } else {
                        data.definition.weapon
                    };
                    assert_eq!(player.weapons.primary.kind, weapon);
                    if m.hit_events
                        .iter()
                        .any(|e| matches!(e, HitEvent::Blast { .. }))
                    {
                        assert!(blast.replace(tick).is_none());
                    }
                    m.tick_particles(stage, data, Default::default(), &mut || {
                        draws += 1;
                        0
                    });
                    if let Some(start) = blast {
                        let age = tick - start;
                        let count = m
                            .particles
                            .tasks
                            .iter()
                            .filter(|t| matches!(t, Task::Arrow(_)))
                            .count();
                        if layers.last().is_none_or(|&(_, n)| n != count) {
                            layers.push((age, count));
                        }
                        if age == 0 {
                            assert_eq!(draws, 250);
                        }
                        if age == 11 {
                            let Task::Arrow(smoke) = &m.particles.tasks[2] else {
                                panic!()
                            };
                            assert_eq!(smoke.layer, Layer::Smoke);
                            assert_eq!(smoke.particles[0].alpha, 255);
                            let Task::Arrow(sparks) = &m.particles.tasks[3] else {
                                panic!()
                            };
                            let s = &sparks.particles[0];
                            assert_eq!(s.alpha, 202);
                            assert_eq!(s.position, s.previous + s.velocity);
                        }
                    }
                    if let Some(o) = m.combat.targets.iter().find(|o| o.category == code) {
                        launch.get_or_insert((tick, o.velocity, o.strike.flags));
                        if let Hit::Sphere { radius, .. } = o.strike.hits[0] {
                            hit.push((tick, radius));
                        }
                    }
                }
                assert!(m.items.items.is_empty());
                if fire && hold >= 0 {
                    assert_eq!(layers, [(0, 4), (60, 3), (80, 2), (160, 1), (240, 0)]);
                    // The aimed blast hits the archer. Its spray, floor
                    // mark and two delayed pairs use the same timer.
                    let spray = if hold == 45 {
                        6 * 19 + 4 * 18 + 19 + 4 * 19
                    } else {
                        0
                    };
                    assert_eq!(draws, 10880 + spray);
                } else if hold < 0 && data.definition.hero == Hero::Rin {
                    // Cancelling into motion 84 starts two Dash(10)
                    // layers, each with four non-rotating particles.
                    assert_eq!(draws, 2 * 4 * 17);
                } else {
                    assert_eq!(draws, 0);
                }
                let count = if fire { 1 } else { 3 };
                assert_eq!(
                    player.actor.inventory.count(code),
                    count - u8::from(hold >= 0)
                );
                if hold < 0 {
                    assert_eq!(restore, Some(21));
                    assert_eq!(launch, None);
                    return;
                }
                let aimed = hold == 45;
                let (start, velocity, flags) = launch.unwrap();
                let expected = if aimed {
                    Vec3::new(7.302968, 2.651484, 18.25742)
                } else {
                    Vec3::new(-16.482533, 0., -11.328257)
                };
                assert!(velocity.abs_diff_eq(expected, 0.0001));
                if fire {
                    assert_eq!(flags, 0x1002010b);
                    assert_eq!(start, if aimed { 46 } else { 27 });
                    assert_eq!(
                        blast,
                        Some(if aimed {
                            53
                        } else if data.definition.hero == Hero::Rin {
                            46
                        } else {
                            45
                        })
                    );
                    assert_eq!(hit.first(), Some(&(start + 1, 10.)));
                    assert_eq!(hit.last().unwrap().1, 150.);
                    assert_eq!(self_damage, aimed.then_some(55));
                } else {
                    assert_eq!(flags, 0x402000b);
                    assert_eq!(start, if aimed { 74 } else { 65 });
                    assert_eq!(restore, Some(start + 14));
                    if aimed {
                        assert!(hit.is_empty());
                    } else {
                        assert_eq!(hit.first(), Some(&(66, 3.)));
                        assert_eq!(hit.last(), Some(&(123, 3.)));
                    }
                }
            });
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_arrow_attachment() {
    fixture(|stage, data, mut player, mut control| {
        let mut port = Port::default();
        let mut m = Mission::new(0, 1);
        m.register_player(&mut player.actor);
        player.actor.inventory.add(0x2765, 1);
        control.view.eye = player.actor.position - Vec3::Y * 120.;
        let mut target = Vec3::ZERO;
        for tick in 0..80 {
            m.combat.contacts(0);
            port.update(Pad {
                buttons: if tick == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            player
                .tick(data, stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            m.tick_items(stage, data, &mut player, &mut || 0);
            if tick == 66 {
                let p = m.items.items[0].body.position;
                m.combat.targets.push(tenchu_kurenai::combat::Opponent {
                    id: 88,
                    category: 100,
                    position: p,
                    stage_position: p,
                    body: Hit::Sphere {
                        center: p,
                        radius: 20.,
                    },
                    ..Default::default()
                });
                let pose = m.combat.poses.entry(88).or_default();
                pose.translation = p;
                target = p - Vec3::Y * 20.;
                pose.bones[11] = glam::Mat4::from_translation(target);
            }
            if tick == 67 {
                let item = &m.items.items[0];
                assert_eq!(item.hit_target, Some(88));
                assert_eq!(item.attached_bone, 11);
                assert_eq!(item.body.position, Vec3::Y * (-14.));
                target += Vec3::X * 30.;
                m.combat.poses.get_mut(&88).unwrap().bones[11] =
                    glam::Mat4::from_translation(target);
            }
            if tick == 68 {
                // The impact frame kept the negative local offset. On the
                // following frame motRotMatrix reverses bone 11's local Y.
                assert_eq!(m.items.items[0].body.position, target + Vec3::Y * 14.);
                m.combat.object_mut(Some(88)).unwrap().action_flags2 |= 0x1000000;
            }
        }
        assert!(m.items.items.is_empty());
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bow_interruption() {
    fixture(|stage, data, mut player, control| {
        let mut port = Port::default();
        let mut m = Mission::new(0, 1);
        m.register_player(&mut player.actor);
        player.actor.inventory.add(0x2767, 1);
        player.actor.inventory.add(0x2765, 1);
        for tick in 0..95 {
            if tick == 70 {
                player.actor.inventory.selected = 1;
            }
            if tick == 90 {
                player.actor.change_action(1);
            }
            m.combat.contacts(0);
            port.update(Pad {
                buttons: if tick == 0 || tick >= 70 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            player
                .tick(data, stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            m.tick_items(stage, data, &mut player, &mut || 0);
            assert_eq!(
                player.weapons.primary.kind,
                if (70..90).contains(&tick) { 20 } else { 25 }
            );
            if tick == 91 {
                let item = &m.items.items[0];
                assert_eq!(item.body.velocity.y, -20.);
                assert_eq!(item.frames, 120);
                assert!(m.combat.object(Some(item.id)).is_none());
            }
        }
    });
}
