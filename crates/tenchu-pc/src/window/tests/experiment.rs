use super::*;

#[test]
#[ignore = "requires TENCHU_DISC; remembered Experiment menu edits survive fresh missions without retaining inventory or refilling health"]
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
