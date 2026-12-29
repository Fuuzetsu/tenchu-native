use super::*;
use tenchu_kurenai::{
    character::Character,
    input::TRIANGLE,
    mission::{ActorResponse, HitEvent, ItemResponse},
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tether() {
    for (snare, hit) in [(true, false), (true, true), (false, false), (false, true)] {
        fixture(|stage, data, mut player, mut control| {
            let mut m = Mission::new(0, 1);
            m.register_player(&mut player.actor);
            let mut port = Port::default();
            let mut enemy = Character {
                id: 88,
                control_type: 2,
                category: 1000,
                radius: 30.,
                height: -150.,
                life: 100.,
                action_flags2: 0x1000,
                action_flags: 0x800,
                position: Vec3::new(2620., -1508., -7773.),
                ..Default::default()
            };
            enemy.stage_position = enemy.position;
            if snare {
                player.actor.inventory.add(0x2748, 1);
            } else {
                player.actor.abilities = 0x200;
                player.actor.change_action(0x35);
            }
            control.view.eye = player.actor.position - Vec3::Y * 100.;
            control.view.target = control.view.eye + Vec3::new(-60., -4., -80.);
            enemy.enter_hit_list(&mut m.combat, false);
            let pose = m.combat.poses.entry(88).or_default();
            pose.bones[1] = glam::Mat4::from_translation(control.view.target);
            pose.height = enemy.height;
            let mut ready = None;
            let mut end = None;
            let mut cleared = None;
            let mut slot = None;
            let mut height = 0.;
            let mut frames = vec![];
            let mut result = vec![];
            let mut paired = vec![];
            for tick in 0..240 {
                m.combat.contacts(0);
                m.hit_events.clear();
                port.update(Pad {
                    buttons: if snare && tick < 48 || !snare && tick == 12 {
                        TRIANGLE
                    } else {
                        0
                    },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                enemy.read_contact(&mut m.combat, false);
                if hit
                    && enemy.last_hit.is_some_and(|id| id != player.actor.id)
                    && enemy.hit_confirmed == 1
                {
                    let applied = m.damage_hit(
                        &mut enemy,
                        &mut player.model,
                        stage,
                        0,
                        &data.rates,
                        &mut || 0,
                    );
                    result.push((tick, applied, enemy.action, enemy.life));
                    paired.extend(
                        m.hit_events
                            .iter()
                            .filter(|e| matches!(e, HitEvent::Actor(..) | HitEvent::Item(..)))
                            .cloned(),
                    );
                }
                m.tick_items(stage, data, &mut player, &mut || 0);
                if player.reticle == Some(true) {
                    ready.get_or_insert(tick);
                }
                if player.actor.action == 1 {
                    end.get_or_insert(tick);
                }
                if !frames.is_empty() && m.items.items.is_empty() {
                    cleared.get_or_insert(tick);
                }
                if let Some(item) = m.items.items.first().filter(|i| i.rope.is_some()) {
                    if frames.is_empty() {
                        slot = Some(item.id);
                        let p = item.body.position;
                        if hit {
                            let target = m.combat.object_mut(Some(88)).unwrap();
                            target.position = p;
                            target.body = Hit::Sphere {
                                center: p,
                                radius: 10.,
                            };
                        }
                    }
                    height = item.rope.as_ref().unwrap().target.y;
                    frames.push((tick, item.rope_points().len()));
                }
            }
            let id = slot.unwrap();
            assert_eq!(ready, snare.then_some(17));
            assert_eq!(frames.first(), Some(&(if snare { 64 } else { 66 }, 0)));
            assert_eq!(m.score.no_items, !snare);
            if !hit {
                assert_eq!(
                    frames.iter().map(|&(_, count)| count).max(),
                    Some(if snare { 11 } else { 7 })
                );
                assert_eq!(end, Some(144));
                assert_eq!(cleared, Some(if snare { 87 } else { 81 }));
                assert!(result.is_empty());
            } else if snare {
                assert_eq!(result, [(65, true, 0x47, 100.)]);
                assert_eq!(
                    paired,
                    [
                        HitEvent::Item(id, ItemResponse::Destroy),
                        HitEvent::Actor(
                            player.actor.id,
                            ActorResponse::Grab {
                                target: 88,
                                action: 0x46,
                                by_item: true
                            }
                        )
                    ]
                );
                assert_eq!(cleared, Some(66));
            } else {
                assert_eq!(result, [(67, true, 0x30, 100.)]);
                assert_eq!(paired, [HitEvent::Item(id, ItemResponse::ReturnSpikes)]);
                assert_eq!(
                    cleared,
                    Some(if data.definition.hero == Hero::Rin {
                        102
                    } else {
                        101
                    })
                );
            }
            if snare && !hit {
                // A second throw can hit before the rope process stores its start.
                assert!(height < -1000.);
                player.actor.inventory.add(0x2748, 1);
                player.actor.inventory.selected = 0;
                for tick in 0..=64 {
                    m.combat.contacts(0);
                    port.update(Pad {
                        buttons: if tick < 48 { TRIANGLE } else { 0 },
                        ..Default::default()
                    });
                    player
                        .tick(data, stage, &port, control, &mut m, &mut || 0)
                        .unwrap();
                    m.tick_items(stage, data, &mut player, &mut || 0);
                }
                let reused = m.items.item(id).unwrap();
                assert_eq!(reused.rope.as_ref().unwrap().target.y, height);
            }
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_snare_refunds() {
    for cancel in [true, false] {
        fixture(|stage, data, mut player, control| {
            let mut m = Mission::new(0, 1);
            let mut port = Port::default();
            player.actor.inventory.add(0x2748, 1);
            for tick in 0..29 {
                port.update(Pad {
                    buttons: if tick < 20 {
                        TRIANGLE
                    } else if tick == 20 && cancel {
                        TRIANGLE | R1
                    } else {
                        0
                    },
                    ..Default::default()
                });
                if tick == 20 && !cancel {
                    player.actor.change_action(1);
                }
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
            }
            assert_eq!(player.actor.inventory.count(0x2748), 1);
            assert!(m.items.items.is_empty());
        });
    }
}
