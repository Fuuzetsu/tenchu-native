use super::*;
use crate::{settings, tenchu2::native::sheathing_tests, visuals::appearance::library::Library};
use std::{sync::Arc, time::Instant};

#[test]
#[ignore = "requires both discs, TENCHU_MODEL_REVIEW and GPU posing; compare native actor refresh with full preparation and preserve scenery/environment"]
fn native_style_refresh_preserves_geometry_and_prepared_scenery() {
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc = sheathing_tests::disc();
    let mut library = Library::load(&gaisen).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut donor = crate::tenchu2::native::models::donor(&gaisen).unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let mut incremental = std::time::Duration::ZERO;
    let mut full = std::time::Duration::ZERO;
    let mut switches = 0;
    for sequence in [9, 119, 191] {
        for preset in [0, settings::presets::MODERN_HIGH] {
            let mut session = sheathing_tests::ready(sequence);
            let mut settings = settings::Settings {
                player_model: if sequence == 119 { "disc:0" } else { "" }.into(),
                combat_styles: [
                    Some(String::new()),
                    Some("disc:1".into()),
                    Some("tenchu2-jp:rikimaru".into()),
                ],
                ..Default::default()
            };
            settings.set_visual_preset(preset);
            settings.graphics.asset_pack = false;
            let graphics = settings.graphics.clone();
            let vram = session.assets.sprites.vram.clone();
            let path = output.join(format!("native-style-{sequence}-{preset}.png"));
            let reference_path = output.join(format!("native-style-{sequence}-{preset}-full.png"));
            capture_frame(&vram, &graphics, &path, |renderer| {
                let mut drawing = Drawing::new(&session, &graphics, renderer)?;
                assert!(drawing.scene.actor_vertices.poses.is_some());
                drawing.update(&session, renderer, None)?;
                drawing.seek_weather(90, &graphics.weather);
                for _ in 0..6 {
                    session.switch_combat_style(
                        &mut settings,
                        &mut donor,
                        &library,
                        &Arc::default(),
                    )?;
                    let state = postcard::to_allocvec(&session.world).unwrap();
                    let scenery = pointers(&drawing.models.scenery);
                    let items = pointers(&drawing.models.items);
                    let environment =
                        postcard::to_allocvec(&drawing.scene.capture_state()).unwrap();
                    let wounds = postcard::to_allocvec(&drawing.wounds).unwrap();
                    let phase = Instant::now();
                    assert!(drawing.refresh_actors(&session, &graphics, renderer)?);
                    incremental += phase.elapsed();
                    assert_eq!(pointers(&drawing.models.scenery), scenery);
                    assert_eq!(pointers(&drawing.models.items), items);
                    assert_eq!(
                        postcard::to_allocvec(&drawing.scene.capture_state()).unwrap(),
                        environment
                    );
                    assert_eq!(postcard::to_allocvec(&drawing.wounds).unwrap(), wounds);
                    let phase = Instant::now();
                    let reference =
                        Models::new(&session.assets, &session.world, &graphics, renderer)?;
                    full += phase.elapsed();
                    let geometry = |models: &Models| {
                        models
                            .geometry(
                                &session.world,
                                &session.assets,
                                &session.frame,
                                &graphics,
                                Presentation {
                                    show_hud: true,
                                    ..Default::default()
                                },
                            )
                            .unwrap()
                    };
                    let actual = geometry(&drawing.models);
                    let expected = geometry(&reference);
                    for (actual, expected) in [
                        (actual.actors.expanded(), expected.actors.expanded()),
                        (actual.terrain, expected.terrain),
                        (actual.props, expected.props),
                        (actual.effects.vertices, expected.effects.vertices),
                    ] {
                        assert!(
                            bytemuck::cast_slice::<_, u8>(&actual)
                                == bytemuck::cast_slice::<_, u8>(&expected),
                            "sequence {sequence}, preset {preset}, switch {switches}"
                        );
                    }
                    assert_eq!(postcard::to_allocvec(&session.world).unwrap(), state);
                    switches += 1;
                }
                let mut reference = Drawing::new(&session, &graphics, renderer)?;
                reference.motion = drawing.motion.clone();
                reference.seek_weather(90, &graphics.weather);
                reference.update(&session, renderer, None)?;
                capture_scene(
                    &reference.scene,
                    reference.view,
                    &reference.texts,
                    renderer,
                    &reference_path,
                )?;
                drawing.update(&session, renderer, None)?;
                assert_actor_frame(&drawing.scene, &reference.scene);
                assert_eq!(
                    postcard::to_allocvec(&drawing.motion).unwrap(),
                    postcard::to_allocvec(&reference.motion).unwrap()
                );
                Ok((drawing.scene, drawing.view, drawing.texts))
            })
            .unwrap();
            assert!(
                std::fs::read(path).unwrap() == std::fs::read(reference_path).unwrap(),
                "native actor refresh changed the rendered frame"
            );
        }
    }
    eprintln!(
        "{switches} native style refreshes: {:.3} ms average; full mesh preparation: {:.3} ms average (excluding full scene/environment rebuild)",
        incremental.as_secs_f64() * 1000.0 / f64::from(switches),
        full.as_secs_f64() * 1000.0 / f64::from(switches)
    );
}

fn pointers(meshes: &Meshes) -> Vec<*const u8> {
    assert!(!meshes.materials().is_empty());
    meshes
        .materials()
        .iter()
        .map(|material| material.image.rgba.as_ptr())
        .collect()
}
