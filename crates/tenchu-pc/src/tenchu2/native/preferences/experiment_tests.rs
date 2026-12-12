use super::*;
use crate::tenchu2::native::campaign::{Content, Playback};

#[test]
#[ignore = "requires TENCHU2_DISC; remembered menu toggles survive native area/retry loading and preserve health/inventory"]
fn remembered_experiment_toggles_survive_native_loading() {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut loadout = [0; 21];
    loadout[0] = 1;
    loadout[1] = 2;
    loadout[4] = 5;
    let mut playback = Playback::load(disc, 9, 2, 17, Some(loadout), None).unwrap();
    let mut settings = Settings::default();
    let mut menu = Menu::default();
    let edit = |menu: &mut Menu, settings: &mut Settings, edit| {
        let mut paused = true;
        let mut controls = Controls::default();
        let mut presets =
            Manager::new(std::env::temp_dir().join("tenchu-experiment-unused-presets.json"));
        menu.apply(
            edit,
            &mut State {
                settings,
                paused: &mut paused,
                controls: &mut controls,
                presets: &mut presets,
                lights: 0,
                samples: &[1],
                models: None,
            },
            &mut Action::default(),
        );
        assert!(menu.panel.notice.is_empty(), "{}", menu.panel.notice);
    };
    playback.configure(&settings).unwrap();
    menu.tools.sync(&playback.content, playback.generation);
    for item in [
        Item::GodMode,
        Item::Stealth,
        Item::Armor,
        Item::ClickTeleport,
        Item::Inventory(20),
        Item::RememberExperiment,
    ] {
        edit(&mut menu, &mut settings, Edit::Change(item, 1));
    }
    edit(
        &mut menu,
        &mut settings,
        Edit::Change(Item::Inventory(1), -2),
    );
    edit(
        &mut menu,
        &mut settings,
        Edit::Change(Item::Inventory(5), 7),
    );
    menu.apply_tools(&mut playback.content, [640, 360]);
    if let Content::Gameplay(session) = &mut playback.content {
        session.world.actors[session.world.player].actor.health = 23;
    }
    playback.configure(&settings).unwrap();
    if let Content::Gameplay(session) = &playback.content {
        assert_eq!(session.world.actors[session.world.player].actor.health, 23);
    }
    settings = serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
    check_new_campaign_and_next_area(&settings);
    for _ in 0..2 {
        playback.load_current().unwrap();
        menu.tools
            .sync_remembered(&playback.content, playback.generation, settings.experiment);
        let d = &menu.tools.debug;
        assert!(d.god_mode && d.stealth && d.armor && d.click_teleport && !d.click_kill);
        let count = |id| d.inventory.iter().find(|s| s.id == id).unwrap().count;
        assert_eq!([count(1), count(4), count(5), count(20)], [0, 5, 7, 1]);
    }
    let Content::Gameplay(session) = &mut playback.content else {
        unreachable!()
    };
    let inventory = &mut session.world.actors[session.world.player].actor.inventory;
    inventory.selected = Some(tenchu_core::tenchu2::inventory::Item::try_from(5).unwrap());
    inventory.take().unwrap();
    menu.tools.sync(&playback.content, playback.generation);
    for item in [
        Item::GodMode,
        Item::Armor,
        Item::ClickTeleport,
        Item::Inventory(1),
    ] {
        edit(&mut menu, &mut settings, Edit::Reset(item));
    }
    menu.apply_tools(&mut playback.content, [640, 360]);
    playback.configure(&settings).unwrap();
    let Content::Gameplay(session) = &playback.content else {
        unreachable!()
    };
    assert_eq!(
        session.world.actors[session.world.player]
            .actor
            .inventory
            .counts[5],
        6
    );
    playback.load_current().unwrap();
    menu.tools
        .sync_remembered(&playback.content, playback.generation, settings.experiment);
    assert!(
        !menu.tools.debug.god_mode && !menu.tools.debug.armor && !menu.tools.debug.click_teleport
    );
    assert!(menu.tools.debug.stealth);
    let world = &super::gameplay_tests::session(&playback.content).world;
    let counts = world.actors[world.player].actor.inventory.amounts();
    assert_eq!([counts[1], counts[5]], [2, 7]);
    edit(
        &mut menu,
        &mut settings,
        Edit::Change(Item::RememberExperiment, 1),
    );
    playback.configure(&settings).unwrap();
    assert!(menu.tools.debug.stealth);
    playback.load_current().unwrap();
    menu.tools
        .sync_remembered(&playback.content, playback.generation, settings.experiment);
    assert!(!menu.tools.debug.stealth);
    let Content::Gameplay(session) = &playback.content else {
        unreachable!()
    };
    assert_eq!(
        session.world.actors[session.world.player]
            .actor
            .inventory
            .amounts(),
        loadout
    );
}

fn check_new_campaign_and_next_area(settings: &Settings) {
    use tenchu_core::tenchu2::mission::{Outcome, Phase};
    let mut playback = super::gameplay_tests::playback(false);
    playback.configure(settings).unwrap();
    let Content::Gameplay(session) = &mut playback.content else {
        unreachable!()
    };
    let inventory = &mut session.world.actors[session.world.player].actor.inventory;
    assert_eq!(inventory.counts[5], 7);
    // The next area should keep only the unedited slot at its spent quantity.
    inventory.counts[4] = 3;
    inventory.counts[5] = 2;
    session.world.mission.phase = Phase::Finished {
        outcome: Outcome::Arrived,
        finished_at: 300,
    };
    playback.step(0).unwrap();
    assert_eq!(playback.run.sequence, 10);
    for _ in 0..6000 {
        playback.step(0).unwrap();
        if playback.run.sequence != 10 {
            break;
        }
    }
    assert_eq!(playback.run.sequence, 11);
    let world = &super::gameplay_tests::session(&playback.content).world;
    let counts = world.actors[world.player].actor.inventory.amounts();
    assert_eq!([counts[1], counts[4], counts[5], counts[20]], [0, 3, 7, 1]);
}
