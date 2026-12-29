use super::*;
use tenchu_kurenai::input::TRIANGLE;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_weapon_change() {
    for code in [0x2766, 0x2767, 0x2761] {
        fixture(|stage, data, mut player, control| {
            if code == 0x2761 && data.definition.hero == Hero::Ayame {
                return;
            }
            let mut m = Mission::new(0, 1);
            let mut port = Port::default();
            player.actor.inventory.add(code, 1);
            m.register_player(&mut player.actor);
            let lance = code != 0x2761;
            let original = player.actor.inventory.equipped;
            let kind = match code {
                0x2766 => 19,
                0x2767 => 25,
                _ => 4,
            };
            let mut changes = vec![];
            let mut hit = vec![];
            for tick in 0..290 {
                m.combat.contacts(0);
                m.hit_events.clear();
                port.update(Pad {
                    buttons: match tick {
                        0 | 200 => TRIANGLE,
                        72 | 80 | 94 => SQUARE,
                        _ => 0,
                    },
                    ..Default::default()
                });
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || 0);
                let c = &player.actor;
                assert_eq!(
                    player.weapons.primary.kind,
                    if tick < 200 {
                        kind
                    } else {
                        data.definition.weapon
                    }
                );
                assert_eq!(
                    c.inventory.equipped,
                    if tick < 200 { code } else { original }
                );
                assert_eq!(c.status & 0x80 != 0, lance && tick < 200);
                if tick == 0 || tick == 200 {
                    let selected = data
                        .definition
                        .motion(if lance { 7 } else { 8 }, lance && tick == 200)
                        .unwrap();
                    assert_eq!(player.selected_motion, selected);
                }
                if lance && (65..200).contains(&tick) {
                    assert_eq!(player.selected_motion.resource, 74);
                }
                if changes.last().is_none_or(|&(_, action)| action != c.action) {
                    changes.push((tick, c.action));
                }
                if c.strike.slots[0].is_some() {
                    hit.push(tick);
                }
            }
            if lance {
                assert_eq!(
                    changes,
                    [
                        (0, 0x61),
                        (65, 1),
                        (72, 0x33),
                        (198, 1),
                        (200, 0x61),
                        (265, 1)
                    ]
                );
                assert_eq!(hit, (95..103).chain(138..144).collect::<Vec<_>>());
                assert!(player.actor.inventory.active().is_empty());
            } else {
                assert_eq!(
                    changes,
                    [
                        (0, 0x61),
                        (65, 1),
                        (72, 0x33),
                        (120, 0x26),
                        (159, 1),
                        (200, 0x61),
                        (265, 1)
                    ]
                );
                assert_eq!(player.actor.inventory.count(0x2761), 1);
                assert_eq!(player.actor.poison_flags & 2, 2);
            }
        });
    }
}
