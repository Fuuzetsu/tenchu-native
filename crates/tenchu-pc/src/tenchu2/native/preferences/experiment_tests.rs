use super::*;
use crate::tenchu2::native::campaign::{Content, Playback};

#[test]
#[ignore = "requires TENCHU2_DISC; remembered menu toggles survive native area/retry loading and preserve health/inventory"]
fn remembered_experiment_toggles_survive_native_loading() {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut loadout = [0; 21];
    loadout[0] = 1;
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
    menu.tools.sync(&playback.content, playback.generation);
    for item in [
        Item::GodMode,
        Item::Stealth,
        Item::Armor,
        Item::ClickTeleport,
        Item::RememberExperiment,
    ] {
        edit(&mut menu, &mut settings, Edit::Change(item, 1));
    }
    menu.apply_tools(&mut playback.content, [640, 360]);
    if let Content::Gameplay(session) = &mut playback.content {
        session.world.actors[session.world.player].actor.health = 23;
    }
    playback.configure(&settings).unwrap();
    if let Content::Gameplay(session) = &playback.content {
        assert_eq!(session.world.actors[session.world.player].actor.health, 23);
    }
    settings = serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
    for _ in 0..2 {
        playback.load_current().unwrap();
        menu.tools
            .sync_remembered(&playback.content, playback.generation, settings.experiment);
        let d = &menu.tools.debug;
        assert!(d.god_mode && d.stealth && d.armor && d.click_teleport && !d.click_kill);
        assert_eq!(d.inventory.iter().find(|s| s.id == 4).unwrap().count, 5);
    }
    for item in [Item::GodMode, Item::Armor, Item::ClickTeleport] {
        edit(&mut menu, &mut settings, Edit::Reset(item));
    }
    menu.apply_tools(&mut playback.content, [640, 360]);
    playback.configure(&settings).unwrap();
    playback.load_current().unwrap();
    menu.tools
        .sync_remembered(&playback.content, playback.generation, settings.experiment);
    assert!(
        !menu.tools.debug.god_mode && !menu.tools.debug.armor && !menu.tools.debug.click_teleport
    );
    assert!(menu.tools.debug.stealth);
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
}
