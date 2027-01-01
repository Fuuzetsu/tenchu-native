use super::*;
use crate::campaign_saves::{Catalog, Game as SavedGame};

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU2_DISC and empty isolated TENCHU_SAVE/TENCHU_T2_SAVE; switching campaigns restores records/supplies and preserves both originals"]
fn campaign_selection_restores_independent_progress_and_titles() {
    let path = std::path::PathBuf::from(std::env::var_os("TENCHU_SAVE").expect("Isolate T1 saves"));
    let t2_path =
        std::path::PathBuf::from(std::env::var_os("TENCHU_T2_SAVE").expect("Isolate T2 saves"));
    assert!(!path.exists() && !t2_path.exists());
    let original = tenchu_core::progress::save::Save::default();
    Storage::at(path.clone()).write(&original).unwrap();
    let mut catalog = Catalog::load(path.clone()).unwrap();
    let id = catalog.create("Ayame's campaign", Some(0)).unwrap();
    let mut saved = original.clone();
    saved.selection.character = 1;
    saved.progress.highest = [2, 7];
    saved.progress.stock[1][1] = 27;
    Storage::at(catalog.path(id).unwrap())
        .write(&saved)
        .unwrap();
    let mut app = application(Default::default());
    app.menu.campaigns.open(SavedGame::Tenchu1).unwrap();
    app.controls.key(KeyCode::Enter, true);
    app.select_campaign(id).unwrap();
    assert_eq!(
        app.frontend.as_ref().unwrap().page,
        crate::frontend::Page::Title
    );
    assert_eq!(app.campaign.progress, saved.progress);
    assert_eq!(app.storage.load().unwrap().unwrap(), saved);
    assert!(!app.controls.held(KeyCode::Enter));
    assert_eq!(Catalog::active(path.clone()).unwrap(), id);
    use crate::settings::runtime::Runtime;
    app.menu.open = true;
    app.go_to_title(Runtime::Kurenai).unwrap();
    assert_eq!(
        app.switch_title.take(),
        Some(crate::startup::Destination::Kurenai)
    );
    assert!(app.menu.open);
    app.go_to_title(Runtime::Gaisen).unwrap();
    assert!(!app.menu.open && app.frontend.as_ref().unwrap().page == crate::frontend::Page::Title);
    assert_eq!(app.campaign.progress, saved.progress);
    assert_eq!(Catalog::active(path.clone()).unwrap(), id);
    app.campaign.checkpoint(app.campaign.options);
    app.save();
    assert_eq!(Storage::at(path.clone()).load().unwrap().unwrap(), original);
    let state = app.capture_state();
    assert!(
        state.is_err(),
        "title must not retain the previous playable scene"
    );
    app.menu.campaigns.open(SavedGame::Tenchu1).unwrap();
    app.select_campaign(0).unwrap();
    assert_eq!(app.campaign.progress, original.progress);

    use crate::tenchu2::native::{
        campaign::{Content, Playback},
        save::SaveFile,
    };
    let original_t2 = tenchu_core::tenchu2::progress::Progress::default();
    SaveFile::at(t2_path.clone()).write(&original_t2).unwrap();
    let original_bytes = std::fs::read(&t2_path).unwrap();
    let mut t2_catalog = Catalog::load(t2_path.clone()).unwrap();
    let t2_id = t2_catalog.create("Tatsumaru's campaign", Some(0)).unwrap();
    let mut selected = original_t2;
    selected.tatsumaru_unlocked = true;
    selected.records[2][1].rank = 6;
    selected.records[2][1].time_tenths = 1337;
    selected.stock[2].items[4] = Some(36);
    SaveFile::at(t2_catalog.path(t2_id).unwrap())
        .write(&selected)
        .unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut playback = Playback::menu(disc, 2, 1, Some(SaveFile::new().unwrap())).unwrap();
    use crate::tenchu2::native::preferences::{CampaignAction, Menu};
    let mut menu = Menu::default();
    menu.panel.open = true;
    menu.select_campaign(&mut playback, CampaignAction::Title)
        .unwrap();
    assert!(!menu.panel.open && matches!(playback.content, Content::Title(_)));
    playback.select_campaign(&mut t2_catalog, t2_id).unwrap();
    assert!(matches!(playback.content, Content::Title(_)));
    assert_eq!(playback.run.progress.records[2][1], selected.records[2][1]);
    assert_eq!(playback.run.progress.stock[2].items[4], Some(36));
    assert_eq!(std::fs::read(t2_path).unwrap(), original_bytes);
    assert_eq!(Catalog::active(path.clone()).unwrap(), 0);
    assert_eq!(Storage::at(path).load().unwrap().unwrap(), original);
}

#[test]
#[ignore = "requires TENCHU_DISC, connected Rittai and Stealth Assassins US or Europe"]
fn regional_patrols_cycle_retry_restore_and_score_independently() {
    use tenchu_assets::tenchu1::Edition::*;
    use tenchu_core::{game::events::Outcome, progress::save::Save};
    let mut app = application(Options {
        layout: 3,
        ..Default::default()
    });
    app.settings.frontend.auto_save = true;
    let original = Save::default();
    app.storage.write(&original).unwrap();
    app.campaign.saved = Some(original.clone());
    app.campaign.screen = Screen::Launcher;
    assert!(
        app.tenchu2
            .patrol_trigger(tenchu_core::input::R2, &mut app.campaign)
    );
    assert_eq!(app.campaign.cursor, 1);
    let sa = app.tenchu2.patrol_choice(app.campaign.options).unwrap();
    assert!(matches!(sa, StealthAssassinsUs | StealthAssassinsEurope));
    assert_eq!(app.campaign.options.layout, 0);
    app.campaign.cursor = 1;
    app.action(Action::Confirm);
    app.action(Action::Right);
    app.action(Action::Confirm);
    assert!(app.campaign.playing());
    assert!(
        !app.tenchu2
            .patrol_trigger(tenchu_core::input::L2, &mut app.campaign)
    );
    let stage = app.campaign.game.mission.stage.id;
    let layout = app.campaign.game.mission.layout_index;
    let data = app.campaign.game.mission.layout.clone();
    let initial = app.capture_state().unwrap();
    let checkpoint = app.capture_rewind().unwrap();
    app.campaign.patrols = None;
    app.restore_rewind(&checkpoint).unwrap();
    assert_eq!(app.campaign.patrols.as_ref().unwrap().edition, sa);
    app.campaign.patrols = None;
    app.restore_state(&initial).unwrap();
    assert_eq!(app.campaign.patrols.as_ref().unwrap().edition, sa);
    app.campaign.game.events.outcome = Outcome::GameOver;
    app.campaign.tick(0).unwrap();
    app.action(Action::Confirm);
    app.action(Action::Confirm);
    assert_eq!(app.campaign.game.mission.layout, data);
    assert_eq!(app.campaign.options.layout, layout + 1);
    app.campaign.game.clock = 3210;
    app.campaign.game.statistics.criticals = 10;
    app.campaign.game.events.outcome = Outcome::Complete;
    app.campaign.tick(0).unwrap();
    app.save();
    let Screen::Results(results) = &app.campaign.screen else {
        panic!("missing scores")
    };
    let record = results.record;
    assert!(results.new_best);
    let scores = app.storage.load_patrols(sa).unwrap().progress.records;
    assert_eq!(scores[0][stage][layout], record);
    assert_ne!(scores[1][stage][layout], record);
    assert_ne!(scores[0][stage][(layout + 1) % 3], record);
    assert!(
        app.storage
            .patrol_scores(Rittai)
            .unwrap()
            .load()
            .unwrap()
            .is_none()
    );
    assert_eq!(app.storage.load().unwrap().unwrap(), original);
    assert_eq!(app.campaign.progress, original.progress);
    assert!(app.campaign.save_request.is_none());
    app.action(Action::Confirm);
    assert!(matches!(app.campaign.screen, Screen::Launcher));
    app.campaign.patrols = None;
    app.tenchu2
        .prepare_patrol_scores(&app.campaign, &app.storage);
    let bests = app
        .tenchu2
        .patrol_bests(&app.campaign, app.campaign.options)
        .unwrap();
    assert!(bests.contains(&format!(
        "Layout {} · {}",
        layout + 1,
        record.score(stage).total
    )));
    assert_eq!(bests.matches("—").count(), 2);
    app.campaign.options.mission = 6;
    app.campaign.cursor = 5;
    for _ in layout + 1..3 {
        app.action(Action::Right);
    }
    app.action(Action::Right);
    assert_eq!(
        app.tenchu2.patrol_choice(app.campaign.options),
        Some(Rittai)
    );
    assert_eq!(app.campaign.options.layout, 2);
    app.action(Action::Right);
    assert_eq!(app.tenchu2.patrol_choice(app.campaign.options), None);
    assert_eq!(app.campaign.options.layout, 0);
    app.campaign.cursor = 0;
    app.action(Action::Confirm);
    assert!(app.campaign.patrols.is_none());
    assert!(matches!(app.campaign.screen, Screen::Inventory(_)));
}
