use super::*;

#[test]
#[ignore = "requires all three owned discs; imported collision, native T2 heroes, guards and textured scenery"]
fn darkness_stages_on_native_heroes() {
    let path = crate::darkness::path().unwrap();
    let t1 = std::path::PathBuf::from(std::env::var_os("TENCHU_DISC").unwrap());
    let assets = crate::startup::open(&t1).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let output = std::env::var_os("TENCHU_RFD_REVIEW").map(std::path::PathBuf::from);
    if let Some(output) = &output {
        std::fs::create_dir_all(output).unwrap();
    }
    let resource = crate::source::open_disc(&path).unwrap();
    let stages = tenchu_assets::darkness::stages::available(&resource)
        .into_iter()
        .map(|stage| (usize::from(stage == 30), stage))
        .chain([(1, 0), (2, 0)]);
    for (hero, stage) in stages {
        let options = crate::session::Options {
            character: i16::from(hero == 1),
            ..Default::default()
        };
        let mission = crate::darkness::stages::prepare(
            &path,
            tenchu_assets::darkness::layout::Selection {
                stage,
                route: usize::from(hero == 1),
                ..Default::default()
            },
            32,
            &assets,
            options,
        )
        .unwrap();
        let floor = mission.stage.start[1];
        let guards = mission
            .enemies
            .iter()
            .map(|guard| guard.position)
            .collect::<Vec<_>>();
        let source = crate::tenchu2::native::gaisen::Source::open(
            &t1,
            0,
            options.character,
            1,
            options.language.unwrap_or_default(),
        )
        .unwrap()
        .with_mission(mission);
        let mut session = source
            .session(
                &disc,
                tenchu_core::tenchu2::world::Options {
                    hero,
                    difficulty: 2,
                    seed: 1,
                    inventory: Default::default(),
                },
                false,
                0,
            )
            .unwrap();
        let positions = session
            .world
            .actors
            .iter()
            .skip(1)
            .map(|a| a.actor.position.to_array())
            .collect::<Vec<_>>();
        assert_eq!(
            positions, guards,
            "T2 changed guard starts on stage {stage}"
        );
        for _ in 0..60 {
            session
                .step(0)
                .unwrap_or_else(|e| panic!("stage {stage}: {e}"));
        }
        assert_eq!(
            session.world.actors[session.world.player].actor.position.y, floor,
            "hero {hero} lost the starting floor in stage {stage}"
        );
        if !matches!(stage, 0 | 29 | 30) {
            continue;
        }
        if let Some(output) = &output {
            let graphics = Graphics {
                fog: false,
                asset_pack: false,
                ..Default::default()
            };
            let game = &session.gaisen.as_ref().unwrap().director.source;
            capture_frame(
                &game.mission.vram,
                &graphics,
                &output.join(format!("stage-{stage:02}-t2-{hero}.png")),
                |renderer| {
                    let mut drawing = Drawing::new(&session, &graphics, renderer)?;
                    drawing.update(&session, renderer, None)?;
                    Ok((drawing.scene, session.world.camera.view, Vec::new()))
                },
            )
            .unwrap();
        }
        let before = session.world.actors[session.world.player].actor.position;
        let saved = session.capture_state().unwrap();
        for _ in 0..12 {
            session.step(tenchu_core::tenchu2::input::UP).unwrap();
        }
        assert_ne!(
            session.world.actors[session.world.player].actor.position, before,
            "hero {hero} cannot leave the spawn"
        );
        session.restore_state(&saved).unwrap();
        assert_eq!(
            session.world.actors[session.world.player].actor.position,
            before
        );
        assert!(session.assets.level.darkness.is_some());
        let retry = source
            .session(
                &disc,
                tenchu_core::tenchu2::world::Options {
                    hero,
                    difficulty: 2,
                    seed: 1,
                    inventory: Default::default(),
                },
                false,
                0,
            )
            .unwrap();
        assert_eq!(retry.assets.level.gaisen, session.assets.level.gaisen);
    }
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU2_DISC and a resource disc; exercises all imported bodies on the three native T2 hero rigs"]
fn darkness_models_on_native_heroes() {
    use crate::settings::Settings;
    use crate::tenchu2::native::models;
    use crate::visuals::appearance::library::Library;
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let source = crate::source::open_disc(&crate::darkness::path().unwrap()).unwrap();
    let missing = crate::darkness::path()
        .unwrap()
        .join("unavailable-model-folder");
    let pack = crate::visuals::pack::Pack::remembered_bodies(missing.to_str().unwrap());
    assert!(!pack.player_models.is_empty());
    let mut donor = models::donor(&gaisen).unwrap();
    let layouts = tenchu_assets::tenchu2::layout::Layout::available(&disc).unwrap();
    let output = std::env::var_os("TENCHU_RFD_REVIEW").map(std::path::PathBuf::from);
    let library = Library::default();
    if let Some(output) = &output {
        std::fs::create_dir_all(output).unwrap();
    }
    for player in 0..3 {
        let sequence = layouts
            .iter()
            .find(|l| match player {
                0 => l.sequence < 100,
                1 => (100..185).contains(&l.sequence),
                _ => l.sequence >= 185,
            })
            .unwrap()
            .sequence;
        let mut session = super::super::super::Session::load(&disc, sequence, 1).unwrap();
        for tick in 0..60 {
            session
                .step(if (30..45).contains(&tick) {
                    tenchu_core::tenchu2::input::UP
                } else {
                    0
                })
                .unwrap();
        }
        let before = serde_json::to_vec(&session.world).unwrap();
        for id in pack.player_models.keys() {
            let settings = Settings {
                player_model: format!("pack:{id}"),
                ..Default::default()
            };
            assert!(
                session
                    .models
                    .sync(
                        &mut session.world,
                        &mut session.assets,
                        &mut donor,
                        &library,
                        &pack,
                        &settings
                    )
                    .unwrap()
            );
            assert_eq!(
                serde_json::to_vec(&session.world).unwrap(),
                before,
                "{id} changes simulation"
            );
        }
        let id = if source.is_xbox() {
            ["rfd/pl00", "rfd/pl01", "rfd/pl02"]
        } else {
            ["woh/00000000", "woh/005648d0", "woh/009c3f90"]
        }[player];
        let settings = Settings {
            player_model: format!("pack:{id}"),
            ..Default::default()
        };
        session
            .models
            .sync(
                &mut session.world,
                &mut session.assets,
                &mut donor,
                &library,
                &pack,
                &settings,
            )
            .unwrap();
        if let Some(output) = &output {
            let graphics = Graphics {
                fog: false,
                ..Default::default()
            };
            capture_frame(
                &session.assets.sprites.vram,
                &graphics,
                &output.join(format!("native-t2-{player}.png")),
                |renderer| {
                    let mut drawing = Drawing::new(&session, &graphics, renderer)?;
                    assert!(drawing.models.player.is_some());
                    let actor = &session.world.actors[session.world.player].actor;
                    let center =
                        Vec3::from(actor.position.to_array().map(|v| v as f32)) - Vec3::Y * 900.0;
                    let mut camera =
                        crate::debug::camera::Camera::from_view(session.world.camera.view, 300.0);
                    camera.focus(center, false);
                    drawing.camera = Some(camera);
                    drawing.show_hud = false;
                    drawing.update(&session, renderer, None)?;
                    Ok((drawing.scene, camera.source_view(), Vec::new()))
                },
            )
            .unwrap();
        }
        assert_eq!(serde_json::to_vec(&session.world).unwrap(), before);
    }
}

#[test]
#[ignore = "requires Gaisen, JP T2, a T3 resource disc and GPU"]
fn mixed_sources_guard_rendering() -> tenchu_assets::Result<()> {
    use crate::randomizer::{Document, Origin::*, Run, Source};
    let path = std::env::var_os("TENCHU_DISC").unwrap();
    let t2 = std::env::var_os("TENCHU2_DISC").unwrap();
    let mut playback = crate::tenchu2::native::campaign::Playback::load(
        crate::source::open_disc(t2.as_ref())?,
        9,
        2,
        17,
        Some([0; 21]),
        None,
    )?;
    playback.prepare_randomizer(Some(path.as_ref()))?;
    let mut doc = Document::for_source(Source::Tenchu2);
    doc.sources.enemies = Some([T3].into());
    doc.sources.items = Some([T1].into());
    doc.rules.mission = 1;
    playback.start_randomizer(Run::new(doc))?;
    let crate::tenchu2::native::campaign::Content::Gameplay(session) = &mut playback.content else {
        panic!("Expected a mission");
    };
    let graphics = Graphics {
        asset_pack: false,
        ..Default::default()
    };
    let output = std::env::var_os("TENCHU_RFD_REVIEW")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&output).map_err(|e| e.to_string())?;
    let guards: Vec<_> = session
        .assets
        .model_sources
        .iter()
        .filter(|(_, ids)| {
            ids.iter()
                .any(|s| s.starts_with("player/rfd/") || s.starts_with("player/woh/"))
        })
        .map(|(name, _)| name.clone())
        .collect();
    assert!(!guards.is_empty());
    let guard = session
        .world
        .actors
        .iter()
        .position(|agent| {
            session
                .assets
                .resources
                .registry
                .actor(agent.actor.definition_kind())
                .is_some_and(|a| guards.contains(&a.model))
        })
        .ok_or("Missing imported guard")?;
    // Put the replacement at the visible spawn to isolate its geometry
    // from level occlusion and the source actor's activation distance.
    let player = session.world.player;
    let point = session.world.actors[player].actor.position;
    for (index, agent) in session.world.actors.iter_mut().enumerate() {
        if index == guard {
            agent.actor.position = point;
            agent.actor.previous = point;
            agent.actor.flags &= !8;
            agent.actor.rotation.y = 2048;
        } else {
            agent.actor.flags |= 8;
        }
    }
    session.world.publish(guard, &session.assets);
    session.reset_interpolation()?;
    capture_frame(
        &session.assets.level.vram,
        &graphics,
        &output.join("mixed-guards.png"),
        |renderer| {
            let mut drawing = Drawing::new(session, &graphics, renderer)?;
            for name in &guards {
                assert!(drawing.models.bodies[name].has_skin());
            }
            drawing.update(session, renderer, None)?;
            Ok((drawing.scene, session.world.camera.view, Vec::new()))
        },
    )
}
