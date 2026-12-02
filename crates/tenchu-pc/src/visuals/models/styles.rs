use super::*;
use crate::{settings, visuals::appearance::library::Library};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};

#[test]
#[ignore = "requires both discs; compare incremental style presentation with full preparation, including material binding and sheath changes"]
fn combat_style_refresh_preserves_geometry_and_prepared_terrain() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut incremental_time = Duration::ZERO;
    let mut full_time = Duration::ZERO;
    let mut reused = 0;
    let mut rebuilt = 0;
    for character in 0..2 {
        for preset in [0, settings::presets::MODERN_HIGH] {
            let mut game = crate::session::Options {
                character,
                ..Default::default()
            }
            .load(&assets)
            .unwrap();
            game.events = Default::default();
            for _ in 0..30 {
                game.step(0).unwrap();
            }
            let mut settings = settings::Settings {
                player_model: if character == 0 { "" } else { "disc:0" }.into(),
                combat_styles: [
                    Some(String::new()),
                    Some(format!("disc:{}", 1 - character)),
                    Some("tenchu2-jp:rikimaru".into()),
                ],
                ..Default::default()
            };
            settings.set_visual_preset(preset);
            let graphics = &settings.graphics.clone();
            let pack = Pack::from_env(&game.mission).unwrap();
            let bodies = Pack::default();
            let mut handles = BTreeMap::new();
            let mut bind = |material: &Material| {
                let key = (
                    material.id.clone(),
                    material.region,
                    format!("{:x}", Sha256::digest(&material.image.rgba)),
                );
                let next = handles.len() as u32 + 1;
                *handles.entry(key).or_insert(next)
            };
            let prepare = |game: &tenchu_core::game::Game, settings: &settings::Settings| {
                Models::build(&game.mission, &pack, graphics)
                    .unwrap()
                    .with_player(
                        game,
                        &settings.player_model,
                        &pack,
                        &bodies,
                        graphics,
                        Some(&library),
                    )
                    .unwrap()
            };
            let mut models = prepare(&game, &settings);
            models.bind(&mut bind);
            let mut warm_imports = None;
            for index in 0..9 {
                let weapons = game.mission.weapons.models.clone();
                settings::styles::switch_gaisen(&mut game, &mut settings, &library).unwrap();
                let generation = models.pose_generation.clone();
                let terrain: Vec<_> = models
                    .terrain
                    .meshes
                    .values()
                    .map(|m| m.vertices.as_ptr())
                    .collect();
                let phase = Instant::now();
                if Arc::ptr_eq(&weapons, &game.mission.weapons.models) {
                    let mut player = Models::default()
                        .with_player(
                            &game,
                            &settings.player_model,
                            &pack,
                            &bodies,
                            graphics,
                            Some(&library),
                        )
                        .unwrap();
                    player.bind(&mut bind);
                    models.replace_player(player);
                    incremental_time += phase.elapsed();
                    reused += 1;
                    assert_eq!(
                        models
                            .terrain
                            .meshes
                            .values()
                            .map(|m| m.vertices.as_ptr())
                            .collect::<Vec<_>>(),
                        terrain
                    );
                } else {
                    models = prepare(&game, &settings);
                    models.bind(&mut bind);
                    rebuilt += 1;
                }
                assert!(!Arc::ptr_eq(&generation, &models.pose_generation));
                let phase = Instant::now();
                let mut reference = prepare(&game, &settings);
                reference.bind(&mut bind);
                full_time += phase.elapsed();
                for (actual, expected) in [
                    (
                        render_mesh::characters(&game, Some(&models)),
                        render_mesh::characters(&game, Some(&reference)),
                    ),
                    (
                        render_mesh::stage(&game.mission, &game.math, Some(&models)),
                        render_mesh::stage(&game.mission, &game.math, Some(&reference)),
                    ),
                ] {
                    assert!(
                        bytemuck::cast_slice::<_, u8>(&actual)
                            == bytemuck::cast_slice::<_, u8>(&expected),
                        "hero {character}, preset {preset}, switch {index}"
                    );
                }
                if index == 5 {
                    warm_imports = Some(models.imported.len());
                } else if index > 5 {
                    assert_eq!(Some(models.imported.len()), warm_imports);
                }
            }
        }
    }
    assert!(rebuilt > 0 && reused > rebuilt);
    eprintln!(
        "{reused} incremental refreshes: {:.3} ms average; {} full reference refreshes: {:.3} ms average; {rebuilt} first-use weapon rebuilds",
        incremental_time.as_secs_f64() * 1000.0 / f64::from(reused),
        reused + rebuilt,
        full_time.as_secs_f64() * 1000.0 / f64::from(reused + rebuilt)
    );
}
