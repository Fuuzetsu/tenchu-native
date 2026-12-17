use super::*;

#[test]
#[ignore = "requires TENCHU_DISC; all six source kills retain gameplay and camera RNG; optional TENCHU_CAMERA_REVIEW captures the entering shot"]
fn cinematic_camera_across_source_kills() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let output = std::env::var_os("TENCHU_CAMERA_REVIEW").map(std::path::PathBuf::from);
    if let Some(output) = &output {
        std::fs::create_dir_all(output).unwrap();
    }
    for hero in 0..2 {
        for variant in 0..3 {
            let (mut game, _) = fixture(&assets, hero, variant);
            let mut camera = crate::visuals::stealth_camera::Camera::default();
            camera.tick(&game, true);
            let mut critical = 0;
            let mut changed = false;
            for tick in 0..330 {
                game.step(if tick == 30 {
                    tenchu_core::input::SQUARE
                } else if (240..270).contains(&tick) {
                    tenchu_core::input::UP
                } else {
                    0
                })
                .unwrap();
                let before = postcard::to_allocvec(&game).unwrap();
                camera.tick(&game, true);
                if game.camera.mode == tenchu_core::camera::Mode::Critical {
                    critical += 1;
                    let view = camera.sample(game.tick, 1.0).unwrap();
                    changed |= view != game.rendered_view;
                    if critical == 6
                        && variant == 0
                        && let Some(output) = &output
                    {
                        let settings = crate::settings::Settings::default();
                        crate::capture::frame_with_settings(
                            &game,
                            &output.join(format!("hero{hero}-source.png")),
                            &assets,
                            &settings,
                        )
                        .unwrap();
                        let mut presented: Game = postcard::from_bytes(&before).unwrap();
                        presented.rendered_view = view;
                        crate::capture::frame_with_settings(
                            &presented,
                            &output.join(format!("hero{hero}-smooth.png")),
                            &assets,
                            &settings,
                        )
                        .unwrap();
                    }
                }
                for alpha in [0.0, 0.25, 0.5, 0.75, 1.0] {
                    let _ = camera.sample(game.tick, alpha);
                }
                assert_eq!(postcard::to_allocvec(&game).unwrap(), before);
            }
            assert!(critical > 18 && changed, "hero {hero}, variant {variant}");
            assert_eq!(game.statistics.criticals, 1);
            assert!(camera.sample(game.tick, 1.0).is_none());
        }
    }
}
