use super::*;
use tenchu_core::ai::Difficulty;

#[test]
fn native_difficulty_menu_navigation_and_visual_presets_are_independent() {
    let mut menu = Menu::default();
    menu.panel.open = true;
    menu.panel.page = settings::menu::Page::Tenchu2;
    let mut settings = Settings::default();
    let original = settings.clone();
    let mut paused = true;
    let mut controls = Controls::default();
    let mut presets = Manager::new(std::env::temp_dir().join("tenchu-difficulty-presets.json"));
    let mut state = State {
        settings: &mut settings,
        paused: &mut paused,
        controls: &mut controls,
        presets: &mut presets,
        lights: 0,
        samples: &[1],
        models: None,
    };
    let ctx = egui::Context::default();
    let rows = settings::menu::rows(menu.panel.page, state.settings, &menu.tools.debug, true);
    menu.panel.row = rows
        .iter()
        .position(|r| r.item == Item::Tenchu2Difficulty)
        .unwrap();
    assert_eq!(rows[menu.panel.row].value, "Normal");
    assert!(
        Runtime::Gaisen
            .unavailable(Item::Tenchu2Difficulty)
            .is_some()
    );
    for expected in [Difficulty::Hard, Difficulty::Easy, Difficulty::Normal] {
        menu.controller(tenchu_core::input::RIGHT, state.settings.menu_buttons());
        let mut action = Action::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            action = menu.show(ctx, &mut state)
        });
        assert_eq!(action.difficulty, Some(expected));
        assert_eq!(menu.tools.debug.tenchu2_difficulty, expected);
        assert_eq!(*state.settings, original);
        assert!(menu.panel.notice.is_empty());
    }
    let mut action = Action::default();
    menu.apply(
        Edit::Change(Item::Tenchu2Difficulty, -1),
        &mut state,
        &mut action,
    );
    assert_eq!(action.difficulty, Some(Difficulty::Easy));
    for preset in [
        settings::presets::MODERN_HIGH,
        settings::presets::MODERN_ULTRA,
        0,
    ] {
        menu.apply(
            Edit::Preset(settings::library::Choice::Builtin(preset)),
            &mut state,
            &mut action,
        );
        assert_eq!(menu.tools.debug.tenchu2_difficulty, Difficulty::Easy);
    }
    menu.apply(
        Edit::Reset(Item::Tenchu2Difficulty),
        &mut state,
        &mut action,
    );
    assert_eq!(action.difficulty, Some(Difficulty::Normal));
}
