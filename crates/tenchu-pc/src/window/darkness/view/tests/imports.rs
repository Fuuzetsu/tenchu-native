use super::*;
use crate::debug::inspection::Scene;
use glam::Vec3;
use tenchu_rfd::{
    Pad, Tweaks,
    campaign::{Hero, Mission},
};

#[test]
#[ignore = "requires connected T1/T2 and Xbox discs and a GPU; optional TENCHU_RFD_FRAMES captures"]
fn imported_bodies_and_styles_pose_review() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut cast = cast::Cast::default();
    let mut menu = Menu::default();
    cast.load(&mut menu, true);
    assert!(menu.cast.status.is_empty(), "{}", menu.cast.status);
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    let image = gpu.texture([1280, 960]);
    let mut settings = Settings {
        show_hud: false,
        ..Default::default()
    };
    settings.graphics.post.enabled = false;
    settings.graphics.rfd_stencil_shadows = false;
    settings.graphics.shading = false;
    settings.graphics.bilinear = true;
    settings.graphics.exposure = 100;
    let mut debug = Debug::default();
    debug.photo_mode = true;
    for (id, hero) in [
        ("disc:0", Hero::Rikimaru),
        ("disc:1", Hero::Ayame),
        ("tenchu2-jp:rikimaru", Hero::Rikimaru),
        ("tenchu2-jp:ayame", Hero::Ayame),
        ("tenchu2-jp:tatumaru", Hero::Tesshu),
    ] {
        for borrowed in [false, true] {
            gpu.reset();
            let mut game = Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?;
            if borrowed {
                cast.select_style(&mut game, &path, 0, id)?;
            }
            game.set_tweaks(Tweaks {
                movesets: [Some(hero as u32), None],
                ..Default::default()
            });
            fixtures::enter_mission(
                &mut game,
                Mission {
                    hero,
                    stage: 3,
                    layout: 0,
                    difficulty: 1,
                },
            )?;
            cast.dress(&mut game, 0, id)?;
            let actors = game.actors().to_vec();
            for a in actors {
                game.move_actor(
                    a.slot,
                    [
                        a.position[0] + 30000.,
                        a.position[1],
                        a.position[2] + 30000.,
                    ],
                )?;
            }
            let mut env = weather::Environment::default();
            for tick in 0..195 {
                game.tick([
                    Some(Pad {
                        buttons: if tick == 60 { Pad::X } else { 0 },
                        left: if (120..180).contains(&tick) {
                            [12000, 18000]
                        } else {
                            [0; 2]
                        },
                        ..Default::default()
                    }),
                    None,
                    None,
                    None,
                ])?;
                env.poses.advance(&game, &settings);
                let mut camera = game.camera().unwrap();
                let target = Vec3::from(game.state().players[0].position) - Vec3::Y * 95.;
                camera.yaw = game.state().players[0].heading + 2.4;
                camera.pitch = -0.05;
                camera.fov = 42.;
                camera.position = target - camera.forward() * 360.;
                gpu.draw(
                    &game,
                    &image,
                    &env,
                    &settings,
                    &debug,
                    inspection::projection(&game, camera),
                )?;
                if ![55, 65, 75, 85, 100, 130, 160, 190].contains(&tick) {
                    continue;
                }
                if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
                    let file = PathBuf::from(dir).join(format!(
                        "import-{}-{}-{tick}.png",
                        id.replace(':', "-"),
                        if borrowed { "source" } else { "host" }
                    ));
                    crate::capture::read_image(&gpu.device, &gpu.queue, &image, &file)?;
                }
                assert_eq!(game.player_body(0), Some(id));
            }
        }
    }
    Ok(())
}
