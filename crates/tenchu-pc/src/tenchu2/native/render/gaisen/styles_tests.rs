use super::*;
use crate::{
    settings::{self, Settings},
    tenchu2::native::{campaign::Content, presentation::ContentDrawing},
    visuals::appearance::library::Library,
};
use std::{sync::Arc, time::Instant};

#[test]
#[ignore = "requires both discs, TENCHU_MODEL_REVIEW and GPU; compare imported-stage style refresh with full preparation and preserve both source worlds"]
fn imported_style_refresh_preserves_geometry_and_scenery() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut donor = crate::tenchu2::native::models::donor(&assets).unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let mut incremental = std::time::Duration::ZERO;
    let mut full = std::time::Duration::ZERO;
    let mut switches = 0;
    for (stage, character, hero) in [(0, 0, 0), (7, 1, 1), (0, 1, 2)] {
        for preset in [0, settings::presets::MODERN_HIGH] {
            let source = crate::tenchu2::native::gaisen::Source::open(
                std::env::var_os("TENCHU_DISC").unwrap().as_ref(),
                stage,
                character,
                1,
                tenchu_assets::script::Language::English,
            )
            .unwrap();
            let mut session = source
                .session(
                    &disc,
                    tenchu_core::tenchu2::world::Options {
                        hero,
                        difficulty: 2,
                        seed: 17,
                        inventory: Default::default(),
                    },
                    false,
                    4000,
                )
                .unwrap();
            session.gaisen.as_mut().unwrap().director.source.events = Default::default();
            for _ in 0..30 {
                session.step(0).unwrap();
            }
            assert!(!session.cinematic());
            let mut settings = Settings {
                player_model: if hero == 1 { "disc:0" } else { "" }.into(),
                weapon_model: if hero == 2 { "tenchu2-jp:tatu2" } else { "" }.into(),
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
            let path = output.join(format!("imported-style-{stage}-{hero}-{preset}.png"));
            let reference_path =
                output.join(format!("imported-style-{stage}-{hero}-{preset}-full.png"));
            let mut content = Content::Gameplay(Box::new(session));
            capture_frame(&vram, &graphics, &path, |renderer| {
                let mut prepared = ContentDrawing::new(&content, &graphics, renderer)?;
                let ContentDrawing::Gameplay(drawing) = &mut prepared else {
                    unreachable!()
                };
                assert!(drawing.scene.actor_vertices.poses.is_some());
                let Content::Gameplay(session) = &content else {
                    unreachable!()
                };
                drawing.update(session, renderer, None)?;
                drawing.seek_weather(90, &graphics.weather);
                for _ in 0..6 {
                    let Content::Gameplay(session) = &mut content else {
                        unreachable!()
                    };
                    session.switch_combat_style(
                        &mut settings,
                        &mut donor,
                        &library,
                        &Arc::default(),
                    )?;
                    let world = postcard::to_allocvec(&session.world).unwrap();
                    let source =
                        postcard::to_allocvec(&session.gaisen.as_ref().unwrap().director).unwrap();
                    let ContentDrawing::Gameplay(drawing) = &mut prepared else {
                        unreachable!()
                    };
                    let scenery = pointers(&drawing.models.scenery);
                    let items = pointers(&drawing.models.items);
                    let environment =
                        postcard::to_allocvec(&drawing.scene.capture_state()).unwrap();
                    let wounds = postcard::to_allocvec(&drawing.wounds).unwrap();
                    let revision = drawing.gaisen.as_ref().unwrap().vram_revision;
                    let phase = Instant::now();
                    assert!(
                        prepared.refresh_models(&content, &graphics, renderer)?,
                        "imported stage fell back to a full rebuild"
                    );
                    incremental += phase.elapsed();
                    let ContentDrawing::Gameplay(drawing) = &mut prepared else {
                        unreachable!()
                    };
                    let Content::Gameplay(session) = &content else {
                        unreachable!()
                    };
                    assert_eq!(pointers(&drawing.models.scenery), scenery);
                    assert_eq!(pointers(&drawing.models.items), items);
                    assert_eq!(
                        postcard::to_allocvec(&drawing.scene.capture_state()).unwrap(),
                        environment
                    );
                    assert_eq!(postcard::to_allocvec(&drawing.wounds).unwrap(), wounds);
                    assert_eq!(drawing.gaisen.as_ref().unwrap().vram_revision, revision);
                    let phase = Instant::now();
                    let reference = super::super::Drawing::new(session, &graphics, renderer)?;
                    full += phase.elapsed();
                    compare(drawing, &reference, session, &graphics);
                    assert_eq!(postcard::to_allocvec(&session.world).unwrap(), world);
                    assert_eq!(
                        postcard::to_allocvec(&session.gaisen.as_ref().unwrap().director).unwrap(),
                        source
                    );
                    switches += 1;
                }
                let ContentDrawing::Gameplay(mut drawing) = prepared else {
                    unreachable!()
                };
                let Content::Gameplay(session) = &content else {
                    unreachable!()
                };
                let mut reference = super::super::Drawing::new(session, &graphics, renderer)?;
                reference.motion = drawing.motion.clone();
                reference.seek_weather(90, &graphics.weather);
                reference.update(session, renderer, None)?;
                capture_scene(
                    &reference.scene,
                    reference.view,
                    &reference.texts,
                    renderer,
                    &reference_path,
                )?;
                drawing.update(session, renderer, None)?;
                super::super::tests::assert_actor_frame(&drawing.scene, &reference.scene);
                assert_eq!(
                    postcard::to_allocvec(&drawing.motion).unwrap(),
                    postcard::to_allocvec(&reference.motion).unwrap()
                );
                Ok((drawing.scene, drawing.view, drawing.texts))
            })
            .unwrap();
            assert!(
                std::fs::read(path).unwrap() == std::fs::read(reference_path).unwrap(),
                "style refresh changed the rendered frame"
            );
        }
    }
    eprintln!(
        "{switches} imported-stage style refreshes: {:.3} ms average; full preparation: {:.3} ms average",
        incremental.as_secs_f64() * 1000.0 / f64::from(switches),
        full.as_secs_f64() * 1000.0 / f64::from(switches)
    );
}

fn pointers(meshes: &Meshes) -> Vec<*const u8> {
    assert!(!meshes.materials().is_empty());
    meshes
        .materials()
        .iter()
        .map(|m| m.image.rgba.as_ptr())
        .collect()
}

fn compare(
    actual: &super::super::Drawing,
    expected: &super::super::Drawing,
    session: &crate::tenchu2::native::Session,
    graphics: &Graphics,
) {
    assert_eq!(
        actual.gaisen.as_ref().unwrap().models.imported_mesh_count(),
        expected
            .gaisen
            .as_ref()
            .unwrap()
            .models
            .imported_mesh_count(),
        "old cinematic equipment meshes accumulated"
    );
    let geometry = |drawing: &super::super::Drawing| {
        drawing
            .models
            .geometry(
                &session.world,
                &session.assets,
                &session.frame,
                graphics,
                Presentation {
                    show_hud: true,
                    ..Default::default()
                },
            )
            .unwrap()
    };
    let a = geometry(actual);
    let b = geometry(expected);
    let game = &session.gaisen.as_ref().unwrap().director.source;
    let original = |drawing: &super::super::Drawing| {
        let models = &drawing.gaisen.as_ref().unwrap().models;
        [
            render_mesh::characters(game, Some(models)),
            render_mesh::stage(&game.mission, &game.math, Some(models)),
        ]
    };
    for (a, b) in [
        (a.actors.expanded(), b.actors.expanded()),
        (a.terrain, b.terrain),
        (a.props, b.props),
        (a.effects.vertices, b.effects.vertices),
    ]
    .into_iter()
    .chain(original(actual).into_iter().zip(original(expected)))
    {
        assert!(
            bytemuck::cast_slice::<_, u8>(&a) == bytemuck::cast_slice::<_, u8>(&b),
            "incremental actor/world geometry or material binding changed"
        );
    }
}

#[test]
#[ignore = "requires both discs, TENCHU_MODEL_REVIEW and GPU; actor refresh retains authored cinematic handoffs, custom equipment and source-resource fallback"]
fn imported_style_refresh_keeps_cinematic_handoffs_and_fallback() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut donor = crate::tenchu2::native::models::donor(&assets).unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let custom = output.join(format!("custom-fixture-{}", std::process::id()));
    crate::visuals::export(&donor.mission, &custom).unwrap();
    let bodies = Pack::bodies(custom.to_str().unwrap()).unwrap();
    let unarmed = library
        .bodies
        .iter()
        .find(|body| {
            body.equipment
                .as_ref()
                .is_some_and(|gear| gear.attachments.is_empty())
        })
        .unwrap()
        .id
        .clone();
    for preset in [0, settings::presets::MODERN_HIGH] {
        let mut settings = Settings::default();
        settings.set_visual_preset(preset);
        settings.graphics.asset_pack = false;
        let graphics = settings.graphics.clone();
        let mut session = tests::session_stage(7, 1, 1);
        let saved = session.capture_state().unwrap();
        let vram = session.assets.sprites.vram.clone();
        let path = output.join(format!("imported-style-cinematic-{preset}.png"));
        let reference_path = output.join(format!("imported-style-cinematic-{preset}-full.png"));
        capture_frame(&vram, &graphics, &path, |renderer| {
            let mut drawing = super::super::Drawing::new(&session, &graphics, renderer)?;
            drawing.update(&session, renderer, None)?;
            assert!(drawing.cinematic);
            for (body, weapon) in [
                ("disc:0", "tenchu2-jp:tatu2"),
                ("tenchu2-jp:ayame", "tenchu2-jp:kagami"),
                ("pack:0000", ""),
                ("", unarmed.as_str()),
                ("", ""),
            ] {
                settings.player_model = body.into();
                settings.weapon_model = weapon.into();
                assert!(session.models.sync(
                    &mut session.world,
                    &mut session.assets,
                    &mut donor,
                    &library,
                    &bodies,
                    &settings
                )?);
                let world = postcard::to_allocvec(&session.world).unwrap();
                let source =
                    postcard::to_allocvec(&session.gaisen.as_ref().unwrap().director).unwrap();
                let revision = drawing.gaisen.as_ref().unwrap().vram_revision;
                assert!(drawing.refresh_actors(&session, &graphics, renderer)?);
                assert!(
                    drawing.cinematic,
                    "refresh reset cinematic terrain ownership"
                );
                assert_eq!(drawing.gaisen.as_ref().unwrap().vram_revision, revision);
                let mut reference = super::super::Drawing::new(&session, &graphics, renderer)?;
                compare(&drawing, &reference, &session, &graphics);
                reference.update(&session, renderer, None)?;
                drawing.update(&session, renderer, None)?;
                assert!(
                    bytemuck::cast_slice::<_, u8>(&drawing.scene.actor_vertices.expanded())
                        == bytemuck::cast_slice::<_, u8>(
                            &reference.scene.actor_vertices.expanded()
                        )
                );
                assert_eq!(postcard::to_allocvec(&session.world).unwrap(), world);
                assert_eq!(
                    postcard::to_allocvec(&session.gaisen.as_ref().unwrap().director).unwrap(),
                    source
                );
            }
            let mut ticks = 0;
            while session.cinematic() {
                session.step(0)?;
                drawing.tick(&session, &graphics)?;
                ticks += 1;
                assert!(ticks < 2000, "cinematic did not finish");
            }
            drawing.update(&session, renderer, None)?;
            assert!(!drawing.cinematic);
            let mut reference = super::super::Drawing::new(&session, &graphics, renderer)?;
            reference.update(&session, renderer, None)?;
            compare(&drawing, &reference, &session, &graphics);
            assert!(
                bytemuck::cast_slice::<_, u8>(&drawing.scene.actor_vertices.expanded())
                    == bytemuck::cast_slice::<_, u8>(&reference.scene.actor_vertices.expanded())
            );

            session.restore_state(&saved)?;
            assert!(session.cinematic());
            if !drawing.refresh_actors(&session, &graphics, renderer)? {
                drawing = super::super::Drawing::new(&session, &graphics, renderer)?;
            }
            drawing.update(&session, renderer, None)?;
            assert!(drawing.cinematic);
            for changed in 0..6 {
                let source = &mut session.gaisen.as_mut().unwrap().director.source;
                let before = postcard::to_allocvec(source).unwrap();
                match changed {
                    0 => {
                        Arc::make_mut(&mut source.mission.map);
                    }
                    1 => {
                        Arc::make_mut(&mut source.mission.objects);
                    }
                    2 => {
                        Arc::make_mut(&mut source.mission.models);
                    }
                    3 => {
                        Arc::make_mut(&mut source.mission.weapons.models);
                    }
                    4 => {
                        Arc::make_mut(&mut source.mission.weapons.grips);
                    }
                    _ => {
                        Arc::make_mut(&mut source.mission.common_models);
                    }
                }
                assert_eq!(postcard::to_allocvec(source).unwrap(), before);
                assert!(
                    !drawing.refresh_actors(&session, &graphics, renderer)?,
                    "reused changed source geometry"
                );
                drawing = super::super::Drawing::new(&session, &graphics, renderer)?;
                drawing.update(&session, renderer, None)?;
                assert!(drawing.cinematic);
                assert!(drawing.refresh_actors(&session, &graphics, renderer)?);
            }
            let mut reference = super::super::Drawing::new(&session, &graphics, renderer)?;
            reference.update(&session, renderer, None)?;
            capture_scene(
                &reference.scene,
                reference.view,
                &reference.texts,
                renderer,
                &reference_path,
            )?;
            drawing.update(&session, renderer, None)?;
            Ok((drawing.scene, drawing.view, drawing.texts))
        })
        .unwrap();
        assert!(
            std::fs::read(path).unwrap() == std::fs::read(reference_path).unwrap(),
            "cinematic refresh changed the rendered frame"
        );
    }
}
