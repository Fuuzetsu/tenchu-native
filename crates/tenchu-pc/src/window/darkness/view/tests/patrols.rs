use super::*;
use crate::randomizer::{Document, Enemies, Run, Source};
use tenchu_rfd::{Command, EffectLayer, Pad};

#[test]
#[ignore = "requires connected T1/T2 and Xbox discs; full cross-game enemy pools"]
fn full_patrol_pools_load_missions_and_replay_without_allocating_unused_slots() -> Result<()> {
    use crate::randomizer::{Origin, Player};
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut cast = cast::Cast::default();
    cast.load(&mut Menu::default(), true);
    let catalog = cast.randomizer_catalog();
    for stage in [3, 8] {
        for sources in [
            vec![Origin::T1],
            vec![Origin::T2],
            vec![Origin::T1, Origin::T2, Origin::T3],
        ] {
            let mut document = Document::for_source(Source::Darkness);
            document.seed = "rfd-showcase-random-t2-32".into();
            document.rules.mission = stage;
            document.rules.layout = 1;
            document.rules.player = Player::Chosen;
            document.rules.character = 0;
            document.sources.enemies = Some(sources.into_iter().collect());
            let run = Run::new(document);
            let (_, mission, rules) = run.darkness(&catalog)?;
            let mut game = Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?;
            game.advance_to_title()?;
            game.start_challenge(mission, rules)?;
            cast.dress_patrols(&mut game, &run.darkness_bodies(&catalog))?;
            fixtures::wait_for_mission(&mut game, mission)?;
            let guard = game
                .actors()
                .iter()
                .find(|a| game.patrol_body(a.slot as usize).is_some())
                .ok_or("The full pool needs a borrowed patrol")?;
            let [x, y, z] = guard.position;
            game.move_player(0, [x - 240., y, z])?;
            for _ in 0..90 {
                game.tick([Some(Pad::default()), None, None, None])?;
            }
            assert!(game.frame().commands.iter().any(|c| matches!(c,
                Command::Draw(d) if d.layer == EffectLayer::PatrolOutfit)));
            let mut out = crate::rewind::Recorder::default();
            out.begin();
            game.capture(&mut out)?;
            let saved = out.finish()?;
            for _ in 0..30 {
                game.tick([Some(Pad::default()), None, None, None])?;
            }
            let future = (*game.state(), game.actors().to_vec());
            game.restore(saved.decode()?)?;
            for _ in 0..30 {
                game.tick([Some(Pad::default()), None, None, None])?;
            }
            assert_eq!((*game.state(), game.actors().to_vec()), future);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires connected T1/T2 and Xbox discs and a GPU; optional TENCHU_RFD_FRAMES captures"]
fn borrowed_patrols_keep_rfd_behavior_and_survive_rewind_and_original_graphics() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut cast = cast::Cast::default();
    let mut menu = Menu::default();
    cast.load(&mut menu, true);
    assert!(menu.cast.status.is_empty(), "{}", menu.cast.status);
    let catalog = cast.randomizer_catalog();
    let ids = ["disc:", "tenchu2-jp:"].map(|prefix| {
        catalog
            .actors
            .iter()
            .find(|entry| entry.enemy && entry.id.starts_with(prefix))
            .map(|entry| entry.id.clone())
            .expect("Connected humanoid guards")
    });
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    let image = gpu.texture([1280, 960]);
    let mut settings = Settings {
        show_hud: false,
        ..Default::default()
    };
    settings.graphics.post.enabled = false;
    settings.graphics.shading = false;
    settings.graphics.exposure = 150;
    let mut run = Run::new(Document::for_source(Source::Darkness));
    run.document.rules.enemies = Enemies::Original;
    let (_, mission, rules) = run.darkness(&catalog)?;
    for id in ids {
        gpu.reset();
        let open = || {
            Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )
        };
        let mut original = open()?;
        let mut game = open()?;
        for current in [&mut original, &mut game] {
            current.advance_to_title()?;
            current.start_challenge(mission, rules.clone())?;
        }
        cast.dress_patrols(&mut game, &vec![Some(id.clone()); 128])?;
        for current in [&mut original, &mut game] {
            fixtures::wait_for_mission(current, mission)?;
        }
        let guard = *game.actors().iter().find(|actor| actor.id == 23).unwrap();
        assert_eq!(game.patrol_body(guard.slot as usize), Some(id.as_str()));
        let [x, y, z] = guard.position;
        for current in [&mut original, &mut game] {
            current.move_player(0, [x - 240., y, z])?;
        }
        for tick in 0..90 {
            let pad = Pad {
                buttons: if tick == 50 { Pad::X } else { 0 },
                ..Default::default()
            };
            for current in [&mut original, &mut game] {
                current.tick([Some(pad), None, None, None])?;
            }
            assert_eq!(game.state(), original.state(), "{id} tick {tick}");
            assert_eq!(game.actors(), original.actors(), "{id} tick {tick}");
        }
        assert!(
            game.frame().commands.iter().any(|command| matches!(command,
            Command::Draw(draw) if draw.layer == EffectLayer::PatrolOutfit)),
            "{id} rig was not drawn"
        );
        let guard = game.actors().iter().find(|a| a.slot == guard.slot).unwrap();
        let mut camera = crate::debug::camera::Camera {
            position: glam::Vec3::ZERO,
            yaw: guard.heading + 1.8,
            pitch: -0.1,
            fov: 50.,
        };
        camera.position =
            glam::Vec3::from(guard.position) - glam::Vec3::Y * 80. - camera.forward() * 350.;
        let camera = inspection::projection(&game, camera);
        let slot = guard.slot;
        let mut render = |game: &Game, name: &str, settings: &Settings| -> Result<Vec<u8>> {
            gpu.draw(
                game,
                &image,
                &Default::default(),
                settings,
                &Debug::default(),
                camera,
            )?;
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                crate::capture::read_image(
                    &gpu.device,
                    &gpu.queue,
                    &image,
                    &PathBuf::from(dir).join(format!("patrol-{}-{name}.png", id.replace(':', "-"))),
                )?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
        };
        let before = render(&original, "native", &settings)?;
        let borrowed = render(&game, "borrowed", &settings)?;
        assert!(before != borrowed);
        settings.retro = true;
        let native_retro = render(&original, "native-original-graphics", &settings)?;
        assert!(
            native_retro != render(&game, "original-graphics", &settings)?,
            "Original graphics changed the gameplay enemy selection"
        );
        settings.retro = false;
        assert!(borrowed == render(&game, "modern-restored", &settings)?);
        let mut out = crate::rewind::Recorder::default();
        out.begin();
        game.capture(&mut out)?;
        let saved = out.finish()?;
        let state = *game.state();
        for _ in 0..12 {
            game.tick([Some(Pad::default()), None, None, None])?;
        }
        let future = *game.state();
        game.restore(saved.decode()?)?;
        assert_eq!(*game.state(), state);
        assert_eq!(game.patrol_body(slot as usize), Some(id.as_str()));
        assert!(borrowed == render(&game, "restored", &settings)?);
        for _ in 0..12 {
            game.tick([Some(Pad::default()), None, None, None])?;
        }
        assert_eq!(*game.state(), future);
    }
    Ok(())
}
