use super::*;

#[test]
#[ignore = "requires TENCHU_DISC; throwing an edited item spends it until retry or holds its last use"]
fn remembered_experiment_consumption_follows_the_checkbox() {
    let mut app = application(Options {
        layout: 0,
        ..Default::default()
    });
    let throw = |app: &mut Application, fixed| {
        app.campaign.game.events = Default::default();
        app.campaign.game.hud.cursor = 1;
        for _ in 0..70 {
            assert!(app.game_tick(0));
        }
        let mut threw = false;
        for tick in 0..60 {
            assert!(app.game_tick(if tick == 0 {
                tenchu_core::input::TRIANGLE
            } else {
                0
            }));
            threw |= app
                .campaign
                .game
                .items
                .slots
                .iter()
                .any(|i| i.processor().is_some());
            if fixed {
                assert_eq!(app.debug.inventory[1].count, 1);
                assert_eq!(
                    app.campaign.game.hud.selected,
                    Some(tenchu_core::items::Kind::Shuriken)
                );
            }
        }
        assert!(threw);
    };
    app.apply_item(Item::RememberItems, 1).unwrap();
    app.apply_item(Item::Inventory(1), -3).unwrap();
    assert_eq!(app.debug.inventory[1].count, 7);
    throw(&mut app, false);
    assert_eq!(app.debug.inventory[1].count, 6);
    app.campaign = Campaign::new(&app.assets, app.campaign.options, None).unwrap();
    app.campaign.screen = Screen::Playing;
    app.reload_game().unwrap();
    assert_eq!(app.debug.inventory[1].count, 7);
    app.apply_item(Item::ReduceItemCounts, 1).unwrap();
    app.apply_item(Item::Inventory(1), -6).unwrap();
    app.campaign.game.set_inventory(2, 4).unwrap();
    app.settings = serde_json::from_slice(&serde_json::to_vec(&app.settings).unwrap()).unwrap();
    throw(&mut app, true);
    assert_eq!(app.debug.inventory[2].count, 4);
    app.reset_item(Item::ReduceItemCounts).unwrap();
    throw(&mut app, false);
    assert_eq!(app.debug.inventory[1].count, 0);
}

#[test]
#[ignore = "requires TENCHU_DISC; remembered Experiment menu edits survive fresh missions without changing untouched inventory or refilling health"]
fn remembered_experiment_toggles_follow_missions_and_explicit_resets() {
    let mut app = application(Options {
        mission: 1,
        ..Default::default()
    });
    let reload = |app: &mut Application| {
        app.campaign = Campaign::new(&app.assets, app.campaign.options, None).unwrap();
        app.campaign.screen = Screen::Playing;
        app.reload_game().unwrap();
    };
    for item in [
        Item::GodMode,
        Item::Stealth,
        Item::Armor,
        Item::ClickTeleport,
    ] {
        app.apply_item(item, 1).unwrap();
    }
    reload(&mut app);
    assert!(!app.debug.god_mode && !app.debug.stealth && !app.debug.armor);
    assert!(!app.debug.click_teleport);
    for item in [
        Item::GodMode,
        Item::Stealth,
        Item::Armor,
        Item::ClickTeleport,
    ] {
        app.apply_item(item, 1).unwrap();
    }
    app.campaign
        .game
        .roster
        .get_mut(app.campaign.game.player_id)
        .health = 23;
    app.apply_item(Item::RememberExperiment, 1).unwrap();
    app.apply_item(Item::Inventory(1), 5).unwrap();
    assert_eq!(app.campaign.game.player().health, 23);
    app.settings = serde_json::from_slice(&serde_json::to_vec(&app.settings).unwrap()).unwrap();
    let remembered = app.settings.experiment;
    app.settings.set_visual_preset(3);
    assert_eq!(app.settings.experiment, remembered);
    for _ in 0..2 {
        reload(&mut app);
        assert!(app.debug.god_mode && app.debug.stealth && app.debug.armor);
        assert!(app.debug.click_teleport && !app.debug.click_kill);
        let original = Campaign::new(&app.assets, app.campaign.options, None).unwrap();
        assert_eq!(
            app.campaign.game.player().health,
            original.game.player().health
        );
        assert_eq!(
            app.debug.inventory,
            crate::debug::Debug::new(&original.game).unwrap().inventory
        );
    }
    app.apply_item(Item::ClickKill, 1).unwrap();
    app.reset_item(Item::GodMode).unwrap();
    app.reset_item(Item::Armor).unwrap();
    reload(&mut app);
    assert!(!app.debug.god_mode && !app.debug.armor);
    assert!(app.debug.stealth && app.debug.click_kill && !app.debug.click_teleport);
    app.apply_item(Item::RememberExperiment, 1).unwrap();
    assert!(app.debug.stealth && app.debug.click_kill);
    reload(&mut app);
    assert!(!app.debug.stealth && !app.debug.click_kill);
    app.apply_item(Item::RememberExperiment, 1).unwrap();
    app.apply_item(Item::ResetTweaks, 1).unwrap();
    assert!(!app.settings.experiment.remember);
}

#[test]
#[ignore = "requires TENCHU_DISC; F1 equipment choices survive a different stage loadout and retry"]
fn remembered_experiment_items_overlay_only_the_edited_slots() {
    let mut app = application(Options {
        mission: 1,
        ..Default::default()
    });
    app.apply_item(Item::Inventory(1), 7).unwrap();
    app.apply_item(Item::RememberExperiment, 1).unwrap();
    app.reset_item(Item::RememberExperiment).unwrap();
    app.apply_item(Item::RememberItems, 1).unwrap();
    assert!(!app.trial_records_eligible());
    app.apply_item(Item::Inventory(0), -255).unwrap();
    app.apply_item(Item::Inventory(18), 255).unwrap();
    // Spending equipment and changing another toggle must not change the saved count.
    app.campaign.game.set_inventory(1, 11).unwrap();
    app.debug.update(&app.campaign.game);
    app.apply_item(Item::Armor, 1).unwrap();
    app.settings = serde_json::from_slice(&serde_json::to_vec(&app.settings).unwrap()).unwrap();

    let mut loadout = [0; 20];
    loadout[..4].copy_from_slice(&[255, 3, 8, 1]);
    let reload = |app: &mut Application| {
        app.campaign.options.mission = 2;
        app.campaign.game = app
            .campaign
            .options
            .load_equipped(&app.assets, 17, loadout)
            .unwrap();
        app.reload_game().unwrap();
    };
    let stock = app.campaign.progress.stock;
    for _ in 0..2 {
        reload(&mut app);
        assert!(!app.debug.armor);
        assert_eq!(&app.campaign.game.player().inventory[..4], &[0, 17, 8, 1]);
        assert_eq!(app.debug.inventory[18].count, 255);
        assert_eq!(
            app.campaign.game.hud.selected,
            Some(tenchu_core::items::Kind::Shuriken)
        );
        assert_eq!(app.campaign.progress.stock, stock);
    }
    app.reset_item(Item::Inventory(1)).unwrap();
    reload(&mut app);
    assert_eq!(app.debug.inventory[1].count, 3);
    assert_eq!(app.debug.inventory[18].count, 255);
    app.apply_item(Item::ClearItems, 1).unwrap();
    reload(&mut app);
    assert!(app.campaign.game.hud.selected.is_none());
    assert!(app.debug.inventory.iter().all(|slot| slot.count == 0));
    app.apply_item(Item::GiveItems, 1).unwrap();
    reload(&mut app);
    assert_eq!(app.debug.inventory[0].count, 255);
    assert!(app.debug.inventory[1..].iter().all(|slot| slot.count == 10));
    app.apply_item(Item::Armor, 1).unwrap();
    app.apply_item(Item::RememberExperiment, 1).unwrap();
    app.apply_item(Item::RememberItems, 1).unwrap();
    assert_eq!(app.debug.inventory[1].count, 10);
    reload(&mut app);
    assert_eq!(app.campaign.game.player().inventory[..20], loadout);
    assert!(app.debug.armor);
    app.apply_item(Item::Inventory(2), -3).unwrap();
    reload(&mut app);
    app.apply_item(Item::RememberItems, 1).unwrap();
    reload(&mut app);
    assert_eq!(app.campaign.game.player().inventory[..20], loadout);
    app.apply_item(Item::ResetTweaks, 1).unwrap();
    assert!(!app.settings.experiment.persistent());
}
