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
    rack.store_remaining(&mut inv, &mut []).unwrap();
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
fn route_item_hits_the_blink_word_only_and_leaves_rack_bounds_intact() {
    let mut rack = Rack::from_save([-1; 100]);
    let mut inv = Inventory::default();
    let mut selection = Selection::default();
    for code in [10000, 10001, ROUTE_ITEM, 10008] {
        inv.add(code, 5);
        selection.mark_acquired(code);
    }
    selection.acquired[2].blinks = 0;
    let mut expected = selection.acquired.clone();
    expected[2].delay = 7;
    rack.store_remaining(&mut inv, &mut selection.acquired)
        .unwrap();
    assert_eq!(selection.acquired, expected);
    assert_eq!(rack.stock.iter().filter(|&&n| n >= 0).count(), 2);
    assert_eq!([rack.stock[1], rack.stock[8]], [5, 5]);
    assert!(rack.add(ROUTE_ITEM, 1).is_err());
    inv.add(10000, 1);
    inv.add(10111, 1);
    assert!(rack.store_remaining(&mut inv, &mut []).is_err());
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
