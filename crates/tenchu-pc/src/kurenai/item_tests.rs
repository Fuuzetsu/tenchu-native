use super::*;
use tenchu_kurenai::{
    items::{Inventory, Selection},
    mission::GameMode,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_inventory() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let items = assets.items().unwrap();
    let mut selection = Selection::default();
    let mut inv = Inventory::default();
    selection.initialize(GameMode::Survival, &items, &mut inv);
    assert_eq!(inv.count(10001), 4);
    inv.preset(&items.survival[1]);
    assert_eq!(inv.count(10019), 3);
    assert_eq!(inv.player_use(&items, 0, |_| -1).unwrap(), Some(10000));
    assert_eq!(inv.count(10000), 1);
    inv.preset(&items.tutorial_third);
    inv.selected = 1;
    assert_eq!(inv.count(10003), 15);
    assert_eq!(inv.player_use(&items, 0x40008, |_| panic!()).unwrap(), None);
    assert_eq!(
        inv.player_use(&items, 0x40000, |_| -1).unwrap(),
        Some(10003)
    );
    assert_eq!(inv.count(10003), 14);
    inv.cancel(&items, 10003).unwrap();
    assert_eq!(inv.count(10003), 15);
    assert_eq!(
        inv.player_use(&items, 0, |id| {
            assert_eq!(id, 3);
            1
        })
        .unwrap(),
        None
    );
    assert_eq!(inv.deferred, 0x40000003);
    assert_eq!(inv.player_use(&items, 0, |_| panic!()).unwrap(), None);
    inv.preset(&items.boss_practice);
    inv.add(10086, 1);
    inv.equipped = 10082;
    inv.selected = 1;
    assert_eq!(inv.player_use(&items, 0, |_| -1).unwrap(), Some(10086));
    assert_eq!((inv.equipped, inv.count(10082)), (10086, 1));
    assert_eq!(inv.player_use(&items, 0, |_| -1).unwrap(), Some(10082));
    assert_eq!((inv.equipped, inv.count(10086)), (10082, 0));
    assert_eq!(inv.selected, -1);
    inv.add(10001, 1);
    inv.selected = 1;
    assert_eq!(inv.player_use(&items, 0, |_| -1).unwrap(), Some(10001));
    assert_eq!(inv.selected, -1);
    inv.cancel(&items, 10001).unwrap();
    assert_eq!((inv.selected, inv.count(10001)), (1, 1));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_thrown_item() {
    use glam::Vec3;
    use tenchu_kurenai::items::physics::{Body, GROUND};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let items = assets.items().unwrap();
    let stage = assets.stage(0).unwrap();
    let mut body = Body {
        position: Vec3::from(stage.start.position) - Vec3::Y * 100.0,
        velocity: Vec3::Y * 1.6,
        radius: 5.0,
        offset: items.world[3].body_offset,
        ..Default::default()
    };
    let mut speed = 0.0;
    for tick in 0..100 {
        let hit = body.advance(&stage, &mut speed, 0.5, 0.06);
        if hit != 0 {
            assert_eq!((tick, body.position.y), (17, -1513.0));
            assert_eq!(hit, GROUND);
            return;
        }
    }
    panic!("No shuriken landing at the episode zero spawn");
}
