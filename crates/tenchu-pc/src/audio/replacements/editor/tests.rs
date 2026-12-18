use super::*;
use crate::level_editor::custom::tests::wav;

#[test]
#[ignore = "requires private TENCHU_COMBAT_SOUNDS; real import/removal failures must preserve the previous local preferences and audio"]
fn combat_sound_imports_are_atomic_with_and_without_an_audio_device() {
    assert!(std::env::var_os("TENCHU_COMBAT_SOUNDS").is_some());
    let path = crate::storage::UserFile::CombatSounds.path().unwrap();
    Replacements::default().save(&path).unwrap();
    let (output, receiver) = Output::recording();
    let mut editor = Editor::default();
    editor.open(false);
    editor
        .import_bytes(Slot::Block, "Own block.wav".into(), wav(), Some(&output))
        .unwrap();
    assert!(matches!(receiver.recv().unwrap(), Command::Preview(None)));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::CombatSounds([Some(_), None])
    ));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::BackgroundTrack(None)
    ));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::BattleTracks([None, None])
    ));
    let before = std::fs::read(&path).unwrap();
    let sounds = editor.sounds.clone();
    assert!(
        editor
            .import_bytes(
                Slot::Block,
                "broken.mp3".into(),
                b"bad".to_vec(),
                Some(&output)
            )
            .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(editor.sounds, sounds);
    assert!(!editor.notice.is_empty());
    assert!(receiver.try_recv().is_err());
    let backup = path.with_extension("backup");
    std::fs::rename(&path, &backup).unwrap();
    std::fs::create_dir(&path).unwrap();
    editor.apply(Event::Remove(Slot::Block), Some(&output));
    assert!(!editor.notice.is_empty());
    assert_eq!(editor.sounds, sounds);
    assert!(receiver.try_recv().is_err());
    std::fs::remove_dir(&path).unwrap();
    std::fs::rename(&backup, &path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), before);
    editor
        .import_bytes(Slot::Clash, "Own clash.wav".into(), wav(), None)
        .unwrap();
    assert_eq!(load().0, editor.sounds);
    assert!(load().0.clips().iter().all(Option::is_some));
    editor.apply(Event::Preview(Slot::Block), Some(&output));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::Clip(_, 127, 64, true)
    ));
    editor.apply(Event::Remove(Slot::Block), Some(&output));
    assert!(matches!(receiver.recv().unwrap(), Command::Preview(None)));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::CombatSounds([None, Some(_)])
    ));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::BackgroundTrack(None)
    ));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::BattleTracks([None, None])
    ));
    assert_eq!(load().0, editor.sounds);
    editor.apply(Event::Remove(Slot::Clash), None);
    assert_eq!(load().0, Replacements::default());
    editor
        .import_bytes(Slot::NativeMusic, "Theme.wav".into(), wav(), Some(&output))
        .unwrap();
    assert!(load().0.native_music().is_some());
    assert!(matches!(receiver.recv().unwrap(), Command::Preview(None)));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::CombatSounds([None, None])
    ));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::BackgroundTrack(Some(_))
    ));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::BattleTracks([None, None])
    ));
    editor.apply(Event::Preview(Slot::NativeMusic), Some(&output));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::Preview(Some(_))
    ));
    editor.apply(Event::Remove(Slot::NativeMusic), Some(&output));
    assert_eq!(load().0, Replacements::default());
    assert!(matches!(receiver.recv().unwrap(), Command::Preview(None)));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::CombatSounds([None, None])
    ));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::BackgroundTrack(None)
    ));
    assert!(matches!(
        receiver.recv().unwrap(),
        Command::BattleTracks([None, None])
    ));
    for slot in [Slot::NativeBoss, Slot::NativeFinal] {
        editor
            .import_bytes(slot, "Battle.wav".into(), wav(), Some(&output))
            .unwrap();
        assert_eq!(load().0, editor.sounds);
        let commands: Vec<_> = receiver.try_iter().collect();
        assert!(
            matches!(commands.last(), Some(Command::BattleTracks(tracks)) if tracks[usize::from(slot == Slot::NativeFinal)].is_some())
        );
        let before = std::fs::read(&path).unwrap();
        assert!(
            editor
                .import_bytes(slot, "broken.wav".into(), vec![0; 40], Some(&output))
                .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert!(receiver.try_recv().is_err());
        editor.apply(Event::Preview(slot), Some(&output));
        assert!(matches!(
            receiver.recv().unwrap(),
            Command::Preview(Some(_))
        ));
        editor.apply(Event::Remove(slot), Some(&output));
        assert_eq!(load().0, Replacements::default());
        assert!(matches!(
            receiver.try_iter().last(),
            Some(Command::BattleTracks([None, None]))
        ));
    }
    std::fs::remove_file(path).unwrap();
}

fn labels(output: egui::FullOutput) -> String {
    fn collect(shape: &egui::Shape, text: &mut String) {
        match shape {
            egui::Shape::Text(t) => {
                text.push_str(&t.galley.job.text);
                text.push('\n');
            }
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    collect(shape, text);
                }
            }
            _ => (),
        }
    }
    let mut text = String::new();
    for shape in output.shapes {
        collect(&shape.shape, &mut text);
    }
    text
}

#[test]
fn custom_audio_panel_exposes_slots_and_original_fallback_in_shared_settings() {
    use crate::settings::{overlay, runtime::Runtime};
    for runtime in [Runtime::Gaisen, Runtime::Tenchu2] {
        let ctx = egui::Context::default();
        let mut menu = crate::settings::menu::Menu {
            open: true,
            ..Default::default()
        };
        let settings = crate::settings::Settings::default();
        let debug = crate::debug::Debug::default();
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960.0, 720.0),
            )),
            ..Default::default()
        };
        let mut text = String::new();
        for _ in 0..3 {
            text = labels(ctx.run(input(), |ctx| {
                overlay::show(
                    ctx,
                    &mut menu,
                    overlay::State {
                        runtime,
                        settings: &settings,
                        debug: &debug,
                        paused: true,
                        lights: 0,
                        samples: &[],
                    },
                    None,
                    None,
                );
            }));
        }
        assert!(text.contains("Custom audio…"));
        for size in [
            egui::vec2(960.0, 1200.0),
            egui::vec2(960.0, 720.0),
            egui::vec2(540.0, 960.0),
            egui::vec2(640.0, 360.0),
        ] {
            menu.combat_sounds.open = true;
            menu.combat_sounds.legacy = true;
            for _ in 0..3 {
                text = labels(ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                        ..Default::default()
                    },
                    |ctx| {
                        overlay::show(
                            ctx,
                            &mut menu,
                            overlay::State {
                                runtime,
                                settings: &settings,
                                debug: &debug,
                                paused: true,
                                lights: 0,
                                samples: &[],
                            },
                            None,
                            None,
                        );
                    },
                ));
            }
            assert!(text.contains("Blocked strike"));
            assert!(text.contains("Weapon clash"));
            assert!(text.contains("Native T2 background music"));
            if size.y == 1200.0 {
                assert!(text.contains("Native T2 boss battle music"));
                assert!(text.contains("Native T2 final battle music"));
            }
            assert!(text.contains("Original disc sound"));
        }
        let (page, row) = (menu.page, menu.row);
        menu.page(1);
        assert_eq!(menu.page, page);
        for action in [
            crate::campaign::Action::Up,
            crate::campaign::Action::Down,
            crate::campaign::Action::Left,
            crate::campaign::Action::Right,
            crate::campaign::Action::Confirm,
            crate::campaign::Action::Replay,
        ] {
            assert!(menu.action(action, 10).is_none());
        }
        assert_eq!(menu.row, row);
        menu.action(crate::campaign::Action::Back, 10);
        assert!(!menu.open);
        let edits = overlay::show(
            &ctx,
            &mut menu,
            overlay::State {
                runtime,
                settings: &settings,
                debug: &debug,
                paused: true,
                lights: 0,
                samples: &[],
            },
            None,
            None,
        );
        assert!(matches!(
            edits.first(),
            Some(overlay::Edit::CombatSound(Event::Stop))
        ));
        assert!(!menu.combat_sounds.open);
    }
}
