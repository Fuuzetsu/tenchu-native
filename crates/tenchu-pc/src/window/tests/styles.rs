use super::*;
use crate::{settings::styles, visuals::appearance::library::Library};
use tenchu_core::{game::sheathing::Settings as Sheathing, ids::*, input};

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires both discs and X11 GPU; profile sustained presentation across combat-style changes"]
fn combat_style_live_frame_cost() {
    use winit::platform::x11::EventLoopBuilderExtX11;
    let mut app = application(Default::default());
    app.settings
        .set_visual_preset(settings::presets::MODERN_HIGH);
    app.settings.player_model = "disc:0".into();
    app.settings.weapon_model = "tenchu2-jp:rikia".into();
    app.settings.voice_model = "voice:ja:disc:0".into();
    if let Some(path) = std::env::var_os("TENCHU_STYLE_REPORT") {
        let report: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        app.settings = serde_json::from_value(report["settings"].clone()).unwrap();
    }
    app.settings.frontend.auto_save = false;
    app.settings.rewind_seconds = 0;
    app.settings.combat_styles = [Some("disc:0".into()), Some("tenchu2-jp:rikia".into()), None];
    app.settings.model_moveset = true;
    app.settings.moveset_model = "disc:0".into();
    let mut library = Library::load(&app.assets).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    library.load_tenchu2(&disc).unwrap();
    app.campaign.game.events = Default::default();
    for _ in 0..30 {
        app.campaign.game.step(0).unwrap();
    }
    library
        .apply_player(&mut app.campaign.game, &app.settings)
        .unwrap();
    app.set_sheathing(app.settings.sheathing).unwrap();
    app.set_behavior_profiles(app.settings.behavior_profiles);
    app.settings.apply_activation(&mut app.campaign.game.roster);
    let active = std::env::var_os("TENCHU_STYLE_ACTIVE").is_some();
    let mut mixer = tenchu_audio::Mixer::new(48000);
    mixer.set_bank(Arc::new(
        crate::audio::game_bank(&app.assets, &app.campaign.game).unwrap(),
    ));
    mixer.set_library(Arc::new(std::sync::Mutex::new(Default::default())));
    let mut audio = [[0.0; 2]; 1600];
    let mut builder = EventLoop::builder();
    builder.with_x11().with_any_thread(true);
    let events = builder.build().unwrap();
    #[allow(deprecated)]
    let window = events
        .create_window(
            Window::default_attributes()
                .with_visible(false)
                .with_inner_size(winit::dpi::PhysicalSize::new(1920, 1080)),
        )
        .unwrap();
    app.view = Some(
        pollster::block_on(View::from_window(
            Arc::new(window),
            &app.assets,
            &app.campaign.game,
            &app.settings,
        ))
        .unwrap(),
    );
    app.view.as_mut().unwrap().model_library = Some(library);
    app.view
        .as_mut()
        .unwrap()
        .refresh_actor_assets(&app.campaign.game, &app.settings)
        .unwrap();
    app.view.as_mut().unwrap().renderer.profiling = true;
    for cycle in 0..6 {
        let mut ticks = Vec::new();
        let mut geometry = Vec::new();
        let mut draws = Vec::new();
        let mut gpu = Vec::new();
        let mut serial = 0;
        for frame in 0..180 {
            let start = Instant::now();
            if frame % 2 == 0 {
                let buttons = if active {
                    match frame % 180 {
                        0..30 => input::UP,
                        30..60 => input::DOWN,
                        60 | 100 => input::SQUARE,
                        _ => 0,
                    }
                } else {
                    0
                };
                assert!(app.game_tick(buttons));
                for event in app.campaign.game.audio_with_burning([], None).unwrap() {
                    let sound = event.sound;
                    mixer.effect_context(event.context);
                    if let Some(bank) = event.bank {
                        mixer.play_imported(
                            &bank,
                            sound.id,
                            sound.volume,
                            sound.pan,
                            event.campaign_sound.as_ref().map(|(bank, id)| (bank, *id)),
                        );
                    } else {
                        mixer.play(sound.id, sound.volume, sound.pan);
                    }
                }
                mixer.render(&mut audio);
            }
            if frame < 60 {
                ticks.push(start.elapsed().as_secs_f64() * 1000.);
            }
            let start = Instant::now();
            app.update_view();
            if frame < 60 {
                geometry.push(start.elapsed().as_secs_f64() * 1000.);
            }
            let view = app.view.as_mut().unwrap();
            let draw = view.draw(&app.campaign.game, &app.debug).unwrap().unwrap();
            view.renderer.device.poll(wgpu::Maintain::Wait);
            if frame < 60 {
                draws.push(f64::from(draw.submit));
                if let Some(sample) = view.renderer.timings.as_ref().and_then(|t| t.latest)
                    && sample.serial != serial
                {
                    serial = sample.serial;
                    gpu.push(f64::from(sample.milliseconds.iter().sum::<f32>()));
                }
            }
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        eprintln!(
            "style cycle {cycle} {}: tick {:.3} geometry {:.3} submit {:.3} gpu {:.3}",
            app.settings.moveset_model,
            mean(&ticks),
            mean(&geometry),
            mean(&draws),
            mean(&gpu)
        );
        eprintln!("{}", app.view.as_ref().unwrap().diagnostic_snapshot());
        for _ in 0..120 {
            if styles::gaisen_ready(&app.campaign.game) {
                break;
            }
            assert!(app.game_tick(0));
        }
        // Include an existing fractional tick: only loading time must be excluded.
        app.clock.discard_host_backlog();
        app.clock.elapse(std::time::Duration::from_millis(10));
        app.last_frame = Instant::now();
        let phase = app.clock.interpolation();
        let started = app.last_frame;
        app.switch_combat_style().unwrap();
        let loading = started.elapsed();
        assert_eq!(app.clock.interpolation(), phase);
        assert!(
            app.last_frame.duration_since(started)
                >= loading.saturating_sub(std::time::Duration::from_millis(2))
        );
        let game = &app.campaign.game;
        let pack = crate::visuals::pack::Pack::from_env(&game.mission).unwrap();
        let mut expected =
            crate::visuals::models::Models::build(&game.mission, &pack, &app.settings.graphics)
                .unwrap()
                .with_player(
                    game,
                    &app.settings.player_model,
                    &pack,
                    &app.view.as_ref().unwrap().bodies,
                    &app.settings.graphics,
                    app.view.as_ref().unwrap().model_library.as_ref(),
                )
                .unwrap();
        app.view
            .as_mut()
            .unwrap()
            .renderer
            .bind_models(&mut expected);
        // Reused geometry and materials must match a fresh preparation.
        let actual = render_mesh::characters(game, Some(&app.view.as_ref().unwrap().models));
        let expected = render_mesh::characters(game, Some(&expected));
        assert_eq!(actual.len(), expected.len());
        for (actual, expected) in actual.into_iter().zip(expected) {
            assert_eq!(bytemuck::bytes_of(&actual), bytemuck::bytes_of(&expected));
        }
        eprintln!(
            "switch preparation: {:.3} ms",
            loading.as_secs_f64() * 1000.0
        );
    }
}

fn unarmed_state(game: &Game) -> serde_json::Value {
    let mut state = serde_json::to_value(game.player().sheathing.as_ref().unwrap()).unwrap();
    // The fallback draw/turn/sheath clips follow the selected hero; the unarmed
    // style, imported attacks, held inputs and settings must survive the switch.
    state.as_object_mut().unwrap().remove("motions");
    state
}

#[test]
#[ignore = "requires both discs; selected styles preserve campaign/body/equipment/unarmed state and reject committed actions"]
fn gaisen_combat_style_cycle_preserves_identity_and_safe_transitions() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
    for hero in 0..2 {
        for drawn in [false, true] {
            let mut app = application(Options {
                character: hero,
                ..Default::default()
            });
            app.campaign.game.events = Default::default();
            app.set_sheathing(Sheathing {
                enabled: true,
                unarmed: true,
                ..Default::default()
            })
            .unwrap();
            for _ in 0..30 {
                app.campaign.game.step(0).unwrap();
            }
            if !drawn {
                app.campaign
                    .game
                    .roster
                    .get_mut(app.campaign.game.player_id)
                    .sheathing
                    .as_mut()
                    .unwrap()
                    .input(true);
                for _ in 0..90 {
                    app.campaign.game.step(0).unwrap();
                }
            }
            app.settings.player_model = "disc:0".into();
            app.settings.weapon_model = "tenchu2-jp:kagami".into();
            app.settings.voice_model = "tenchu2-jp:ayame".into();
            app.settings.combat_styles = [
                Some(String::new()),
                Some(format!("disc:{}", 1 - hero)),
                Some("tenchu2-jp:rikimaru".into()),
            ];
            library
                .apply_player(&mut app.campaign.game, &app.settings)
                .unwrap();
            let options = app.campaign.options;
            let preferences = app.settings.clone();
            for index in 0..6 {
                if index == 3 {
                    for _ in 0..4 {
                        app.campaign.game.step(input::UP).unwrap();
                    }
                }
                assert!(styles::gaisen_ready(&app.campaign.game));
                let game = &mut app.campaign.game;
                let rng = game.random;
                let position = game.player().position;
                let health = game.player().health;
                let kind = game.player().kind;
                let unarmed = unarmed_state(game);
                let npcs: Vec<_> = game
                    .roster
                    .actors
                    .iter()
                    .enumerate()
                    .filter(|(id, _)| *id != game.player_id)
                    .map(|(_, a)| postcard::to_allocvec(a).unwrap())
                    .collect();
                let notice = styles::switch_gaisen(game, &mut app.settings, &library).unwrap();
                assert!(notice.starts_with("Combat style: "));
                assert_eq!(game.random, rng);
                assert_eq!(
                    (
                        game.player().kind,
                        game.player().health,
                        game.player().position
                    ),
                    (kind, health, position)
                );
                assert_eq!(game.player().attribute & ATTR_WEAPON_DRAWN != 0, drawn);
                assert_eq!(unarmed_state(game), unarmed);
                assert_eq!(
                    game.roster
                        .actors
                        .iter()
                        .enumerate()
                        .filter(|(id, _)| *id != game.player_id)
                        .map(|(_, a)| postcard::to_allocvec(a).unwrap())
                        .collect::<Vec<_>>(),
                    npcs
                );
                assert_eq!(app.settings.player_model, preferences.player_model);
                assert_eq!(app.settings.weapon_model, preferences.weapon_model);
                assert_eq!(app.settings.voice_model, preferences.voice_model);
                assert_eq!(app.settings.sheathing, preferences.sheathing);
                assert_eq!(app.campaign.options, options);
                assert!(!game.collision.slots[..game.collision.len].iter().any(
                    |slot| slot.actor() == Some(game.player_id)
                        && slot.class & tenchu_core::collision::HIT != 0
                        && slot.model.is_some_and(|id| game.scene.models[id].attribute
                            & tenchu_core::scene::COLLIDE
                            != 0)
                ));
            }
            assert!(!app.settings.model_moveset);
            app.campaign.game.step(input::SQUARE).unwrap();
            let original = postcard::to_allocvec(&app.campaign.game).unwrap();
            let settings = app.settings.clone();
            assert!(
                styles::switch_gaisen(&mut app.campaign.game, &mut app.settings, &library).is_err()
            );
            assert_eq!(postcard::to_allocvec(&app.campaign.game).unwrap(), original);
            assert_eq!(app.settings, settings);
            for _ in 0..120 {
                app.campaign.game.step(0).unwrap();
            }
            styles::switch_gaisen(&mut app.campaign.game, &mut app.settings, &library).unwrap();
            let saved = app.capture_state().unwrap();
            let rewind = app.capture_rewind().unwrap();
            let expected = postcard::to_allocvec(&app.campaign.game).unwrap();
            app.settings.combat_styles = Default::default();
            app.restore_state(&saved).unwrap();
            assert_eq!(app.settings.combat_styles, preferences.combat_styles);
            assert_eq!(postcard::to_allocvec(&app.campaign.game).unwrap(), expected);
            app.settings.combat_styles = Default::default();
            app.restore_rewind(&rewind).unwrap();
            assert_eq!(app.settings.combat_styles, preferences.combat_styles);
            assert_eq!(postcard::to_allocvec(&app.campaign.game).unwrap(), expected);
            app.reverse.preview = true;
            assert!(app.switch_combat_style().unwrap_err().contains("rewind"));
        }
    }
}

#[test]
#[ignore = "requires both discs; unavailable/duplicate aliases do not create a cycle, and busy input leaves source state unchanged"]
fn gaisen_combat_style_unavailable_sources_and_busy_input_are_unchanged() {
    let mut app = application(Default::default());
    app.campaign.game.events = Default::default();
    for _ in 0..30 {
        app.campaign.game.step(0).unwrap();
    }
    let mut library = Library::load(&app.assets).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let ayame = library.get("disc:1").unwrap().id.clone();
    app.settings.combat_styles = [
        Some("disc:1".into()),
        Some(ayame),
        Some("missing:source".into()),
    ];
    let original = postcard::to_allocvec(&app.campaign.game).unwrap();
    assert!(styles::switch_gaisen(&mut app.campaign.game, &mut app.settings, &library).is_err());
    assert_eq!(postcard::to_allocvec(&app.campaign.game).unwrap(), original);
    app.settings.combat_styles[2] = Some(String::new());
    assert!(styles::next(&app.settings, &library, |_| true).is_ok());
    assert!(app.trial_records_eligible());
    let original_settings = app.settings.clone();
    styles::switch_gaisen(&mut app.campaign.game, &mut app.settings, &library).unwrap();
    assert!(!app.trial_records_eligible());
    app.settings = original_settings;
    app.campaign.game = postcard::from_bytes(&original).unwrap();
    for action in [
        MOT_ATTACK,
        MOT_JUMP,
        MOT_DAMAGE_FRONT_MID,
        MOT_ENGAGE_GUARD,
        MOT_SQUAT,
        MOT_STATE_DRAW,
    ] {
        let game = &mut app.campaign.game;
        game.roster.get_mut(game.player_id).motion.action = action;
        game.roster.get_mut(game.player_id).status = tenchu_core::actor::State::from_motion(action);
        let before = postcard::to_allocvec(game).unwrap();
        assert!(
            styles::switch_gaisen(game, &mut app.settings, &library).is_err(),
            "{action:x}"
        );
        assert_eq!(postcard::to_allocvec(game).unwrap(), before);
    }
    app.campaign.game = postcard::from_bytes(&original).unwrap();
    app.recording_directory =
        Some(std::env::temp_dir().join(format!("tenchu-style-record-{}", std::process::id())));
    app.campaign.screen = Screen::Launcher;
    app.action(Action::Confirm);
    app.action(Action::Confirm);
    assert!(app.recording.is_some());
    let original = postcard::to_allocvec(&app.campaign.game).unwrap();
    assert!(app.switch_combat_style().unwrap_err().contains("recording"));
    assert!(app.recording.is_some());
    assert_eq!(postcard::to_allocvec(&app.campaign.game).unwrap(), original);
    app.finish_recording();
}
