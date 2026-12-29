use super::*;
use tenchu_assets::kurenai::items::{ItemMap, Placement};
use tenchu_kurenai::items::Rack;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_broken_support() {
    fixture(|stage, data, mut player, _| {
        let mut m = Mission::new(0, 1);
        let p = player.actor.position - Vec3::Y * 160.;
        let item = Placement {
            code: 0x2713,
            stored: 0,
            minimum: 1,
            maximum: 1,
            facing: 0,
            position: p.into(),
        };
        m.items
            .start_placements(
                ItemMap {
                    choices: [0; 4],
                    records: vec![item; 2],
                },
                &Rack::from_save([-1; 100]),
            )
            .unwrap();
        for _ in 0..3 {
            m.tick_items(stage, data, &mut player, &mut || 0);
        }
        assert_eq!(m.items.items.len(), 2);
        for item in &mut m.items.items {
            item.body.flags |= 0x20100;
            item.body.position = p;
        }
        for tick in 1..=60 {
            m.tick_items(stage, data, &mut player, &mut || 0);
            for (i, item) in m.items.items.iter().enumerate() {
                let probe = 21 + i;
                if tick < probe {
                    assert_eq!(item.body.position, p);
                    assert_ne!(item.body.flags & 4, 0);
                } else if tick == probe {
                    assert_eq!(item.body.position, p + Vec3::Y * 40.);
                    assert_eq!(item.body.flags & 4, 0);
                } else if tick == probe + 1 {
                    assert_eq!(item.body.position, p + Vec3::Y * 41.);
                    assert_eq!(item.body.velocity.y, 1.5);
                }
            }
        }
        assert_eq!(m.items.items.len(), 2);
        for item in &m.items.items {
            assert_eq!(item.mode, 10);
            assert_ne!(item.body.flags & 4, 0);
            assert!(item.body.position.y > p.y + 100.);
        }
    })
}
