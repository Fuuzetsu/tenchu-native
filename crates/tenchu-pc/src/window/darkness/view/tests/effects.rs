use super::*;

#[test]
#[ignore = "requires a user-supplied Xbox disc and a GPU"]
fn coatings_follow_displayed_ayame_and_both_blades() -> Result<()> {
    use tenchu_rfd::Pad;
    let mut gpu = drawing()?;
    let image = gpu.texture([1280, 960]);
    for weapons in [false, true] {
        gpu.reset();
        let mut game = guard_scene(if weapons { 100. } else { 220. })?;
        let mut marked = Settings::default();
        marked.graphics.interpolation = true;
        marked.graphics.smooth_models = true;
        marked.graphics.model_detail = 1;
        marked.graphics.models.characters = 1;
        marked.graphics.models.heroes = true;
        marked.graphics.blood.model_stains = !weapons;
        marked.graphics.blood.weapons = weapons;
        marked.graphics.blood.weapon_coverage = 200;
        marked.graphics.blood.weapon_metal_only = true;
        let mut clear = marked.clone();
        clear.graphics.blood = Default::default();
        let mut env = weather::Environment::default();
        for tick in 0..=if weapons { 175 } else { 351 } {
            let pad = Pad {
                buttons: if weapons && tick % 20 == 4 { Pad::X } else { 0 },
                ..Default::default()
            };
            game.tick([Some(pad), None, None, None])?;
            env.poses.advance(&game, &marked);
            env.blood.advance(&game, &marked.graphics.blood);
            if !(if weapons {
                [104, 126, 175]
            } else {
                [277, 332, 351]
            })
            .contains(&tick)
            {
                continue;
            }
            let state = *game.state();
            let mut changed = Vec::new();
            for (phase, alpha) in [("start", 0.), ("half", 0.5), ("end", 1.)] {
                env.poses.alpha = alpha;
                let mut frames = Vec::new();
                for (name, settings) in [("clear", &clear), ("coated", &marked)] {
                    gpu.draw(&game, &image, &env, settings, &Debug::default(), None)?;
                    if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                        let file = PathBuf::from(dir).join(format!(
                            "coating-{}-{tick}-{phase}-{name}.png",
                            if weapons { "blades" } else { "body" }
                        ));
                        crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                    }
                    frames.push(crate::capture::read_pixels(
                        &gpu.device,
                        &gpu.queue,
                        &image,
                    )?);
                }
                let count = frames[0]
                    .chunks_exact(4)
                    .zip(frames[1].chunks_exact(4))
                    .filter(|(a, b)| a != b)
                    .count();
                assert!(
                    count > 20 && count < 1280 * 960 / 20,
                    "weapons {weapons} tick {tick} phase {phase}: {count}"
                );
                if !weapons && tick == 332 {
                    // A curved lower-back patch used to have entire unstained
                    // triangles between its horizontal and vertical faces.
                    let covered = (648..678)
                        .flat_map(|y| (600..640).map(move |x| (y * 1280 + x) * 4))
                        .filter(|&i| frames[0][i..i + 4] != frames[1][i..i + 4])
                        .count();
                    assert!(
                        covered > 1100,
                        "gap across the back at {phase}: {covered}/1200"
                    );
                }
                changed.push(count);
            }
            eprintln!("coating weapons {weapons} tick {tick}: {changed:?}");
            assert_eq!(*game.state(), state);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc and a GPU"]
fn character_selection_heat_capture() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut game = Game::open(
        crate::source::open_disc(&path)?,
        None,
        Box::new(fixtures::EndMovies),
    )?;
    let mut original = drawing()?;
    let mut modern = drawing()?;
    let image = original.texture([640, 480]);
    let high_image = modern.texture([640, 480]);
    let standard = Settings::default();
    let mut high = standard.clone();
    high.graphics.set_preset(MODERN_HIGH);
    let environment = weather::Environment::default();
    let mut ticks = 0;
    fixtures::story(&mut game, true, |game| {
        if game.state().mode != 7 {
            return Ok(());
        }
        ticks += 1;
        original.draw(
            game,
            &image,
            &environment,
            &standard,
            &Debug::default(),
            None,
        )?;
        modern.draw(
            game,
            &high_image,
            &environment,
            &high,
            &Debug::default(),
            None,
        )?;
        if matches!(ticks, 150 | 151 | 250) {
            let pixels = crate::capture::read_pixels(&modern.device, &modern.queue, &high_image)?;
            let white = pixels
                .chunks_exact(4)
                .filter(|p| p[..3].iter().all(|&c| c > 250))
                .count();
            assert!(
                white < 640 * 480 / 40,
                "heat capture fed exposure back into {white} pixels"
            );
            if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                for (name, gpu, image) in [
                    ("original", &original, &image),
                    ("modern", &modern, &high_image),
                ] {
                    let path = PathBuf::from(&dir).join(format!("selector-{ticks}-{name}.png"));
                    crate::capture::read_image(&gpu.device, &gpu.queue, image, &path)?;
                }
            }
        }
        Ok(())
    })?;
    assert!(ticks >= 250);
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc and a GPU"]
fn mission_heat_at_close_and_clipped_camera_angles() -> Result<()> {
    use glam::{Mat4, Vec3};
    let mut game = guard_scene(220.)?;
    let flames: Vec<_> = game.lights().filter(|l| l.flame && !l.transient).collect();
    let mut center = None;
    for light in flames {
        game.move_player(0, (light.position + Vec3::new(150., 0., 150.)).to_array())?;
        for _ in 0..60 {
            game.tick([Some(tenchu_rfd::Pad::default()), None, None, None])?;
        }
        center = game.frame().commands.iter().find_map(|cmd| {
            let tenchu_rfd::Command::Draw(d) = cmd else {
                return None;
            };
            (d.layer == tenchu_rfd::EffectLayer::HeatHaze)
                .then(|| Vec3::from_slice(&d.device.transforms[6][3]))
        });
        if center.is_some() {
            break;
        }
    }
    let center = center.ok_or("No visible stage heat card")?;
    eprintln!("Mission 1 heat at {center:?}");
    let mut gpu = drawing()?;
    let image = gpu.texture([640, 480]);
    let mut settings = Settings::default();
    settings.graphics.set_preset(MODERN_HIGH);
    let env = weather::Environment::default();
    let state = *game.state();
    let projection = game.frame().primary_view().unwrap().projection;
    for (name, offset, aim) in [
        ("close", Vec3::new(0., 0., -25.), Vec3::ZERO),
        ("edge", Vec3::new(20., 0., -25.), Vec3::new(35., 0., 0.)),
        ("behind", Vec3::new(0., 0., 5.), Vec3::new(0., 0., 100.)),
    ] {
        let camera = projection * Mat4::look_at_lh(center + offset, center + aim, Vec3::Y);
        for _ in 0..40 {
            gpu.draw(
                &game,
                &image,
                &env,
                &settings,
                &Debug::default(),
                Some(camera),
            )?;
        }
        let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)?;
        let white = pixels
            .chunks_exact(4)
            .filter(|p| p[..3].iter().all(|&c| c > 250))
            .count();
        assert!(white < 640 * 480 / 4, "{name} heat obscured {white} pixels");
        if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
            crate::capture::read_image(
                &gpu.device,
                &gpu.queue,
                &image,
                &PathBuf::from(dir).join(format!("mission-heat-{name}.png")),
            )?;
        }
    }
    assert_eq!(*game.state(), state);
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc and a GPU"]
fn held_hurt_eyes_recover_visually_and_retro_restores() -> Result<()> {
    use glam::{Mat4, Vec3};
    let mut game = guard_scene(220.)?;
    for _ in 0..278 {
        game.tick([Some(tenchu_rfd::Pad::default()), None, None, None])?;
    }
    let guard = game.actors().iter().find(|a| a.id == 23).unwrap().slot;
    game.kill_actor(guard)?;
    for _ in 0..120 {
        game.tick([Some(tenchu_rfd::Pad::default()), None, None, None])?;
    }
    fixtures::held_hurt_expression(&mut game)?;
    let player = game.state().players[0];
    assert!(player.health > 0. && player.action == 0);
    let model = game.characters().find(|c| c.player).unwrap().model;
    let mut points = Vec::new();
    for command in &game.frame().commands {
        let tenchu_rfd::Command::Draw(draw) = command else {
            continue;
        };
        let Some(skin) = draw.skin() else { continue };
        if skin.model == model && skin.material() == "Eyes" {
            for face in skin.faces() {
                if let Some(triangle) = skin.triangle(face) {
                    points.extend(triangle);
                }
            }
        }
    }
    assert!(!points.is_empty());
    let center =
        points.iter().copied().sum::<Vec3>() / points.len() as f32 * Vec3::new(1., -1., 1.);
    let forward = Vec3::new(player.heading.sin(), 0., player.heading.cos());
    let projection = game.frame().primary_view().unwrap().projection;
    let camera = projection * Mat4::look_at_lh(center - forward * 45., center, Vec3::Y);
    let mut gpu = drawing()?;
    let image = gpu.texture([640, 480]);
    let original = Settings::default();
    let mut recovery = original.clone();
    recovery.graphics.recover_eyes = true;
    let mut retro = recovery.clone();
    retro.retro = true;
    let env = weather::Environment::default();
    let state = *game.state();
    let mut draw = |name: &str, settings: &Settings, game: &Game| -> Result<Vec<u8>> {
        gpu.draw(
            game,
            &image,
            &env,
            settings,
            &Debug::default(),
            Some(camera),
        )?;
        if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
            crate::capture::read_image(
                &gpu.device,
                &gpu.queue,
                &image,
                &PathBuf::from(dir).join(format!("eyes-{name}.png")),
            )?;
        }
        crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
    };
    let before = draw("original", &original, &game)?;
    let after = draw("recovered", &recovery, &game)?;
    let changed = before
        .chunks_exact(4)
        .zip(after.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        changed > 20 && changed < 640 * 480 / 10,
        "eye recovery changed {changed} pixels"
    );
    assert_eq!(before, draw("retro", &retro, &game)?);
    assert_eq!(after, draw("restored", &recovery, &game)?);
    assert_eq!(*game.state(), state);
    game.tick([
        Some(tenchu_rfd::Pad {
            buttons: tenchu_rfd::Pad::X,
            ..Default::default()
        }),
        None,
        None,
        None,
    ])?;
    assert_ne!(game.state().players[0].action, 0);
    assert_ne!(
        draw("attacking-original", &original, &game)?,
        draw("attacking-recovery", &recovery, &game)?
    );
    game.defeat_player()?;
    game.tick([Some(tenchu_rfd::Pad::default()), None, None, None])?;
    assert_eq!(
        draw("defeated-original", &original, &game)?,
        draw("defeated-recovery", &recovery, &game)?
    );
    Ok(())
}

#[test]
#[ignore = "requires Xbox disc and GPU; real blade contact and close-up coating comparisons"]
fn sword_blood_material_review() -> Result<()> {
    use tenchu_rfd::{
        Pad,
        campaign::{Hero, Mission},
    };
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    let image = gpu.texture([1280, 960]);
    for (name, hero, stage) in [("rikimaru", Hero::Rikimaru, 3), ("ayame", Hero::Ayame, 1)] {
        gpu.reset();
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero,
                stage,
                layout: 0,
                difficulty: 1,
            },
        )?;
        let guard = game
            .actors()
            .iter()
            .find(|a| a.id == 23 && a.health > 0.)
            .copied()
            .ok_or("No sword guard")?;
        let [x, y, z] = guard.position;
        let yaw = game.state().players[0].heading;
        game.move_player(0, [x + yaw.sin() * 150., y, z + yaw.cos() * 150.])?;
        let mut marked = Settings {
            show_hud: false,
            ..Default::default()
        };
        marked.graphics.set_preset(MODERN_HIGH);
        marked.graphics.post.enabled = false;
        marked.graphics.exposure = 200;
        marked.graphics.blood = Default::default();
        marked.graphics.bilinear = true;
        marked.graphics.blood.weapons = true;
        marked.graphics.blood.weapon_coverage = 140;
        marked.graphics.blood.weapon_metal_only = true;
        marked.graphics.blood.weapon_flow = 100;
        let mut clear = marked.clone();
        clear.graphics.blood.weapons = false;
        let mut env = weather::Environment::default();
        let mut age = 0;
        let mut captures = 0;
        for tick in 0..240 {
            game.tick([
                Some(Pad {
                    buttons: if age == 0 && tick % 20 == 4 {
                        Pad::X
                    } else {
                        0
                    },
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
            env.poses.advance(&game, &marked);
            env.blood.advance(&game, &marked.graphics.blood);
            if env
                .blood
                .weapon_coatings(&game, &marked.graphics.blood, 1.)
                .is_empty()
            {
                continue;
            }
            age += 1;
            let mut camera = crate::debug::inspection::Scene::camera(&game).unwrap();
            let target = glam::Vec3::from(game.state().players[0].position) - glam::Vec3::Y * 90.;
            camera.yaw = game.state().players[0].heading + 1.5;
            camera.pitch = -0.08;
            camera.fov = 37.;
            camera.position = target - camera.forward() * 310.;
            let camera = inspection::projection(&game, camera);
            if ![6, 35, 100].contains(&age) {
                gpu.draw(&game, &image, &env, &clear, &Debug::default(), camera)?;
                continue;
            }
            let before = *game.state();
            let mut frames = Vec::new();
            for (label, settings) in [("clear", &clear), ("coated", &marked)] {
                gpu.draw(&game, &image, &env, settings, &Debug::default(), camera)?;
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    let file = PathBuf::from(dir).join(format!("sword-{name}-{age}-{label}.png"));
                    crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                }
                frames.push(crate::capture::read_pixels(
                    &gpu.device,
                    &gpu.queue,
                    &image,
                )?);
            }
            let changed = frames[0]
                .chunks_exact(4)
                .zip(frames[1].chunks_exact(4))
                .filter(|(a, b)| a != b)
                .count();
            assert!(
                changed > 10 && changed < 1280 * 960 / 20,
                "{name} age {age}: {changed} changed pixels"
            );
            assert_eq!(*game.state(), before);
            captures += 1;
        }
        assert_eq!(captures, 3, "{name}: no retained blood from actual combat");
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc and a GPU"]
fn repeated_body_stains_match_a_fresh_render_on_the_same_tick() -> Result<()> {
    use tenchu_rfd::Pad;
    let mut game = guard_scene(220.)?;
    for _ in 0..=277 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    assert_eq!(game.wounds().len(), 1);
    let before = *game.state();
    let mut settings = Settings::default();
    settings.set_visual_preset(MODERN_ULTRA);
    settings.graphics.post.enabled = false;
    settings.graphics.blood = settings::Blood {
        model_stains: true,
        amount: 200,
        ..Default::default()
    };
    let mut gpu = drawing()?;
    let image = gpu.texture([640, 480]);
    let mut draw = |env: &weather::Environment| {
        gpu.draw(&game, &image, env, &settings, &Debug::default(), None)?;
        crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
    };
    let mut branch = weather::Environment::default();
    let mut fight = weather::Environment::default();
    let clean = draw(&branch)?;
    for env in [&mut branch, &mut fight] {
        env.blood.advance(&game, &settings.graphics.blood);
    }
    let first = draw(&fight)?;
    assert!(clean != first);
    // Previously the refined mesh exceeded a 256 MiB vertex buffer here.
    for _ in 1..50 {
        fight.blood.body_hits(&game, game.wounds());
    }
    let accumulated = draw(&fight)?;
    assert!(first != accumulated);
    assert!(first == draw(&branch)?);
    assert!(accumulated == draw(&fight)?);
    fight.blood.clear();
    assert!(clean == draw(&fight)?);
    assert_eq!(before, *game.state());
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc and a GPU"]
fn body_stain_eviction_and_restyling_in_both_views() -> Result<()> {
    use tenchu_rfd::Wound;
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut game = Game::open(
        crate::source::open_disc(&path)?,
        None,
        Box::new(fixtures::EndMovies),
    )?;
    fixtures::split_screen(&mut game, true)?;
    let before = *game.state();
    let hits: Vec<_> = game
        .characters()
        .filter(|c| c.player)
        .zip(before.players)
        .map(|(c, p)| Wound {
            model: c.model,
            position: glam::Vec3::from(p.position) - glam::Vec3::Y * 90.,
        })
        .collect();
    assert_eq!(hits.len(), 2);

    let mut gpu = drawing()?;
    let image = gpu.texture([640, 480]);
    let mut settings = Settings::default();
    settings.graphics.blood.model_stains = true;
    settings.graphics.blood.marks = 4;
    let mut draw = |env: &weather::Environment, settings: &Settings| {
        gpu.draw(&game, &image, env, settings, &Debug::default(), None)?;
        crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
    };
    let mut fight = weather::Environment::default();
    fight.blood.advance(&game, &settings.graphics.blood);
    let clean = draw(&fight, &settings)?;
    for _ in 0..2 {
        fight.blood.body_hits(&game, &hits);
    }
    let full = draw(&fight, &settings)?;
    for half in 0..2 {
        let side = half * 320 * 4..(half + 1) * 320 * 4;
        assert!(
            full.chunks_exact(640 * 4)
                .zip(clean.chunks_exact(640 * 4))
                .any(|(a, b)| a[side.clone()] != b[side.clone()]),
            "missing stains in view {half}"
        );
    }
    fight.blood.body_hits(&game, &hits);
    let retired = draw(&fight, &settings)?;
    assert!(full != retired);
    assert!(draw(&Default::default(), &settings)? == clean);
    assert!(draw(&fight, &settings)? == retired);

    settings.graphics.blood.amount = 50;
    fight.blood.advance(&game, &settings.graphics.blood);
    let pale = draw(&fight, &settings)?;
    assert!(pale != retired && pale != clean);
    settings.graphics.models.heroes = true;
    settings.graphics.smooth_models = true;
    let refined = draw(&fight, &settings)?;
    assert!(refined != draw(&Default::default(), &settings)?);
    assert!(refined == draw(&fight, &settings)?);
    assert_eq!(before, *game.state());
    Ok(())
}
