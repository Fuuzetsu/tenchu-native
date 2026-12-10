use super::*;

#[test]
#[ignore = "requires TENCHU_DISC; boss replacements retain script identity, dormancy, source RNG and mission keys"]
fn reverse_bosses_keep_story_identity_and_retry_lineups() {
    let assets = tenchu_assets::game::GameAssets::open(
        crate::source::open_disc(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap(),
    )
    .unwrap();
    let library = Library::load(&assets).unwrap();
    for hero in 0..=1 {
        let options = crate::session::Options {
            mission: 10,
            character: hero,
            layout: 1,
            ..Default::default()
        };
        let mut game = options.load(&assets).unwrap();
        let id = *game
            .roster
            .order
            .iter()
            .find(|&&id| id != game.player_id && game.roster.get(id).kind == 0x88)
            .unwrap();
        assert!(
            location(&game, id)
                .unwrap()
                .iter()
                .all(|v| (-320_000..=320_000).contains(v))
        );
        let original = game.roster.get(id).clone();
        let random = game.random;
        let lineup = Lineup::from([(
            id,
            Replacement {
                original: original.kind,
                model: format!("disc:{hero}"),
            },
        )]);
        apply(&mut game, &lineup, &library).unwrap();
        let boss = game.roster.get(id);
        assert_eq!(boss.kind, hero);
        assert_eq!(boss.script_kind, Some(original.kind));
        assert_eq!(boss.position, original.position);
        assert_eq!(boss.health < 0, original.health < 0);
        assert_eq!(game.random, random);
        let mut retry = options.load(&assets).unwrap();
        let saved = Saved::from([(key(&game), lineup.clone())]);
        let encoded = serde_json::to_string(&saved).unwrap();
        let saved: Saved = serde_json::from_str(&encoded).unwrap();
        let retry_key = key(&retry);
        apply(&mut retry, &saved[&retry_key], &library).unwrap();
        assert_eq!(
            crate::session::tests::state(&game),
            crate::session::tests::state(&retry)
        );
        let other = crate::session::Options {
            layout: 2,
            ..options
        }
        .load(&assets)
        .unwrap();
        assert!(!saved.contains_key(&key(&other)));
        let mut bad = lineup;
        bad.get_mut(&id).unwrap().original = 0;
        let state = crate::session::tests::state(&retry);
        assert!(apply(&mut retry, &bad, &library).is_err());
        assert_eq!(state, crate::session::tests::state(&retry));
        for _ in 0..30 {
            game.step(0).unwrap();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires TENCHU_DISC, TENCHU_REPLACEMENT_REVIEW and GPU; captures the actual boss replacement table"]
fn replacement_table_captures() {
    use crate::visuals::{appearance::picker, pack::Pack};
    let assets = tenchu_assets::game::GameAssets::open(
        crate::source::open_disc(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap(),
    )
    .unwrap();
    let library = Library::load(&assets).unwrap();
    let game = crate::session::Options {
        mission: 10,
        ..Default::default()
    }
    .load(&assets)
    .unwrap();
    let id = *game
        .roster
        .order
        .iter()
        .find(|&&id| game.roster.get(id).kind == 0x88)
        .unwrap();
    let saved = Saved::from([(
        key(&game),
        Lineup::from([(
            id,
            Replacement {
                original: 0x88,
                model: "disc:0".into(),
            },
        )]),
    )]);
    let path = std::path::PathBuf::from(std::env::var_os("TENCHU_REPLACEMENT_REVIEW").unwrap());
    std::fs::create_dir_all(&path).unwrap();
    for size in [[1280, 900], [960, 720], [540, 960], [640, 360]] {
        let ctx = egui::Context::default();
        let mut editor = Editor::default();
        editor.open = true;
        editor.allowed = true;
        editor.mission = 10;
        let mut picker = picker::Picker::default();
        let bodies = Pack::default();
        let mut models = picker::State {
            picker: &mut picker,
            library: Some(&library),
            bodies: &bodies,
            game: &game,
            original_model: None,
        };
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::from_env_or_default());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let mut renderer = pollster::block_on(crate::renderer::Renderer::new(
            &adapter,
            format,
            size,
            &game.mission.vram,
        ))
        .unwrap();
        let mut overlay = egui_wgpu::Renderer::new(&renderer.device, format, None, 1, false);
        let mut free = Vec::new();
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
                    editor.show(ctx, &mut models, &saved, "");
                },
            );
            renderer.update_overlay_textures(&mut overlay, &mut free, output.textures_delta);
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
            &path.join(format!("replacements-{}x{}.png", size[0], size[1])),
            |renderer, view| {
                renderer.draw_overlay(view, &mut overlay, &jobs, &screen);
                Ok(())
            },
        )
        .unwrap();
    }
}
