use super::*;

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
            assert!(
                hud[1280 * 320 * 4..] == plain[1280 * 320 * 4..],
                "Shared status belongs at the top of an individual view"
            );
        }
    }
    Ok(())
}
