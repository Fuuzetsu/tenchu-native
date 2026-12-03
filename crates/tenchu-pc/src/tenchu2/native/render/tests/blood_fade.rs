use super::*;
use tenchu_core::tenchu2::effects::surface;

#[test]
#[ignore = "requires TENCHU2_DISC, TENCHU_MODEL_REVIEW and GPU; timed native blood expires even if its original fade was never rendered"]
fn configured_blood_fade_uses_recorded_logic_ticks() {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut session = super::super::super::Session::load(&disc, 1, 1).unwrap();
    session.step(0).unwrap();
    session.contact = Default::default();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let camera = crate::debug::camera::Camera {
        position: Vec3::new(63244.0, -3534.0, 4325.0),
        yaw: -1.655,
        pitch: -0.588,
        fov: 43.6,
    };
    let quad = surface::Quad {
        blood: Some(surface::Blood::Ground),
        image: surface::Image::Effect(2),
        position: Position::new(59774, 500, 4035),
        parent: None,
        corners: surface::Plane::flat().corners(600).unwrap(),
        color: [128; 3],
        blend: Blend::Opaque,
    };
    // Record the source transition without any presentation. Delayed rendering
    // must use this tick, rather than starting a new timer when it sees the mark.
    for tick in 100..=101 {
        session.frame.effects = Default::default();
        quad.clone().blood(
            if tick == 100 { 128 } else { 126 },
            &mut session.frame.effects.quads,
        );
        session.contact.record(tick, &session.frame.effects);
    }
    session.frame.effects = Default::default();
    for style in [
        crate::settings::BloodStyle::Original,
        crate::settings::BloodStyle::OriginalHd,
    ] {
        let mut graphics = Graphics {
            fog: false,
            asset_pack: false,
            blob_shadows: false,
            ..Default::default()
        };
        graphics.blood.ground = style;
        graphics.blood.conform_retained = false;
        graphics.blood.fade_seconds = 2;
        let mut images = Vec::new();
        for tick in [101, 131, 160, 161, 161] {
            session.world.tick = tick;
            let before = postcard::to_allocvec(&session.world).unwrap();
            let path = output.join(format!("timed-{style:?}-{tick}-{}.png", images.len()));
            capture_frame(&session.assets.sprites.vram, &graphics, &path, |renderer| {
                let mut drawing = Drawing::new(&session, &graphics, renderer)?;
                drawing.camera = Some(camera);
                drawing.show_hud = false;
                drawing.update(&session, renderer, None)?;
                let environment = drawing.scene.environment.as_mut().unwrap();
                let state = environment.capture_state();
                let saved = postcard::to_allocvec(&state).unwrap();
                environment.restore_state(postcard::from_bytes(&saved).unwrap());
                assert_eq!(
                    postcard::to_allocvec(&environment.capture_state()).unwrap(),
                    saved
                );
                assert_eq!(postcard::to_allocvec(&session.world).unwrap(), before);
                Ok((drawing.scene, camera.source_view(), Vec::new()))
            })
            .unwrap();
            images.push(
                crate::visuals::pack::decode_png(&std::fs::read(path).unwrap())
                    .unwrap()
                    .rgba,
            );
        }
        assert_eq!(images[3], images[4], "paused redraw changed the frame");
        let difference = |image: &[u8]| -> u64 {
            image
                .chunks_exact(4)
                .zip(images[3].chunks_exact(4))
                .map(|(a, b)| (0..3).map(|i| u64::from(a[i].abs_diff(b[i]))).sum::<u64>())
                .sum()
        };
        let differences: Vec<_> = images[..3].iter().map(|image| difference(image)).collect();
        eprintln!("{style:?} timed fade differences at start/half/last tick: {differences:?}");
        assert!(differences[0] > 100_000);
        assert!(differences[0] > differences[1] && differences[1] > differences[2]);
        assert!(differences[2] * 20 < differences[0]);
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC, TENCHU_MODEL_REVIEW and GPU; retail blood fades continuously through the opaque/mask boundary"]
fn original_blood_fade_keeps_coverage_and_reaches_the_background() {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut session = super::super::super::Session::load(&disc, 1, 1).unwrap();
    session.step(0).unwrap();
    let world = postcard::to_allocvec(&session.world).unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let camera = crate::debug::camera::Camera {
        position: Vec3::new(63244.0, -3534.0, 4325.0),
        yaw: -1.655,
        pitch: -0.588,
        fov: 43.6,
    };
    let mut results = Vec::new();
    for style in [
        crate::settings::BloodStyle::Original,
        crate::settings::BloodStyle::OriginalHd,
    ] {
        let mut graphics = Graphics {
            fog: false,
            asset_pack: false,
            blob_shadows: false,
            ..Default::default()
        };
        graphics.blood.ground = style;
        graphics.blood.death = style;
        graphics.blood.retain_original = false;
        for (kind, image) in [(surface::Blood::Ground, 2), (surface::Blood::Death, 4)] {
            let mut background = Vec::new();
            let mut differences = Vec::new();
            for fade in [-1, 128, 126, 64, 2, 0] {
                session.frame.effects = Default::default();
                session.contact = Default::default();
                if fade >= 0 {
                    surface::Quad {
                        blood: Some(kind),
                        image: surface::Image::Effect(image),
                        position: Position::new(59774, 500, 4035),
                        parent: None,
                        corners: surface::Plane::flat().corners(600).unwrap(),
                        color: [128; 3],
                        blend: Blend::Opaque,
                    }
                    .blood(fade, &mut session.frame.effects.quads);
                }
                let path = output.join(format!("fade-{style:?}-{kind:?}-{fade}.png"));
                capture_frame(&session.assets.sprites.vram, &graphics, &path, |renderer| {
                    let mut drawing = Drawing::new(&session, &graphics, renderer)?;
                    drawing.camera = Some(camera);
                    drawing.show_hud = false;
                    drawing.update(&session, renderer, None)?;
                    assert_eq!(postcard::to_allocvec(&session.world).unwrap(), world);
                    Ok((drawing.scene, camera.source_view(), Vec::new()))
                })
                .unwrap();
                let image =
                    crate::visuals::pack::decode_png(&std::fs::read(path).unwrap()).unwrap();
                if fade < 0 {
                    background = image.rgba;
                } else {
                    let difference: u64 = image
                        .rgba
                        .chunks_exact(4)
                        .zip(background.chunks_exact(4))
                        .map(|(actual, background)| {
                            (0..3)
                                .map(|i| u64::from(actual[i].abs_diff(background[i])))
                                .sum::<u64>()
                        })
                        .sum();
                    differences.push(difference);
                }
            }
            eprintln!(
                "{style:?} {kind:?}: background differences at fade 128/126/64/2/0: {differences:?}"
            );
            results.push((style, kind, differences));
        }
    }
    for (style, kind, differences) in results {
        let [opaque, start, middle, end, gone] = differences[..] else {
            unreachable!()
        };
        assert!(opaque > 100_000, "fixture did not draw visible blood");
        assert!(
            start * 100 > opaque * 80,
            "{style:?} {kind:?} popped away at fade onset: {differences:?}"
        );
        assert!(
            start > middle && middle > end,
            "{style:?} {kind:?} did not fade: {differences:?}"
        );
        assert_eq!(gone, 0, "{style:?} {kind:?} did not reach the background");
    }
}
