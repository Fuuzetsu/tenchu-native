use super::*;

#[test]
fn armor_subtracts_one_and_the_following_slot_is_stale() {
    let mut inv = Inventory::default();
    let mut load = Loadout::default();
    for (s, item) in load.iter_mut().zip([10000, 10001, 10002]) {
        *s = Stack { item, count: 1 };
    }
    inv.preset(&load);
    load[1].item = 10034;
    load[2].item = 10035;
    inv.initialize(&load, true);
    assert_eq!(inv.active().len(), 2);
    assert_eq!(inv.active()[1].item, 10001);
    let selection = Selection {
        chosen: load,
        ..Default::default()
    };
    assert_eq!(selection.costume(GameMode::Story, 3, 0), 2);
    assert_eq!(selection.costume(GameMode::Survival, 3, 0), 4);
}

#[test]
fn return_skips_reusable_and_nonstock_items_and_adds_equipped_once() {
    let mut rack = Rack::from_save([-1; 100]);
    let mut inv = Inventory {
        equipped: 10081,
        ..Default::default()
    };
    for code in [10000, 10002, 10041, 10051, 10062] {
        assert!(inv.add(code, 5));
    }
    rack.store_remaining(&mut inv).unwrap();
    assert!(inv.active().is_empty());
    for code in [0, 10041, 51, 10062] {
        assert!(!rack.acquired(code));
    }
    assert_eq!(rack.get(81), Some(1));
    assert_eq!(rack.take(10002, 7).unwrap(), 2);
    assert!(rack.acquired(2));
    rack.add(2, 105).unwrap();
    assert_eq!(rack.save()[2], 99);
}

#[test]
fn scattering_shifts_the_selection_with_the_last_slot() {
    let mut inv = Inventory::default();
    for code in [10000, 10001, 10002] {
        inv.add(code, 1);
    }
    inv.selected = 2;
    assert!(inv.scatter(10001));
    assert_eq!((inv.selected, inv.last_cursor, inv.previous), (1, 1, -128));
    assert_eq!(inv.slots[1].item, 10002);
    assert!(inv.scatter(10002));
    assert_eq!((inv.selected, inv.previous), (-1, 1));
    assert!(!inv.scatter(10002));
}

#[test]
fn pickup_width_and_capacity_are_distinct() {
    let mut inv = Inventory::default();
    inv.add(10085, 12);
    assert_eq!(inv.count(10085), 3);
    inv.add(10001, 200);
    assert_eq!(inv.count(10001), 200);
    inv.add(10002, 20);
    inv.add(10002, 255);
    assert_eq!(inv.count(10002), 19);
    inv.add(10002, 10);
    assert!(!inv.has_room(10002));
    assert_eq!(inv.count(10002), 25);
    inv.equipped = 10086;
    assert!(!inv.has_room(10086));
    assert!(inv.has_room(10087));
}
