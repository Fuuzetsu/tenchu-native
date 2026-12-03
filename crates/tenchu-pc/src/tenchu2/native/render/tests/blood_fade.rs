use super::*;
use tenchu_core::tenchu2::effects::surface;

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
