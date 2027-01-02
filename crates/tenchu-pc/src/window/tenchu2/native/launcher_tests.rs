use super::*;
use crate::tenchu2::menu::{Event, Game as LauncherGame};

fn paint(app: &mut Application, ctx: &egui::Context, events: Vec<egui::Event>) -> egui::FullOutput {
    let mut event = None;
    let output = ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960.0, 720.0),
            )),
            events,
            ..Default::default()
        },
        |ctx| {
            event = if app.tenchu2.open {
                app.tenchu2.show(ctx)
            } else {
                app.tenchu2.show_launcher(ctx, &app.campaign)
            };
        },
    );
    if let Some(event) = event {
        app.apply_tenchu2(event).unwrap();
    }
    output
}

fn text_rect(output: &egui::FullOutput, label: &str) -> Option<egui::Rect> {
    fn find(shape: &egui::Shape, label: &str) -> Option<egui::Rect> {
        match shape {
            egui::Shape::Text(text) if text.galley.job.text == label => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| find(s, label)),
            _ => None,
        }
    }
    output
        .shapes
        .iter()
        .find_map(|shape| find(&shape.shape, label))
}

fn click(app: &mut Application, ctx: &egui::Context, label: &str) {
    paint(app, ctx, Vec::new());
    let output = paint(app, ctx, Vec::new());
    let position = text_rect(&output, label)
        .unwrap_or_else(|| panic!("missing launcher control {label}"))
        .center();
    for pressed in [true, false] {
        paint(
            app,
            ctx,
            vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
}

#[test]
fn title_buttons_offer_all_four_other_games_in_both_directions() {
    use crate::startup::Destination::{self, *};
    let ctx = egui::Context::default();
    crate::fonts::install(&ctx);
    for (game, left, right) in [
        (Gaisen, Taizen, Tenchu2),
        (Tenchu2, Gaisen, Darkness),
        (Darkness, Tenchu2, Kurenai),
        (Kurenai, Darkness, Taizen),
        (Taizen, Kurenai, Gaisen),
    ] {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640., 360.));
        let clicked = std::cell::Cell::new(None);
        let draw = |events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            clicked.set(game.title_buttons(ui));
                        });
                    });
                },
            )
        };
        let _ = draw(Vec::new());
        let output = draw(Vec::new());
        assert!(text_rect(&output, game.name()).is_none());
        for target in Destination::ALL.into_iter().filter(|&other| other != game) {
            let label = if target == left {
                format!("◀ {}", target.name())
            } else if target == right {
                format!("{} ▶", target.name())
            } else {
                target.name().to_owned()
            };
            let rect =
                text_rect(&output, &label).unwrap_or_else(|| panic!("Missing {label} on {game:?}"));
            assert!(screen.contains_rect(rect));
            let pos = rect.center();
            for pressed in [true, false] {
                let _ = draw(vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ]);
            }
            assert_eq!(clicked.take(), Some(target));
        }
    }
}

#[test]
fn browse_precedes_all_supported_discs_on_narrow_and_wide_windows() {
    use tenchu_assets::tenchu2::Edition;
    for size in [
        egui::vec2(640.0, 360.0),
        egui::vec2(360.0, 740.0),
        egui::vec2(1280.0, 900.0),
    ] {
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        let mut menu = crate::tenchu2::menu::Menu::default();
        menu.open = true;
        menu.discs = [Edition::Europe, Edition::Japan]
            .map(|edition| (LauncherGame::Tenchu2(edition), String::new()))
            .into();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        let mut output = egui::FullOutput::default();
        for _ in 0..3 {
            output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ctx| {
                    menu.show(ctx);
                },
            );
        }
        let mut bottom = text_rect(&output, "Browse…").unwrap().bottom();
        if size.y < 400.0 {
            let back = text_rect(&output, "Back to launcher").unwrap();
            assert!(
                screen.shrink(12.0).contains_rect(back) && back.top() > bottom,
                "{back:?}"
            );
            continue;
        }
        for label in [
            "Shinobi Gaisen",
            "Tenchu 2 (Europe)",
            "Tenchu 2 (Japan)",
            "Return from Darkness · Xbox",
            "Wrath of Heaven · PS2 USA",
            "Tenchu Kurenai · PS2 Japan",
            "Shinobi Taizen · PSP Japan",
            "Back to launcher",
        ] {
            let rect =
                text_rect(&output, label).unwrap_or_else(|| panic!("missing {label} at {size:?}"));
            assert!(
                screen.contains_rect(rect) && rect.top() > bottom,
                "{label} at {rect:?} on {size:?}"
            );
            bottom = rect.bottom();
        }
        assert!(text_rect(&output, "Not connected").is_some());
        assert!(text_rect(&output, "Connected").is_some());
    }
}

#[test]
#[ignore = "requires TENCHU_DISC, both PSP discs and private disc preferences"]
fn f6_connects_both_psp_discs_and_switches_to_taizen() {
    use crate::startup::Destination;
    for key in [
        "TENCHU_TAIZEN_CONFIG",
        "TENCHU_ASSASSINS_CONFIG",
        "TENCHU_LAUNCH_TITLE",
    ] {
        std::env::var_os(key).unwrap_or_else(|| panic!("Isolate {key}"));
    }
    let ctx = egui::Context::default();
    crate::fonts::install(&ctx);
    let mut app = crate::window::tests::application(Options::default());
    app.apply_tenchu2(Event::Quick).unwrap();
    Destination::Gaisen.played();
    click(&mut app, &ctx, "Play Tenchu Shinobi Taizen…");
    assert_eq!(app.switch_title.take(), Some(Destination::Taizen));
    app.apply_tenchu2(Event::Open).unwrap();
    for (disc, pref) in [
        ("TENCHU_TAIZEN_DISC", "TENCHU_TAIZEN_CONFIG"),
        ("TENCHU_ASSASSINS_DISC", "TENCHU_ASSASSINS_CONFIG"),
    ] {
        let path = std::fs::canonicalize(std::env::var_os(disc).unwrap()).unwrap();
        app.tenchu2.path = path.to_string_lossy().into();
        app.apply_tenchu2(Event::Connect).unwrap();
        let stored = std::path::PathBuf::from(std::env::var_os(pref).unwrap());
        assert_eq!(crate::startup::remembered_path(&stored), Some(path));
        assert_eq!(Destination::last_played(), Some(Destination::Gaisen));
        assert_eq!(app.tenchu2.selected, LauncherGame::Gaisen);
    }
    click(&mut app, &ctx, "Shinobi Taizen · PSP Japan");
    assert_eq!(app.switch_title.take(), Some(Destination::Taizen));
    app.apply_tenchu2(Event::Close).unwrap();
    app.action(Action::Start);
    assert_eq!(app.switch_title.take(), Some(Destination::Taizen));
    app.action(Action::Up);
    app.action(Action::Confirm);
    assert_eq!(app.switch_title.take(), Some(Destination::Kurenai));
    app.action(Action::Right);
    app.action(Action::Confirm);
    assert_eq!(app.switch_title.take(), Some(Destination::Taizen));
    app.action(Action::Right);
    app.action(Action::Confirm);
    assert_eq!(app.switch_title.take(), Some(Destination::Darkness));
    app.action(Action::Left);
    app.action(Action::Confirm);
    assert_eq!(app.switch_title.take(), Some(Destination::Taizen));
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU_KURENAI_DISC and private disc preferences"]
fn f6_connects_kurenai_without_replacing_the_sandbox_or_last_game() {
    use crate::startup::Destination;
    for key in ["TENCHU_KURENAI_CONFIG", "TENCHU_LAUNCH_TITLE"] {
        std::env::var_os(key).unwrap_or_else(|| panic!("Isolate {key}"));
    }
    let path = std::fs::canonicalize(std::env::var_os("TENCHU_KURENAI_DISC").unwrap()).unwrap();
    let ctx = egui::Context::default();
    crate::fonts::install(&ctx);
    let mut app = crate::window::tests::application(Options::default());
    app.apply_tenchu2(Event::Quick).unwrap();
    Destination::Gaisen.played();
    click(&mut app, &ctx, "Play Tenchu Kurenai…");
    assert_eq!(app.switch_title.take(), Some(Destination::Kurenai));
    app.apply_tenchu2(Event::Open).unwrap();
    let games = app.tenchu2.discs.clone();
    app.tenchu2.path = path.to_string_lossy().into();
    app.apply_tenchu2(Event::Connect).unwrap();
    assert_eq!(Destination::Kurenai.registered(), Some(path));
    assert_eq!(Destination::last_played(), Some(Destination::Gaisen));
    assert_eq!(app.tenchu2.selected, LauncherGame::Gaisen);
    assert_eq!(app.tenchu2.discs, games);
    assert!(app.tenchu2.path.is_empty());
    click(&mut app, &ctx, "Tenchu Kurenai · PS2 Japan");
    assert_eq!(app.switch_title.take(), Some(Destination::Kurenai));
    app.apply_tenchu2(Event::Close).unwrap();
    app.action(Action::Start);
    assert_eq!(app.switch_title.take(), Some(Destination::Kurenai));
    app.action(Action::Up);
    app.action(Action::Confirm);
    assert_eq!(app.switch_title.take(), Some(Destination::Darkness));
    app.action(Action::Down);
    app.action(Action::Confirm);
    assert_eq!(app.switch_title.take(), Some(Destination::Kurenai));
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU2_JP_DISC and isolated TENCHU_T2_CONFIG/TENCHU_T2_SAVE; F6 pointer/controller rules, three heroes, equipment and both campaigns' save isolation"]
fn f6_launches_gaisen_stages_with_native_t2_rules() {
    std::env::var_os("TENCHU_T2_CONFIG").expect("Isolate disc preferences");
    let save_path = std::env::var_os("TENCHU_T2_SAVE").expect("Isolate JP progress");
    let native_save = std::fs::read(&save_path).ok();
    let disc = std::env::var_os("TENCHU2_JP_DISC").unwrap();
    let mut app = crate::window::tests::application(Options {
        character: 1,
        layout: 0,
        ..Default::default()
    });
    app.campaign.screen = Screen::Launcher;
    app.campaign.saved = Some(Default::default());
    let gaisen_save = app.campaign.saved.as_ref().unwrap().encode();
    app.tenchu2.path = disc.to_string_lossy().into_owned();
    app.apply_tenchu2(Event::Connect).unwrap();
    app.apply_tenchu2(Event::Select(LauncherGame::Gaisen))
        .unwrap();
    let ctx = egui::Context::default();
    crate::fonts::install(&ctx);
    for _ in 0..3 {
        paint(&mut app, &ctx, Vec::new());
    }
    click(&mut app, &ctx, "Tenchu 2 (JP)");
    assert!(app.tenchu2.imported());
    assert_eq!(app.campaign.options.layout, 1);
    click(&mut app, &ctx, "Tatsumaru");
    assert_eq!(app.tenchu2.gaisen_hero, 2);
    assert_eq!(app.campaign.options.character, 1);
    let output = paint(&mut app, &ctx, Vec::new());
    assert!(text_rect(&output, "Water depth").is_some());
    assert!(text_rect(&output, "Continue saved game").is_none());
    app.campaign.cursor = 2;
    app.action(Action::Right);
    assert_eq!(app.tenchu2.gaisen_hero, 0);
    app.campaign.cursor = 5;
    app.action(Action::Left);
    assert_eq!(app.campaign.options.layout, 3);
    app.campaign.cursor = 14;
    app.action(Action::Right);
    assert_eq!(app.tenchu2.gaisen_water_depth, 6000);
    app.campaign.cursor = 13;
    app.action(Action::Left);
    assert!(!app.tenchu2.imported());
    assert_eq!(app.campaign.options.character, 1);
    app.action(Action::Right);
    assert!(app.tenchu2.imported());
    app.campaign.options.difficulty = tenchu_core::ai::Difficulty::Hard;
    for hero in 0..3 {
        app.tenchu2.gaisen_hero = hero;
        app.campaign.options.mission = usize::from(hero != 2);
        app.campaign.options.layout = hero + 1;
        let source = app
            .campaign
            .stages
            .iter()
            .find(|s| s.order == app.campaign.options.mission as i32)
            .unwrap()
            .clone();
        app.campaign.cursor = 1;
        app.action(Action::Confirm);
        assert!(app.tenchu2.notice.is_empty(), "{}", app.tenchu2.notice);
        let playback = &mut app
            .native_tenchu2
            .as_mut()
            .expect("F6 did not enter native T2")
            .playback;
        assert_eq!(playback.run.hero, hero);
        assert_eq!(playback.run.difficulty, 3);
        assert!(matches!(playback.content, Content::Equipment(_)));
        for _ in 0..15 {
            playback.step(0).unwrap();
        }
        let Content::Equipment(equipment) = &mut playback.content else {
            unreachable!()
        };
        equipment.state.selected = 3;
        playback.step(0x2000).unwrap();
        playback.step(0).unwrap();
        playback.action = Some(NativeAction::Continue);
        for _ in 0..40 {
            playback.step(0).unwrap();
            if matches!(playback.content, Content::Gameplay(_)) {
                break;
            }
        }
        let Content::Gameplay(session) = &playback.content else {
            panic!("equipment did not enter imported gameplay")
        };
        assert_eq!(session.assets.level.gaisen.as_ref().unwrap().id, source.id);
        assert_eq!(session.world.map, 24 + source.id);
        assert_eq!(
            session.world.terrain.gaisen.as_ref().unwrap().water_depth,
            6000
        );
        let player = &session.world.actors[session.world.player].actor;
        assert_eq!(player.kind, hero as i16);
        assert_eq!(player.inventory.counts[4], 1);
        let mut start = source.start;
        start[1] = start[1].wrapping_sub(10);
        assert_eq!(player.position.to_array(), start);
        if hero == 0 {
            let Content::Gameplay(session) = &mut playback.content else {
                unreachable!()
            };
            session.world.actors[session.world.player]
                .actor
                .invulnerable = true;
            session
                .gaisen
                .as_mut()
                .unwrap()
                .director
                .source
                .events
                .outcome = tenchu_core::game::events::Outcome::Complete;
            for _ in 0..200 {
                playback.step(0).unwrap();
                if matches!(playback.content, Content::Results(_)) {
                    break;
                }
            }
            assert!(matches!(playback.content, Content::Results(_)));
            playback.action = Some(NativeAction::Continue);
            for _ in 0..40 {
                assert!(!playback.step(0).unwrap().quit);
                if matches!(playback.content, Content::Complete) {
                    break;
                }
            }
            assert!(matches!(playback.content, Content::Complete));
            let terminal = egui::Context::default();
            let mut output = egui::FullOutput::default();
            for _ in 0..3 {
                output = terminal.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(960.0, 720.0),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        playback.controls(ctx, app.settings.menu_buttons(), true);
                    },
                );
            }
            assert!(text_rect(&output, "Stage complete").is_some());
            assert!(text_rect(&output, "Quick launcher (F6)").is_some());
            assert!(text_rect(&output, "Campaign complete").is_none());
            assert!(text_rect(&output, "Mission selection").is_none());
            playback.action = Some(NativeAction::Retry);
            for _ in 0..40 {
                playback.step(0).unwrap();
                if matches!(playback.content, Content::Equipment(_)) {
                    break;
                }
            }
            assert!(matches!(playback.content, Content::Equipment(_)));
            for _ in 0..15 {
                playback.step(0).unwrap();
            }
            playback.action = Some(NativeAction::Continue);
            for _ in 0..40 {
                playback.step(0).unwrap();
                if matches!(playback.content, Content::Gameplay(_)) {
                    break;
                }
            }
            let Content::Gameplay(session) = &playback.content else {
                panic!("retry equipment did not reload the stage")
            };
            assert_eq!(session.assets.level.gaisen.as_ref().unwrap().id, source.id);
            assert_eq!(
                session.world.terrain.gaisen.as_ref().unwrap().water_depth,
                6000
            );
            assert_eq!(session.world.actors[session.world.player].actor.health, 100);
        }
        for _ in 0..30 {
            app.step_native_tenchu2().unwrap();
        }
        app.native_tenchu2.as_mut().unwrap().playback.action = Some(NativeAction::SelectMission);
        assert!(app.step_native_tenchu2().unwrap());
        app.leave_native_tenchu2().unwrap();
        assert!(app.native_tenchu2.is_none());
        assert!(app.tenchu2.imported());
        assert!(matches!(app.campaign.screen, Screen::Launcher));
        assert!(app.campaign.quick_launcher);
        assert_eq!(app.campaign.saved.as_ref().unwrap().encode(), gaisen_save);
        assert_eq!(std::fs::read(&save_path).ok(), native_save);
    }
    app.tenchu2.discs.clear();
    assert!(
        app.apply_tenchu2(Event::GaisenTenchu2)
            .unwrap_err()
            .contains("Connect a Japanese")
    );
    assert!(app.native_tenchu2.is_none());
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU2_JP_ARCHIVE and empty private disc preferences and cache"]
fn f6_removes_archive_and_reconnects_without_losing_the_original() {
    for key in [
        "TENCHU_T2_CONFIG",
        "TENCHU_RFD_CONFIG",
        "TENCHU_LAST_DISC",
        "TENCHU_DISC_CACHE",
    ] {
        assert!(
            !PathBuf::from(std::env::var_os(key).expect(key)).exists(),
            "Use a fresh {key}"
        );
    }
    let archive = PathBuf::from(std::env::var_os("TENCHU2_JP_ARCHIVE").unwrap());
    let original = archive.metadata().unwrap().len();
    let mut app = crate::window::tests::application(Default::default());
    app.campaign.screen = Screen::Launcher;
    app.tenchu2.path = archive.to_string_lossy().into_owned();
    app.apply_tenchu2(Event::Connect).unwrap();
    let extracted = crate::source::resolve_disc(&archive).unwrap();
    assert_ne!(archive, extracted);
    let ctx = egui::Context::default();
    crate::fonts::install(&ctx);
    app.apply_tenchu2(Event::Open).unwrap();
    for _ in 0..3 {
        paint(&mut app, &ctx, vec![]);
    }
    click(&mut app, &ctx, "Manage discs…");
    click(&mut app, &ctx, "Remove…");
    click(&mut app, &ctx, "Cancel");
    assert!(extracted.is_file() && !app.tenchu2.maps.is_empty());
    click(&mut app, &ctx, "Remove…");
    click(&mut app, &ctx, "Confirm removal");
    assert!(!extracted.exists());
    assert_eq!(archive.metadata().unwrap().len(), original);
    assert!(app.tenchu2.maps.is_empty() && app.tenchu2.selected == LauncherGame::Gaisen);
    assert!(app.tenchu2.connected.is_empty() && app.tenchu2.path.is_empty());
    assert!(crate::tenchu2::menu::known_discs().is_empty());
    assert!(crate::tenchu2::menu::disc_path().is_none());
    app.apply_tenchu2(Event::Close).unwrap();
    app.tenchu2.path = archive.to_string_lossy().into_owned();
    app.apply_tenchu2(Event::Connect).unwrap();
    assert!(extracted.is_file() && app.tenchu2.native());
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU_RFD_ISO and isolated disc preferences without TENCHU_RFD_DISC"]
fn f6_connects_removes_and_plays_the_xbox_disc() {
    for key in [
        "TENCHU_T2_CONFIG",
        "TENCHU_RFD_CONFIG",
        "TENCHU_LAST_DISC",
        "TENCHU_DISC_CACHE",
    ] {
        assert!(
            !PathBuf::from(std::env::var_os(key).expect(key)).exists(),
            "Use a fresh {key}"
        );
    }
    assert!(std::env::var_os("TENCHU_RFD_DISC").is_none());
    let iso = PathBuf::from(std::env::var_os("TENCHU_RFD_ISO").unwrap())
        .canonicalize()
        .unwrap();
    let mut app = crate::window::tests::application(Default::default());
    app.campaign.screen = Screen::Launcher;
    app.apply_tenchu2(Event::Open).unwrap();
    let ctx = egui::Context::default();
    crate::fonts::install(&ctx);
    for _ in 0..3 {
        paint(&mut app, &ctx, vec![]);
    }
    app.tenchu2.path = iso.to_string_lossy().into_owned();
    click(&mut app, &ctx, "Connect");
    let game = LauncherGame::Stages(crate::darkness::Edition::Xbox);
    assert_eq!(app.tenchu2.selected, game);
    assert!(app.tenchu2.path.is_empty());
    assert_eq!(crate::darkness::path().as_ref(), Some(&iso));
    assert!(crate::tenchu2::menu::known_discs().is_empty());
    click(&mut app, &ctx, "Manage discs…");
    click(&mut app, &ctx, "Remove…");
    click(&mut app, &ctx, "Confirm removal");
    assert!(crate::darkness::path().is_none());
    assert!(app.tenchu2.darkness.stages.is_empty());
    assert!(iso.is_file());
    assert_eq!(app.tenchu2.selected, LauncherGame::Gaisen);
    assert!(app.tenchu2.disc(game).is_none());
    app.apply_tenchu2(Event::Close).unwrap();
    app.apply_tenchu2(Event::Open).unwrap();
    app.tenchu2.path = iso.to_string_lossy().into_owned();
    app.apply_tenchu2(Event::Connect).unwrap();
    click(&mut app, &ctx, "Back to launcher");
    assert!(!app.tenchu2.open);
    app.tenchu2 = Default::default();
    for _ in 0..3 {
        paint(&mut app, &ctx, vec![]);
    }
    click(&mut app, &ctx, "Shinobi Gaisen");
    click(&mut app, &ctx, "Return from Darkness");
    assert_eq!(app.tenchu2.selected, game);
    assert_eq!(app.campaign.cursor, 7);
    app.action(Action::Right);
    assert_eq!(app.tenchu2.selected, LauncherGame::Gaisen);
    app.action(Action::Left);
    assert_eq!(app.tenchu2.selected, game);
    app.action(Action::Down);
    app.action(Action::Left);
    app.action(Action::Left);
    let menu = &mut app.tenchu2.darkness;
    assert_eq!(menu.tracks.len(), 65);
    assert!(menu.stages.ends_with(&[29, 30]));
    assert_eq!(menu.choice.stage, 29);
    menu.guards = 0;
    app.action(Action::Down);
    app.action(Action::Right);
    assert_eq!(app.tenchu2.darkness.choice.entry, 1);
    click(&mut app, &ctx, "Play stage");
    let scene = app.campaign.game.mission.darkness.as_ref().unwrap();
    assert_eq!(scene.stage, 29);
    assert!(scene.bounds[0] < 0.0 && scene.bounds[2] > 15000.0);
    let [x, _, z] = app.campaign.game.mission.stage.start;
    assert_eq!([x, z], [37980, -51380]);
    assert!(app.campaign.game.mission.enemies.is_empty());
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU_RFD_ISO, TENCHU_WOH_ISO and isolated preferences"]
fn f6_switches_and_removes_resource_discs_independently() {
    for key in [
        "TENCHU_T2_CONFIG",
        "TENCHU_RFD_CONFIG",
        "TENCHU_WOH_CONFIG",
        "TENCHU_LAST_DISC",
        "TENCHU_DISC_CACHE",
    ] {
        assert!(
            !PathBuf::from(std::env::var_os(key).expect(key)).exists(),
            "Use a fresh {key}"
        );
    }
    assert!(std::env::var_os("TENCHU_RFD_DISC").is_none());
    assert!(std::env::var_os("TENCHU_WOH_DISC").is_none());
    let iso = |key: &str| {
        PathBuf::from(std::env::var_os(key).unwrap())
            .canonicalize()
            .unwrap()
    };
    let xbox = iso("TENCHU_RFD_ISO");
    let ps2 = iso("TENCHU_WOH_ISO");
    let mut app = crate::window::tests::application(Default::default());
    app.campaign.screen = Screen::Launcher;
    app.apply_tenchu2(Event::Open).unwrap();
    let connect = |app: &mut Application, path: &std::path::Path| {
        app.tenchu2.path = path.to_string_lossy().into_owned();
        app.apply_tenchu2(Event::Connect).unwrap();
    };
    let check = |app: &Application, path: &PathBuf, tracks, prefix: &str| {
        assert_eq!(crate::darkness::path().as_ref(), Some(path));
        assert_eq!(app.tenchu2.darkness.path.as_ref(), Some(path));
        assert_eq!(app.tenchu2.darkness.tracks.len(), tracks);
        assert_eq!(
            app.tenchu2.darkness.stages.ends_with(&[29, 30]),
            path == &xbox
        );
        let mut pack = crate::visuals::pack::Pack::default();
        crate::darkness::include_models(&mut pack).unwrap();
        assert!(!pack.player_models.is_empty());
        assert!(pack.player_models.keys().all(|id| id.starts_with(prefix)));
    };
    let remove = |app: &mut Application, path: &PathBuf| {
        let entry = crate::disc_storage::list()
            .unwrap()
            .into_iter()
            .find(|e| e.path.as_ref() == Some(path))
            .unwrap();
        app.apply_tenchu2(Event::RemoveDisc(entry)).unwrap();
        assert!(path.is_file());
    };
    connect(&mut app, &ps2);
    check(&app, &ps2, 63, "woh/");
    connect(&mut app, &xbox);
    check(&app, &xbox, 65, "rfd/");
    let ctx = egui::Context::default();
    crate::fonts::install(&ctx);
    for _ in 0..3 {
        paint(&mut app, &ctx, vec![]);
    }
    click(&mut app, &ctx, "Return from Darkness · Xbox");
    assert!(!app.tenchu2.open);
    for _ in 0..3 {
        paint(&mut app, &ctx, vec![]);
    }
    click(&mut app, &ctx, "Return from Darkness");
    click(&mut app, &ctx, "Wrath of Heaven");
    check(&app, &ps2, 63, "woh/");
    remove(&mut app, &xbox);
    check(&app, &ps2, 63, "woh/");
    assert!(
        app.tenchu2
            .disc(LauncherGame::Stages(crate::darkness::Edition::Xbox))
            .is_none()
    );
    assert_eq!(
        app.tenchu2.selected,
        LauncherGame::Stages(crate::darkness::Edition::Ps2)
    );
    connect(&mut app, &xbox);
    remove(&mut app, &xbox);
    check(&app, &ps2, 63, "woh/");
    remove(&mut app, &ps2);
    assert!(crate::darkness::path().is_none());
    assert!(app.tenchu2.darkness.stages.is_empty());
}
