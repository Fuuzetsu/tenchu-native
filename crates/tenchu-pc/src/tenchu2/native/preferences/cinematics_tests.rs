use super::*;

#[test]
fn native_cinematic_language_changes_without_rewriting_settings_or_visual_presets() {
    let mut menu = Menu::default();
    menu.panel.open = true;
    menu.panel.page = settings::menu::Page::Tenchu2;
    let mut settings = Settings::default();
    let original = postcard::to_allocvec(&settings).unwrap();
    let mut paused = true;
    let mut controls = Controls::default();
    let mut presets = Manager::new(std::env::temp_dir().join("tenchu-cinematic-presets.json"));
    let mut state = State {
        settings: &mut settings,
        paused: &mut paused,
        controls: &mut controls,
        presets: &mut presets,
        lights: 0,
        samples: &[1],
        models: None,
    };
    let rows = settings::menu::rows(menu.panel.page, state.settings, &menu.tools.debug, true);
    menu.panel.row = rows
        .iter()
        .position(|r| r.item == Item::Tenchu2Cinematics)
        .unwrap();
    assert_eq!(rows[menu.panel.row].value, "Japanese · Original");
    assert!(
        Runtime::Gaisen
            .unavailable(Item::Tenchu2Cinematics)
            .is_some()
    );
    let ctx = egui::Context::default();
    menu.controller(tenchu_core::input::RIGHT, state.settings.menu_buttons());
    let mut action = Action::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        action = menu.show(ctx, &mut state)
    });
    assert_eq!(action.english_cinematics, Some(true));
    assert!(menu.tools.debug.tenchu2_english_cinematics);
    assert_eq!(postcard::to_allocvec(state.settings).unwrap(), original);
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
        assert!(menu.tools.debug.tenchu2_english_cinematics);
    }
    menu.apply(
        Edit::Reset(Item::Tenchu2Cinematics),
        &mut state,
        &mut action,
    );
    assert_eq!(action.english_cinematics, Some(false));
    assert!(!menu.tools.debug.tenchu2_english_cinematics);
}
