use super::*;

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
    for s in output.shapes {
        collect(&s.shape, &mut text);
    }
    text
}

#[test]
fn library_ui_searches_labels_and_filenames_and_exposes_preview_and_pack_controls() {
    let ctx = egui::Context::default();
    let mut editor = Editor {
        effective: super::super::tests::entries(),
        ..Default::default()
    };
    editor.effective.insert(
        "generated:wind".into(),
        Entry {
            label: "Breeze".into(),
            ..Default::default()
        },
    );
    editor.selected = Some("generated:rain".into());
    editor.original = Some(Original::Weather(true));
    editor.refresh_selection();
    for query in ["roof", "variant-1000", "generated:rain"] {
        editor.query = query.into();
        let mut text = String::new();
        for _ in 0..3 {
            text = labels(ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900.0, 1000.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        editor.show(ui, false);
                    });
                },
            ));
        }
        assert!(text.contains("Rain under the roof"));
        assert!(!text.contains("Breeze"));
        for label in [
            "Play original",
            "Pause preview",
            "Import pack",
            "Export pack",
            "Add replacement",
            "Restore original",
            "Save label",
        ] {
            assert!(text.contains(label), "Missing {label}: {text}");
        }
    }
}

#[test]
#[ignore = "requires isolated TENCHU_SOUND_LIBRARY; verifies installed files, labels, variants, failed imports and playback commands"]
fn library_edits_persist_and_bad_imports_leave_the_active_selection_intact() {
    std::env::var_os("TENCHU_SOUND_LIBRARY").expect("Use isolated sound preferences");
    Preferences::default().install().unwrap();
    let mut editor = Editor::default();
    editor.open();
    editor.selected = Some("generated:rain".into());
    editor.pending = editor.selected.clone();
    let asset = super::super::tests::asset(1000);
    editor
        .import_bytes(false, "Rain.wav".into(), asset.encoded().to_vec())
        .unwrap();
    editor.draft.label = "Rain replacement".into();
    editor.action(Event::Save, None).unwrap();
    let (saved, notice) = Preferences::load();
    assert!(notice.is_empty());
    assert_eq!(saved.entries["generated:rain"].label, "Rain replacement");
    let before = read(&UserFile::SoundLibrary.path().unwrap(), STORE_BYTES).unwrap();
    editor.pending = editor.selected.clone();
    assert!(
        editor
            .import_bytes(false, "Bad.wav".into(), vec![0; 8])
            .is_err()
    );
    assert_eq!(
        read(&UserFile::SoundLibrary.path().unwrap(), STORE_BYTES).unwrap(),
        before
    );
    assert!(
        editor
            .import_bytes(true, "Bad.zip".into(), vec![0; 8])
            .is_err()
    );
    assert_eq!(
        read(&UserFile::SoundLibrary.path().unwrap(), STORE_BYTES).unwrap(),
        before
    );
    let (output, commands) = Output::recording();
    editor.action(Event::Variant(0), Some(&output)).unwrap();
    assert!(matches!(
        commands.recv().unwrap(),
        Command::ReplacementPreview(_, 1.0, false)
    ));
    editor.action(Event::Pause(true), Some(&output)).unwrap();
    assert!(matches!(
        commands.recv().unwrap(),
        Command::PausePreview(true)
    ));
    editor.action(Event::Stop, Some(&output)).unwrap();
    assert!(matches!(commands.recv().unwrap(), Command::Preview(None)));
    editor.action(Event::Restore, None).unwrap();
    let saved = Preferences::load().0;
    assert!(!saved.entries["generated:rain"].enabled);
    assert!(saved.entries["generated:rain"].variants.is_empty());
    Preferences::default().install().unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires graphics adapter and TENCHU_SOUND_REVIEW; captures the real sound dialog at desktop and compact sizes"]
fn sound_library_dialog_captures() {
    let path = std::path::PathBuf::from(
        std::env::var_os("TENCHU_SOUND_REVIEW").expect("Private screenshot directory"),
    );
    std::fs::create_dir_all(&path).unwrap();
    for size in [[1280, 900], [960, 720], [540, 960], [640, 360]] {
        let ctx = egui::Context::default();
        let mut editor = Editor {
            effective: super::super::tests::entries(),
            selected: Some("generated:rain".into()),
            original: Some(Original::Weather(true)),
            ..Default::default()
        };
        editor.refresh_selection();
        let mut dialog = crate::audio::replacements::Editor::default();
        dialog.open = true;
        dialog.library = editor;
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::from_env_or_default());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
            .expect("Graphics adapter");
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let mut renderer = pollster::block_on(crate::renderer::Renderer::new(
            &adapter,
            format,
            size,
            &tenchu_assets::texture::Vram::default(),
        ))
        .unwrap();
        let mut overlay = egui_wgpu::Renderer::new(&renderer.device, format, None, 1, false);
        let mut pending_free = Vec::new();
        let mut jobs = Vec::new();
        for frame in 0..3 {
            let output = ctx.run(
                egui::RawInput {
                    time: Some(f64::from(frame) * 0.25),
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(size[0] as f32, size[1] as f32),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    dialog.show(ctx);
                },
            );
            renderer.update_overlay_textures(
                &mut overlay,
                &mut pending_free,
                output.textures_delta,
            );
            jobs = ctx.tessellate(output.shapes, 1.0);
        }
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point: 1.0,
        };
        crate::capture::render_to_png(
            &mut renderer,
            size,
            format,
            &path.join(format!("sound-library-{}x{}.png", size[0], size[1])),
            |renderer, view| {
                renderer.draw_overlay(view, &mut overlay, &jobs, &screen);
                Ok(())
            },
        )
        .unwrap();
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn rfd_music_preview_uses_the_playing_disc_and_can_be_cancelled() -> Result<()> {
    use std::time::{Duration, Instant};
    let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let disc = crate::source::open_disc(&path)?;
    let track = tenchu_assets::darkness::music::tracks(&disc)?
        .into_iter()
        .min_by_key(|t| t.end)
        .unwrap();
    let game = tenchu_rfd::Game::open(disc, None, Box::new(tenchu_rfd::fixtures::EndMovies))?;
    let mut editor = Editor::default();
    editor.set_rfd(path, game.audio_shortcuts());
    let sound=editor.shortcuts.iter().find(|r|matches!(&r.original,Original::RfdMusic(name) if track.path.eq_ignore_ascii_case(&format!("bgm/{name}")))).unwrap();
    editor.original = Some(sound.original.clone());
    editor.selected = Some(sound.id.clone());
    let (output, commands) = Output::recording();
    editor.action(Event::Original, Some(&output))?;
    assert!(editor.loading.is_some());
    editor.action(Event::Stop, Some(&output))?;
    assert!(editor.loading.is_none());
    editor.action(Event::Original, Some(&output))?;
    let deadline = Instant::now() + Duration::from_secs(20);
    let ctx = egui::Context::default();
    let mut visible = String::new();
    while editor.loading.is_some() {
        assert!(Instant::now() < deadline);
        let frame = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                for event in editor.show(ui, true) {
                    editor.apply(event, Some(&output));
                }
            });
        });
        visible = labels(frame);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(visible.contains("RFD music") && !visible.contains("Actions only"));
    let Some(Command::OriginalPreview(Original::Stream(clip))) = commands.try_iter().last() else {
        panic!("Preview failed. {}", editor.notice)
    };
    assert_eq!(clip.rate, 48000);
    assert_eq!(clip.frames.len(), track.end as usize * 48);
    Ok(())
}
