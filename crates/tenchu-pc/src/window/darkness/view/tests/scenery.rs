use super::*;
use glam::Vec3;
use tenchu_rfd::{
    Pad,
    campaign::{Hero, Mission},
};

#[test]
#[ignore = "requires a user-supplied Xbox disc and GPU; optional TENCHU_RFD_FRAMES captures"]
fn paper_lantern_transmits_light_but_the_player_still_casts_a_shadow() -> Result<()> {
    let mut game = artwork_mission(Mission {
        hero: Hero::Rikimaru,
        stage: 3,
        ..Default::default()
    })?;
    game.move_player(0, [970., -451., -10800.])?;
    for _ in 0..45 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    let before = *game.state();
    let mut camera = crate::debug::camera::Camera {
        position: Vec3::ZERO,
        yaw: before.players[0].heading + 1.7,
        pitch: -0.2,
        fov: 50.,
    };
    camera.position =
        Vec3::from(before.players[0].position) - Vec3::Y * 90. - camera.forward() * 500.;
    let camera = inspection::projection(&game, camera);
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    let image = gpu.texture([800, 600]);
    let original = Settings {
        show_hud: false,
        ..Default::default()
    };
    let mut modern = original.clone();
    modern.graphics.lighting.enabled = true;
    modern.graphics.lighting.shadows = true;
    modern.graphics.lighting.ambient = 30;
    modern.graphics.lighting.intensity = 220;
    modern.graphics.exposure = 220;
    modern.graphics.rfd_stencil_shadows = false;
    let mut draw = |name: &str, settings: &Settings| -> Result<Vec<u8>> {
        gpu.draw(
            &game,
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
                &PathBuf::from(dir).join(format!("rfd-lantern-{name}.png")),
            )?;
        }
        crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
    };
    let baseline = draw("original", &original)?;
    let shadow = draw("shadow", &modern)?;
    modern.graphics.lighting.source_size = 0;
    let blocked = draw("blocked", &modern)?;
    let luminance = |pixels: &[u8]| -> u64 {
        pixels
            .chunks_exact(4)
            .map(|p| u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2]))
            .sum()
    };
    assert!(
        luminance(&shadow) > luminance(&blocked) + 10_000,
        "The paper housing must let its lamp illuminate the ground"
    );
    modern.graphics.lighting.source_size = 100;
    modern.graphics.lighting.shadows = false;
    let unshadowed = draw("unshadowed", &modern)?;
    assert!(
        luminance(&unshadowed) > luminance(&shadow) + 1_000,
        "The player and solid scenery must still occlude the lamp"
    );
    assert!(draw("restored", &original)? == baseline);
    assert_eq!(*game.state(), before);
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc and GPU"]
fn hiding_the_hud_hides_awareness_sparks_without_advancing_the_game() -> Result<()> {
    let mut game = artwork_mission(Mission {
        hero: Hero::Rikimaru,
        stage: 3,
        ..Default::default()
    })?;
    let guard = *game
        .actors()
        .iter()
        .find(|a| a.id == 23)
        .ok_or("No guard")?;
    let yaw = game.state().players[0].heading;
    game.move_player(
        0,
        [
            guard.position[0] + yaw.sin() * 150.,
            guard.position[1],
            guard.position[2] + yaw.cos() * 150.,
        ],
    )?;
    for _ in 0..90 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    assert!(game.frame().commands.iter().any(|c| matches!(c, tenchu_rfd::Command::Draw(d) if d.layer == tenchu_rfd::EffectLayer::AlertHud)));
    let state = *game.state();
    let mut gpu = drawing()?;
    let image = gpu.texture([640, 480]);
    let mut settings = Settings::default();
    settings.graphics.asset_pack = false;
    let mut frames = Vec::new();
    for visible in [true, false, true] {
        settings.show_hud = visible;
        gpu.draw(
            &game,
            &image,
            &Default::default(),
            &settings,
            &Debug::default(),
            None,
        )?;
        frames.push(crate::capture::read_pixels(
            &gpu.device,
            &gpu.queue,
            &image,
        )?);
    }
    let fire = |pixels: &[u8]| {
        (325..470)
            .flat_map(|y| (0..110).map(move |x| (y * 640 + x) * 4))
            .filter(|&i| {
                let p = &pixels[i..i + 4];
                p[0] > 100 && u16::from(p[0]) > 2 * u16::from(p[2]) && p[1] > 50
            })
            .count()
    };
    assert!(fire(&frames[0]) > 150, "Expected visible awareness sparks");
    assert!(
        fire(&frames[1]) < 20,
        "Awareness fire leaked through hidden HUD"
    );
    assert_eq!(frames[0], frames[2]);
    assert_eq!(*game.state(), state);
    Ok(())
}
