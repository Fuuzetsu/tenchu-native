use super::*;
use tenchu_rfd::Pad;

#[test]
#[ignore = "requires an Xbox disc and GPU; optional TENCHU_RFD_FRAMES captures"]
fn individual_network_cameras_reveal_more_world_and_restore_local_split_screen() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    let image = gpu.texture([1280, 960]);
    let mut settings = Settings {
        show_hud: false,
        ..Default::default()
    };
    settings.graphics.post.enabled = false;
    for coop in [false, true] {
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::split_screen(&mut game, coop)?;
        let state = *game.state();
        let render =
            |gpu: &mut Drawing, slot, name: &str, settings: &Settings| -> Result<Vec<u8>> {
                gpu.player_view = slot;
                gpu.draw(
                    &game,
                    &image,
                    &Default::default(),
                    settings,
                    &Debug::default(),
                    None,
                )?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    crate::capture::read_image(
                        &gpu.device,
                        &gpu.queue,
                        &image,
                        &PathBuf::from(dir).join(format!(
                            "network-{}-{name}.png",
                            if coop { "coop" } else { "versus" }
                        )),
                    )?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
        gpu.reset();
        let split = render(&mut gpu, None, "split", &settings)?;
        let mut full = Vec::new();
        for slot in 0..2 {
            let pixels = render(
                &mut gpu,
                Some(slot),
                &format!("player-{}", slot + 1),
                &settings,
            )?;
            // Widening the lens keeps the old view's pixel scale in the central
            // half. Stretching or cropping a split-screen recording does not.
            let mut equal = 0;
            let mut count = 0;
            for y in 40..920 {
                for x in 0..640 {
                    let old = (y * 1280 + slot * 640 + x) * 4;
                    let new = (y * 1280 + 320 + x) * 4;
                    equal += usize::from(
                        split[old..old + 3]
                            .iter()
                            .zip(&pixels[new..new + 3])
                            .all(|(&a, &b)| a.abs_diff(b) <= 2),
                    );
                    count += 1;
                }
            }
            assert!(
                equal * 100 > count * 90,
                "{coop} player {slot}: {equal}/{count} retain their projected pixel scale"
            );
            full.push(pixels);
        }
        assert!(full[0] != full[1], "Each network slot needs its own camera");
        assert!(split == render(&mut gpu, None, "local-restored", &settings)?);
        assert_eq!(*game.state(), state);
        let mut modern = settings.clone();
        modern.graphics.set_preset(MODERN_ULTRA);
        modern.show_hud = true;
        modern.graphics.post.enabled = false;
        for slot in 0..2 {
            let hud = render(
                &mut gpu,
                Some(slot),
                &format!("modern-player-{}", slot + 1),
                &modern,
            )?;
            let mut hidden = modern.clone();
            hidden.show_hud = false;
            let plain = render(&mut gpu, Some(slot), "hud-hidden", &hidden)?;
            assert!(hud[..1280 * 320 * 4] != plain[..1280 * 320 * 4]);
            if coop {
                // The scroll sits to the left of the shared count, below the clock.
                assert!(
                    (106..166).any(|y| {
                        let start = (1280 * y + 536) * 4;
                        hud[start..start + 64 * 4] != plain[start..start + 64 * 4]
                    }),
                    "Player {slot} lost the collection icon"
                );
            }
            assert!(
                hud[1280 * 320 * 4..] == plain[1280 * 320 * 4..],
                "Shared status belongs at the top of an individual view"
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires an Xbox disc and GPU; nine native cameras and a checkpoint replay"]
fn arena_cameras_render_distinct_fighters_and_restore_the_same_future() -> Result<()> {
    room_cameras_and_restore(None)
}

#[test]
#[ignore = "requires an Xbox disc and GPU; independent story cameras and replay"]
fn story_room_cameras_render_distinct_fighters_and_restore_the_same_future() -> Result<()> {
    room_cameras_and_restore(Some(Default::default()))
}

fn room_cameras_and_restore(mission: Option<tenchu_rfd::campaign::Mission>) -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut game = Game::open(
        crate::source::open_disc(&path)?,
        None,
        Box::new(fixtures::EndMovies),
    )?;
    let stage = std::env::var("TENCHU_ARENA_STAGE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(13);
    game.start_arena(tenchu_rfd::arena::Arena {
        stage,
        mission,
        ..Default::default()
    })?;
    let mut pads = vec![Pad::default(); 9];
    for _ in 0..180 {
        game.tick_arena(&pads)?;
    }
    if mission.is_some() {
        for (slot, pad) in pads.iter_mut().enumerate() {
            pad.right = [6000 + slot as i16 * 2000, 0];
        }
        for _ in 0..60 {
            game.tick_arena(&pads)?;
        }
        pads.fill(Pad::default());
    }
    for slot in 0..if mission.is_some() { 1 } else { 2 } {
        let native = game.frame().world_view(slot as u32 * 320).unwrap();
        let arena = glam::Mat4::from_cols_array_2d(&game.arena_camera(slot).unwrap().view);
        assert!(
            native.view.abs_diff_eq(arena, 0.0001),
            "camera {slot}: {:?} {:?}",
            native.view,
            arena
        );
    }
    let models: std::collections::BTreeSet<_> = game
        .arena_players()
        .unwrap()
        .iter()
        .map(|p| p.model)
        .collect();
    assert_eq!(models.len(), 9);
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    let image = gpu.texture([1280, 960]);
    let mut settings = Settings {
        show_hud: false,
        ..Default::default()
    };
    settings.graphics.set_preset(MODERN_ULTRA);
    settings.graphics.post.enabled = false;
    let mut pictures = Vec::new();
    for slot in 0..9 {
        gpu.player_view = Some(slot);
        gpu.draw(
            &game,
            &image,
            &Default::default(),
            &settings,
            &Debug::default(),
            None,
        )?;
        if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
            crate::capture::read_image(
                &gpu.device,
                &gpu.queue,
                &image,
                &PathBuf::from(dir).join(format!(
                    "{}-player-{}.png",
                    if mission.is_some() { "story" } else { "arena" },
                    slot + 1
                )),
            )?;
        }
        let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)?;
        assert!(
            !pictures.contains(&pixels),
            "camera {slot} duplicated another player"
        );
        pictures.push(pixels);
    }
    let mut out = crate::rewind::Recorder::default();
    out.begin();
    game.capture(&mut out)?;
    let saved = out.finish()?;
    let before = game.arena_players().unwrap().to_vec();
    for (slot, pad) in pads.iter_mut().enumerate() {
        pad.left = [slot as i16 * 2000, 24000];
    }
    for _ in 0..30 {
        game.tick_arena(&pads)?;
    }
    let future = game.arena_players().unwrap().to_vec();
    game.restore(saved.decode()?)?;
    assert_eq!(game.arena_players().unwrap(), before);
    for _ in 0..30 {
        game.tick_arena(&pads)?;
    }
    assert_eq!(game.arena_players().unwrap(), future);
    Ok(())
}

#[test]
#[ignore = "requires an Xbox disc, isolated prefs and a GPU"]
fn rendered_coop_exit() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    let image = gpu.texture([960, 720]);
    let mut session = Session::new(path.clone(), crate::source::open_disc(&path)?, false, true)?;
    session.settings.rfd_unlock_multiplayer = true;
    for (stage, win) in [(23, false), (20, true)] {
        session.restart(Some(tenchu_rfd::campaign::Mission {
            stage,
            ..Default::default()
        }))?;
        let mut n = 0;
        let mut triggered = false;
        let mut ended = false;
        for tick in 0..2600 {
            let state = *session.game.state();
            if state.playing() && state.mission_time > 260 && !triggered {
                if win {
                    for i in 0..state.actors {
                        session.game.kill_actor(i)?;
                    }
                } else {
                    session.game.defeat_player()?;
                }
                triggered = true;
            }
            if state.mode == 11 {
                n += 1;
            }
            let buttons = if state.mode == 11 {
                match n {
                    65 => Pad::Y,
                    110 => Pad::A,
                    _ => 0,
                }
            } else if state.mode == 2 && tick % 15 == 0 {
                Pad::START
            } else {
                0
            };
            session.game.tick([
                Some(Pad {
                    buttons,
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
            session.tick_environment();
            session
                .practice
                .sync(&mut session.game, &session.settings, &mut session.debug)?;
            session.record_state();
            if n > 0 && session.title() {
                session.restart(None)?;
                ended = true;
            }
            if n > 0 && session.game.state().mode == 1 {
                assert_eq!(session.game.state().movie_frame, -1);
            }
            if n >= 100 || tick % 80 == 0 || n == 60 || n == 85 {
                if session.reset_drawing {
                    gpu.reset();
                    session.reset_drawing = false;
                }

                gpu.draw(
                    &session.game,
                    &image,
                    &session.environment,
                    &session.settings,
                    &session.debug,
                    None,
                )?;
            }
            if ended {
                break;
            }
        }
        assert!(ended);
    }
    Ok(())
}

#[test]
#[ignore = "requires an Xbox disc and a GPU"]
fn widescreen_preserves_vertical_scale_and_each_players_view() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    let image = gpu.texture([1280, 720]);
    let mut settings = Settings::default();
    settings.graphics.post.enabled = false;
    for split in [false, true] {
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        if split {
            fixtures::split_screen(&mut game, true)?;
        } else {
            fixtures::enter_mission(&mut game, Default::default())?;
            for _ in 0..180 {
                game.tick([Some(Pad::default()), None, None, None])?;
            }
        }
        let state = *game.state();
        gpu.reset();
        let views: &[_] = if split {
            &[(None, "split"), (Some(0), "p1"), (Some(1), "p2")]
        } else {
            &[(None, "story")]
        };
        for &(slot, name) in views {
            gpu.player_view = slot;
            let mut render = |wide| -> Result<Vec<u8>> {
                settings.rfd_widescreen = wide;
                gpu.draw(
                    &game,
                    &image,
                    &Default::default(),
                    &settings,
                    &Debug::default(),
                    None,
                )?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    crate::capture::read_image(
                        &gpu.device,
                        &gpu.queue,
                        &image,
                        &PathBuf::from(dir).join(format!("aspect-{name}-{wide}.png")),
                    )?;
                }
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let original = render(false)?;
            let wider = render(true)?;
            let halves = if split && slot.is_none() { 2 } else { 1 };
            for half in 0..halves {
                let mut equal = 0;
                let mut visible = 0;
                for y in 0..720 {
                    for x in 0..1280 / halves {
                        let new = (y * 1280 + half * 1280 / halves + x) * 4;
                        let rgb = &wider[new..new + 3];
                        if !(160 / halves..1120 / halves).contains(&x) {
                            visible += usize::from(rgb.iter().any(|&v| v > 5));
                            continue;
                        }
                        let old = (y * 1280 + 160 + half * 960 / halves + x - 160 / halves) * 4;
                        equal += usize::from(
                            original[old..old + 3]
                                .iter()
                                .zip(rgb)
                                .all(|(&a, &b)| a.abs_diff(b) <= 3),
                        );
                    }
                }
                assert!(
                    visible > 320 * 720 / halves / 4,
                    "{name} half {half} only {visible} side pixels"
                );
                assert!(
                    equal > 960 * 720 / halves * 85 / 100,
                    "{name} half {half} only {equal} retained pixels"
                );
            }
        }
        assert_eq!(*game.state(), state);
    }
    Ok(())
}
