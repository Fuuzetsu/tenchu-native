use super::*;
use tenchu_kurenai::{input::TRIANGLE, mission::HitEvent};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_interrupted_scroll() {
    fixture(|stage, data, _, control| {
        for code in [0x2730, 0x2731, 0x2738] {
            let mut player = Player::new(data, stage.start).unwrap();
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            player.actor.change_action(0x61);
            player.item.code = code;
            player
                .tick(data, stage, &Port::default(), control, &mut m, &mut || 0)
                .unwrap();
            let id = player.item.held.unwrap();
            for _ in 0..2 {
                m.tick_items(stage, data, &mut player, &mut || 0);
            }
            let scroll = m.items.item(id).unwrap();
            assert_eq!(scroll.body.flags & 0x9000, 0x9000);
            assert!(!scroll.visible);
            player.actor.change_action(0);
            m.tick_items(stage, data, &mut player, &mut || 0);
            let scroll = m.items.item(id).unwrap();
            assert_eq!(scroll.body.flags & 0x9000, 0);
            assert!(!scroll.visible);
            m.tick_items(stage, data, &mut player, &mut || 0);
            assert!(m.items.item(id).unwrap().visible);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_magic() {
    for code in [0x2730, 0x2731, 0x2738] {
        fixture(|stage, data, mut player, control| {
            let mut m = Mission::new(0, 1);
            let mut port = Port::default();
            player.actor.inventory.add(code, 1);
            m.register_player(&mut player.actor);
            let ambient = [0.255, 0.271, 0.255];
            player.model.ambient_color = ambient;
            let mut skins = vec![];
            let mut changes = vec![];
            let mut smoke = vec![];
            let mut fire = vec![];
            let mut flags = 0;
            let mut end = None;
            for tick in 0..1400 {
                m.combat.contacts(0);
                m.hit_events.clear();
                port.update(Pad {
                    buttons: if tick == 0 { TRIANGLE } else { 0 },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 2)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                for e in &m.hit_events {
                    match e {
                        HitEvent::Skin(_, model) => {
                            assert_eq!(player.model.ambient_color, ambient);
                            assert_eq!(player.model.lod, 0);
                            skins.push((tick, *model));
                        }
                        HitEvent::Effect { kind: 0x7e, .. } => fire.push(tick),
                        _ => (),
                    }
                }
                for e in &player.effects {
                    if let Effect::Hit { id, .. } = e {
                        smoke.push((tick, *id));
                    }
                }
                let c = &player.actor;
                if flags != c.status {
                    flags = c.status;
                    changes.push((tick, flags, c.disguise_time, c.status_time));
                }
                if c.action != 0x61 {
                    end.get_or_insert(tick);
                }
            }
            let ayame = i32::from(data.definition.hero == Hero::Ayame);
            let start = 103 + 10 * ayame;
            assert_eq!(player.actor.model_resource, data.definition.model);
            match code {
                0x2730 => {
                    assert_eq!(player.model.lod, 1);
                    assert_eq!(
                        skins,
                        [(start + 1, 30), (start + 1203, data.definition.model)]
                    );
                    assert_eq!(
                        changes,
                        [(start + 1, 32, 1200, 0), (start + 1203, 0, -2, 0)]
                    );
                    assert_eq!(smoke, [(start, 0x6e), (start + 1202, 0x6e)]);
                    assert_eq!(end, Some(start + 32));
                }
                0x2731 => {
                    assert_eq!(changes, [(start, 8, 0, 900), (start + 901, 0, 0, -1)]);
                    assert_eq!(smoke, [(start, 0x6f), (start + 901, 0x6f)]);
                    assert_eq!(player.model.render_flags & 0x20000, 0);
                    assert_eq!(end, Some(start + 31));
                }
                _ => {
                    assert_eq!(fire, [35 + ayame]);
                    assert_eq!(end, Some(67));
                }
            }
            assert!(m.items.items.is_empty());
            assert_eq!(player.actor.inventory.count(code), 0);
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_fire_scroll() {
    use tenchu_kurenai::projection::Projection;
    for front in [true, false] {
        fixture(|stage, data, mut player, mut control| {
            let mut m = Mission::new(0, 1);
            let mut port = Port::default();
            player.actor.inventory.add(0x2738, 1);
            m.register_player(&mut player.actor);
            control.view.eye = player.actor.position + Vec3::Z * 1000.;
            control.view.target = control.view.eye + Vec3::Z * if front { -1000. } else { 1000. };
            let projection = Projection::player(control.view, 450.);
            let mut draws = 0;
            let mut changes = vec![];
            let mut positions = vec![];
            let mut last = (0, 0);
            let mut end = 0;
            for tick in 0..280 {
                m.combat.contacts(0);
                m.hit_events.clear();
                port.update(Pad {
                    buttons: if tick == 0 { TRIANGLE } else { 0 },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                m.tick_particles(stage, data, projection, &mut || {
                    draws += 1;
                    0
                });
                let mut counts = (0, 0);
                for o in &m.combat.targets {
                    if o.category != 0x2738 {
                        continue;
                    }
                    assert_eq!(o.strike.flags, 0x2604a);
                    match o.strike.hits[0] {
                        Hit::Cylinder {
                            center,
                            radius: 10.,
                            height: -20.,
                            ..
                        } => {
                            assert_eq!(o.strike.damage, 15.);
                            if o.strike.id == 1 && positions.len() < 5 {
                                positions.push(center);
                            }
                            counts.0 += 1;
                        }
                        Hit::Cylinder {
                            radius: 40.,
                            height: -100.,
                            ..
                        } => {
                            assert_eq!(o.strike.damage, 50.);
                            counts.1 += 1;
                        }
                        _ => panic!("Unexpected Karyu hit"),
                    }
                }
                if counts != last {
                    changes.push((tick, counts));
                    last = counts;
                }
                if !changes.is_empty() && m.particles.tasks.is_empty() {
                    end = tick;
                    break;
                }
            }
            let t = if data.definition.hero == Hero::Ayame {
                36
            } else {
                35
            };
            let origin = Vec3::from(stage.start.position).with_y(-1508.);
            if front {
                assert_eq!(
                    changes,
                    [
                        (t, (8, 0)),
                        (t + 62, (8, 7)),
                        (t + 71, (0, 7)),
                        (t + 73, (0, 0))
                    ]
                );
                assert_eq!((end, draws, m.combat.attack_id), (t + 205, 14853, 15));
                assert_eq!(positions[..3], [origin, origin, origin + Vec3::Y * 10.]);
                assert!((positions[3] - (origin + Vec3::new(6., 0.35, 0.))).length() < 0.001);
            } else {
                assert_eq!(changes, [(t, (8, 0)), (t + 71, (0, 0))]);
                assert_eq!((end, draws, m.combat.attack_id), (t + 72, 3521, 8));
                assert_eq!(positions, [origin; 5]);
            }
            assert!(m.combat.targets.is_empty());
        });
    }
}
