use super::*;
use tenchu_assets::kurenai::Start;
use tenchu_kurenai::items::Rack;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_placements() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut layouts = 0;
    let mut records = 0;
    for ep in 0..50 {
        for route in 0..3 {
            let map = assets.item_map(ep, route).unwrap();
            layouts += usize::from(!map.records.is_empty());
            records += map.records.len();
        }
    }
    assert_eq!((layouts, records), (54, 287));
    fixture(|stage, data, _, control| {
        let smoke = if data.definition.hero == Hero::Ayame {
            10016
        } else {
            10019
        };
        for (index, (start, code)) in [
            (3, 10001),
            (2, 10063),
            (5, smoke),
            (4, 10001),
            (5, smoke),
            (6, 10005),
            (7, 10001),
        ]
        .into_iter()
        .enumerate()
        {
            let map = assets.item_map(0, 0).unwrap();
            let mut player = Player::new(
                data,
                Start {
                    position: map.records[index].position,
                    yaw: stage.start.yaw,
                },
            )
            .unwrap();
            let mut m = Mission::new(0, 1);
            let mut port = Port::default();
            m.register_player(&mut player.actor);
            m.items
                .start_placements(map, &Rack::from_save([-1; 100]))
                .unwrap();
            let mut draws = 0;
            for tick in 0..=start + 52 {
                m.combat.contacts(0);
                port.update(Pad::default());
                player
                    .tick(data, stage, &port, control, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items(stage, data, &mut player, &mut || {
                    draws += 1;
                    0
                });
                let c = &player.actor;
                if tick <= 7 {
                    assert_eq!(m.items.placing(), tick < 7);
                }
                if tick == start {
                    assert_eq!((c.action, c.motion), (0x62, 116));
                }
                assert_eq!(c.inventory.count(code), u8::from(tick >= start + 28));
            }
            assert_eq!(draws, 2);
            assert_eq!(player.actor.action, 1);
            assert_eq!(m.items.items.len(), 6);
            assert_eq!(m.selection.acquired[0].item, code);
        }
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_pickup_full_then_interrupted() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    fixture(|stage, data, _, control| {
        let map = assets.item_map(0, 0).unwrap();
        let mut player = Player::new(
            data,
            Start {
                position: map.records[0].position,
                yaw: 0.,
            },
        )
        .unwrap();
        let mut m = Mission::new(0, 1);
        let mut port = Port::default();
        m.register_player(&mut player.actor);
        m.items
            .start_placements(map, &Rack::from_save([-1; 100]))
            .unwrap();
        player.actor.inventory.add(10001, 25);
        let mut interrupted = false;
        for tick in 0..90 {
            if tick == 5 {
                player.actor.inventory.scatter(10001);
            }
            if player.actor.action == 0x62 && !interrupted {
                player.actor.change_action(1);
                interrupted = true;
            }
            m.combat.contacts(0);
            port.update(Pad::default());
            player
                .tick(data, stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            m.tick_items(stage, data, &mut player, &mut || 0);
            if tick == 3 {
                assert_eq!(
                    (
                        player.actor.action,
                        player.actor.inventory.full_message_time
                    ),
                    (1, 60)
                );
                assert_eq!(m.items.items[0].body.flags & 0x20, 0);
            }
        }
        assert!(interrupted);
        assert_eq!(player.actor.inventory.count(10001), 25);
        assert_eq!(m.selection.acquired.len(), 1);
        assert_eq!(m.items.items.len(), 6);
    });
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_crawl_pickup() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    fixture(|stage, data, _, control| {
        let mut player = Player::new(
            data,
            Start {
                position: [4955., -1925., -1450.],
                yaw: std::f32::consts::FRAC_PI_2,
            },
        )
        .unwrap();
        player.actor.change_action(8);
        let mut m = Mission::new(0, 1);
        let mut port = Port::default();
        m.register_player(&mut player.actor);
        let mut first = None;
        for tick in 0..165 {
            if tick == 90 {
                let mut map = assets.item_map(0, 0).unwrap();
                map.records.truncate(1);
                map.records[0].position = (player.actor.position - Vec3::Y * 10.).to_array();
                m.items
                    .start_placements(map, &Rack::from_save([-1; 100]))
                    .unwrap();
            }
            m.combat.contacts(0);
            port.update(Pad {
                buttons: R1,
                left: [127, if tick >= 3 { 0 } else { 127 }],
                ..Default::default()
            });
            player
                .tick(data, stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            m.tick_items(stage, data, &mut player, &mut || 0);
            let c = &player.actor;
            if c.action == 0x62 {
                first.get_or_insert((tick, c.position));
            }
            if let Some((start, position)) = first {
                let elapsed = tick - start;
                assert_eq!(c.inventory.count(10001), u8::from(elapsed >= 29));
                if elapsed <= 58 {
                    assert_eq!(c.position, position);
                }
                if elapsed == 58 {
                    assert_eq!((c.action, c.step), (10, 13));
                }
            }
        }
        assert!(first.is_some());
        assert!(m.items.items.is_empty());
    });
}
