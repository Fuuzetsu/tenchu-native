use super::*;
use tenchu_kurenai::{input::TRIANGLE, mission::HitEvent};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_use_recovery() {
    fixture(|stage, data, _, control| {
        let (show, sound, consume, release) = match data.definition.hero {
            Hero::Ayame => (7, 69, 120, 133),
            Hero::Rin => (10, 97, 97, 132),
        };
        for (code, life, power) in [
            (0x2711, 100., 0),
            (0x2712, 35., 4),
            (0x2724, 35., 0),
            (0x2744, 1., 2),
            (0x274f, 65., 0),
            (0x2750, 85., 0),
        ] {
            let mut player = Player::new(data, stage.start).unwrap();
            let mut port = Port::default();
            let mut m = Mission::new(0, 1);
            let food = matches!(code, 0x274f | 0x2750);
            player.actor.inventory.add(code, 1);
            player.actor.life = 35.;
            if code == 0x2724 {
                player.actor.poison_flags = 1;
                player.actor.poison_interval = 400;
                player.actor.poison_duration = 400;
            }
            m.register_player(&mut player.actor);
            let mut count = 0;
            let mut timer = || {
                count += 1;
                count
            };
            for tick in 0..220 {
                m.hit_events.clear();
                port.update(Pad {
                    buttons: if tick == 0 { TRIANGLE } else { 0 },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut timer)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut timer);
                let c = &player.actor;
                assert_eq!(c.life, if tick < consume { 35. } else { life });
                assert_eq!(m.player_life.current, c.life);
                assert_eq!(
                    m.hit_events.contains(&HitEvent::Sound(c.id, 0x3c)),
                    tick == sound
                );
                assert_eq!(
                    m.hit_events.contains(&HitEvent::Sound(c.id, 0x3b)),
                    tick == consume
                );
                assert_eq!(
                    m.hit_events.contains(&HitEvent::Sound(c.id, 0x31)),
                    tick == release && !food
                );
                if tick == 0 {
                    assert_eq!((c.action, c.step, c.motion), (0x61, 1, 117));
                    assert_eq!(c.inventory.selected, -1);
                    assert!(!m.score.no_items);
                }
                if tick < consume {
                    assert_eq!(m.items.items[0].visible, tick >= show);
                }
                if tick == consume {
                    assert_eq!((c.poison_flags, c.status & 6), (0, power));
                    if power != 0 {
                        assert_eq!(c.power_time, 900);
                    }
                    assert_eq!(player.item.held.is_none(), food);
                }
                if tick == release && !food {
                    let bottle = &m.items.items[0];
                    assert_eq!(bottle.body.flags & 0x11000, 0x10000);
                    assert!(bottle.body.position.y < -1550.);
                    assert!(player.item.held.is_none());
                }
                if tick == 146 {
                    assert_eq!(c.action, 1);
                }
            }
            assert!(m.items.items.is_empty());
            assert_eq!(count, if food { 0 } else { 6 });
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_drop_unused_medicine() {
    fixture(|stage, data, mut player, control| {
        let mut port = Port::default();
        let mut m = Mission::new(0, 1);
        player.actor.inventory.add(0x2711, 1);
        player.actor.life = 35.;
        m.register_player(&mut player.actor);
        let mut count = 0;
        let mut timer = || {
            count += 1;
            count
        };
        let landed = if data.definition.hero == Hero::Ayame {
            115
        } else {
            116
        };
        let mut active = 0;
        for tick in 0..=landed + 12 {
            if tick == 30 {
                player.actor.change_action(1);
            }
            port.update(Pad {
                buttons: if tick == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            player
                .tick(data, stage, &port, control, &mut m, &mut timer)
                .unwrap();
            m.tick_items(stage, data, &mut player, &mut timer);
            let bottle = &m.items.items[0];
            assert_eq!(bottle.body.flags & 4 != 0, tick >= landed);
            if tick > landed
                && matches!(
                    m.combat.object(Some(bottle.id)).unwrap().body,
                    Hit::Cylinder { .. }
                )
            {
                active += 1;
            }
        }
        assert_eq!(active, 3);
        assert_eq!(player.actor.life, 35.);
        assert_eq!(count, 8);
    });
}
