use super::*;
use tenchu_kurenai::{input::TRIANGLE, mission::HitEvent};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_magic() {
    for code in [0x2730, 0x2731, 0x2738] {
        fixture(|stage, data, mut player, control| {
            let mut m = Mission::new(0, 1);
            let mut port = Port::default();
            player.actor.inventory.add(code, 1);
            m.register_player(&mut player.actor);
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
                        HitEvent::Skin(_, model) => skins.push((tick, *model)),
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
            let rin = i32::from(data.definition.hero == Hero::Rin);
            let start = 103 + 10 * rin;
            assert_eq!(player.actor.model_resource, data.definition.model);
            match code {
                0x2730 => {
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
                    assert_eq!(fire, [35 + rin]);
                    assert_eq!(end, Some(67));
                }
            }
            assert!(m.items.items.is_empty());
            assert_eq!(player.actor.inventory.count(code), 0);
        });
    }
}
