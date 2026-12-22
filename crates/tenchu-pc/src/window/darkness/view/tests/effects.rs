use super::*;

#[test]
#[ignore = "requires a user-supplied Xbox disc and a GPU"]
fn coatings_follow_displayed_ayame_and_both_blades() -> Result<()> {
    use tenchu_rfd::Pad;
    let mut gpu = drawing()?;
    let image = gpu.texture([1280, 960]);
    for weapons in [false, true] {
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
