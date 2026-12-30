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

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn kurenai_pack_exports_only_personal_targets_and_shortcuts() -> Result<()> {
    use super::super::tests::{asset, entries};
    use tenchu_audio::library::kurenai;
    let mut editor = Editor::default();
    editor.set_kurenai("private/source.iso".into());
    editor.kurenai.as_mut().unwrap().shared_weather = true;
    editor.kurenai_shortcuts([
        (kurenai::BLOCK, &Some(asset(1900))),
        (kurenai::CLASH, &None),
    ]);
    editor.preferences.entries = entries();
    let episode = kurenai::episode(3);
    editor.preferences.entries.insert(
        episode.clone(),
        Entry {
            label: "My episode music".into(),
            variants: vec![asset(-7000)],
            ..Entry::default()
        },
    );
    editor.preferences.packs.push(Pack {
        name: "Linked archive".into(),
        enabled: true,
        directory: None,
        entries: BTreeMap::from([(
            kurenai::music(38),
            Entry {
                variants: vec![asset(4200)],
                ..Entry::default()
            },
        )]),
    });
    editor.effective = editor.preferences.effective().0;
    editor.original = Some(Original::KurenaiMusic(55));
    let bytes = editor.pack_bytes()?;
    let restored = pack::from_zip(&bytes)?;
    assert_eq!(restored.entries.len(), 2);
    assert_eq!(restored.entries[&episode].label, "My episode music");
    assert_eq!(
        restored.entries[kurenai::BLOCK].variants[0].id(),
        asset(1900).id()
    );
    let zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(zip.len(), 3);
    assert!(zip.file_names().all(|s| !s.unwrap().contains("private")));
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires an isolated TENCHU_SOUND_LIBRARY"]
fn kurenai_library_import_keeps_other_games_and_previews_episode_variants() -> Result<()> {
    use super::super::tests::{asset, entries};
    use tenchu_audio::library::kurenai;
    std::env::var_os("TENCHU_SOUND_LIBRARY").expect("Use isolated sound preferences");
    let original = Preferences {
        entries: entries(),
        ..Default::default()
    };
    original.install()?;
    let mut editor = Editor::default();
    editor.set_kurenai("unused.iso".into());
    editor.open();
    let episode = kurenai::episode(17);
    let zipped = pack::export(
        &BTreeMap::from([(
            episode.clone(),
            Entry {
                label: "Episode variant".into(),
                variants: vec![asset(1500)],
                ..Entry::default()
            },
        )]),
        "Personal music",
    )?;
    editor.import_bytes(true, "music.zip".into(), zipped)?;
    editor.selected = Some(episode.clone());
    editor.refresh_selection();
    let (output, commands) = Output::recording();
    editor.action(Event::Variant(0), Some(&output))?;
    assert!(matches!(
        commands.try_recv().unwrap(),
        Command::ReplacementPreview(_, 1., true)
    ));
    let mut shared = runtime().lock().unwrap().choose(&episode).unwrap();
    assert!(shared.clip.take().is_some());
    editor.action(Event::PackEnabled(0, false), None)?;
    assert!(runtime().lock().unwrap().choose(&episode).is_none());
    editor.action(Event::PackEnabled(0, true), None)?;
    let saved = Preferences::load().0;
    assert_eq!(
        serde_json::to_value(&saved.entries).unwrap(),
        serde_json::to_value(&original.entries).unwrap()
    );
    let ctx = egui::Context::default();
    let draw = |editor: &mut Editor| {
        let mut visible = String::new();
        for _ in 0..3 {
            visible = labels(ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    editor.show(ui, false);
                });
            }));
        }
        visible
    };
    let visible = draw(&mut editor);
    assert!(visible.contains("Episode 17 · Mission 12B music"));
    assert!(visible.contains("Episode variant"));
    assert!(!visible.contains("Rain under the roof"));
    assert!(!visible.contains("Actions only"));
    assert!(visible.contains("Show shared weather"));

    let mut mixer = tenchu_audio::Mixer::new(48000);
    mixer.set_library(runtime());
    mixer.ambience(tenchu_audio::Ambience {
        rain: 1.,
        wind: 1.,
        exposure: 1.,
    });
    editor.kurenai.as_mut().unwrap().shared_weather = true;
    editor.query = "weather".into();
    editor.selected = Some("generated:rain".into());
    editor.refresh_selection();
    let visible = draw(&mut editor);
    assert!(visible.contains("Rain under the roof"));
    assert!(visible.contains("Wind"));
    assert!(visible.contains("apply to all games"));
    editor.action(Event::Original, Some(&output))?;
    let Command::Clip(original, _, _, true) = commands.try_recv().unwrap() else {
        panic!("Missing original rain preview")
    };
    assert!(original.frames.iter().any(|s| *s != [0, 0]));
    editor.action(Event::Variant(0), Some(&output))?;
    assert!(matches!(
        commands.try_recv().unwrap(),
        Command::ReplacementPreview(_, 0.7, false)
    ));
    editor.kurenai.as_mut().unwrap().shared_weather = false;
    assert!(!draw(&mut editor).contains("Rain under the roof"));
    assert!(editor.selected.is_none() && editor.original.is_none());
    let before = read(&UserFile::SoundLibrary.path()?, STORE_BYTES).unwrap();
    assert!(
        editor
            .import_bytes(true, "broken.zip".into(), vec![1; 8])
            .is_err()
    );
    assert_eq!(
        read(&UserFile::SoundLibrary.path()?, STORE_BYTES).unwrap(),
        before
    );
    editor.action(Event::RemovePack(0), None)?;
    assert!(runtime().lock().unwrap().choose(&episode).is_none());
    Preferences::default().install()?;
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_original_music_preview_loads_on_demand_and_stops() -> Result<()> {
    use std::time::{Duration, Instant};
    let mut editor = Editor::default();
    editor.set_kurenai(std::env::var_os("TENCHU_KURENAI_DISC").unwrap().into());
    editor.original = Some(Original::KurenaiMusic(55));
    let (output, commands) = Output::recording();
    editor.action(Event::Original, Some(&output))?;
    assert!(editor.loading.is_some());
    editor.action(Event::Stop, Some(&output))?;
    assert!(editor.loading.is_none());
    editor.action(Event::Original, Some(&output))?;
    let deadline = Instant::now() + Duration::from_secs(20);
    let loader = editor.loading.take().unwrap();
    let (track, _) = loop {
        if let Some(result) = loader.poll() {
            break result?;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(5));
    };
    editor.action(Event::Music(track), Some(&output))?;
    let Some(Command::OriginalPreview(Original::Stream(clip))) = commands.try_iter().last() else {
        panic!("Missing original preview");
    };
    assert_eq!(clip.rate, 48000);
    assert!(!clip.frames.is_empty());
    assert!(editor.preferences.entries.is_empty());
    assert!(editor.preferences.packs.is_empty());
    Ok(())
}
