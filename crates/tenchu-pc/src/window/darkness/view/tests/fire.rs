use super::*;

#[test]
#[ignore = "requires an Xbox disc and GPU; optional TENCHU_RFD_FRAMES captures"]
fn first_waterway_glow_stays_clipped_with_display_interpolation() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut game = Game::open(
        crate::source::open_disc(&path)?,
        None,
        Box::new(fixtures::EndMovies),
    )?;
    fixtures::enter_mission(&mut game, Default::default())?;
    let original = Settings::default();
    let mut interpolated = original.clone();
    interpolated.graphics.interpolation = true;
    let mut high = original.clone();
    high.graphics.set_preset(MODERN_HIGH);
    let mut ultra = original.clone();
    ultra.graphics.set_preset(MODERN_ULTRA);
    let mut no_heat = high.clone();
    no_heat.graphics.lighting.heat_shimmer = 0;
    let mut views = Vec::new();
    for (name, settings) in [
        ("original", original),
        ("original-interpolation", interpolated),
        ("high", high),
        ("ultra", ultra),
        ("no-heat", no_heat),
    ] {
        let gpu = drawing()?;
        let image = gpu.texture([640, 480]);
        views.push((name, settings, gpu, image, weather::Environment::default()));
    }
    let mut glows = 0;
    for tick in 0..140 {
        game.move_player(0, [1450., -451., -11383. + tick as f32 * 4.])?;
        game.tick([
            Some(tenchu_rfd::Pad {
                right: [12000, 0],
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
        glows += game.frame().commands.iter().filter(|cmd| {
            matches!(cmd, tenchu_rfd::Command::Draw(d) if d.layer == tenchu_rfd::EffectLayer::CameraRelative)
        }).count();
        let state = *game.state();
        for (name, settings, gpu, image, env) in &mut views {
            env.poses.advance(&game, settings);
            env.poses.alpha = 0.5;
            gpu.draw(&game, image, env, settings, &Debug::default(), None)?;
            if tick % 20 == 0 {
                let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, image)?;
                let orange = pixels
                    .chunks_exact(4)
                    .filter(|p| {
                        p[0] > 100
                            && u16::from(p[0]) > u16::from(p[1]) * 3 / 2
                            && u16::from(p[1]) > u16::from(p[2]) * 3 / 2
                    })
                    .count();
                eprintln!("{name} tick {tick}: {orange} orange pixels");
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    crate::capture::read_image(
                        &gpu.device,
                        &gpu.queue,
                        image,
                        &PathBuf::from(dir).join(format!("fire-{name}-{tick:03}.png")),
                    )?;
                }
                assert!(
                    orange < 2000,
                    "{name} tick {tick}: glow covered {orange} pixels"
                );
            }
        }
        assert_eq!(*game.state(), state);
    }
    assert!(
        glows > 0,
        "The native camera-relative eye batch was not exercised"
    );
    Ok(())
}
