use super::*;
use bytemuck::Zeroable;
use glam::Vec3;

#[test]
#[ignore = "requires GPU; authored background layers must compose in order without depth fighting or covering foreground"]
fn background_layers_preserve_order_at_different_depths() {
    let (mut renderer, target) = fixture(&Vram::default());
    let view = target.create_view(&Default::default());
    let camera = Mat4::perspective_rh(90.0_f32.to_radians(), 1.0, 50.0, 250_000.0);
    let quad = |depths: [f32; 4], color, extent: f32, sky| {
        let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
        [0, 1, 2, 1, 3, 2].map(|i| Vertex {
            position: [
                corners[i].0 * depths[i] * extent,
                corners[i].1 * depths[i] * extent,
                -depths[i],
            ],
            color,
            flags: render_mesh::DOUBLE_SIDED
                | render_mesh::UNLIT
                | if sky { render_mesh::SKY } else { 0 },
            opacity: 1.0,
            ..Vertex::zeroed()
        })
    };
    let foreground = renderer.upload(&quad([1000.0; 4], [0.0, 0.0, 1.0], 0.25, false));
    let mut graphics = crate::settings::Graphics {
        fog: false,
        ..Default::default()
    };
    for sky in [false, true] {
        graphics.sky.enabled = sky;
        renderer.configure(&graphics);
        renderer.daylight = sky.then(|| crate::visuals::sky::Daylight::at(720.0, &graphics.sky));
        for depth in [730.0, 9237.0, 133333.0] {
            let backgrounds = [
                quad(
                    [depth, depth * 2.3, depth * 3.7, depth * 1.7],
                    [1.0, 0.0, 0.0],
                    1.1,
                    true,
                ),
                quad(
                    [depth * 7.1, depth * 1.1, depth * 2.7, depth * 4.9],
                    [0.0, 1.0, 0.0],
                    1.1,
                    true,
                ),
            ]
            .map(|vertices| {
                renderer.upload_effects(render_effects::Geometry {
                    vertices: vertices.to_vec(),
                    batches: vec![render_effects::Batch {
                        range: 0..6,
                        blend: 0,
                    }],
                })
            });
            let mut capture = |layers: &[EffectMesh]| {
                renderer
                    .draw_lit(
                        &view,
                        camera,
                        SceneMeshes {
                            terrain: &[&foreground],
                            actors: &[],
                            backgrounds: layers,
                        },
                        None,
                        &[],
                        &[],
                    )
                    .unwrap();
                read_pixels(&renderer, &target)
            };
            let expected = capture(&backgrounds[1..]);
            let actual = capture(&backgrounds);
            assert!(
                actual == expected,
                "background order at depth {depth}, modern sky {sky}"
            );
            assert!(
                actual
                    .chunks_exact(4)
                    .filter(|p| p[1] > 200 && p[0] == 0)
                    .count()
                    > 3000
            );
            assert!(
                actual
                    .chunks_exact(4)
                    .filter(|p| p[2] > 200 && p[1] == 0)
                    .count()
                    > 200
            );
        }
    }
}

#[test]
#[ignore = "requires a graphics adapter; the day cycle moves actual shadows, supports lighting on its own, and disabling it restores the original image"]
fn sun_and_moon_cycle_moves_shadows_and_restores_original_rendering() {
    let (mut renderer, target) = fixture(&Vram::default());
    let view = target.create_view(&Default::default());
    let mut quad = |y: f32, size: f32| {
        let p = [
            [-size, y, -size],
            [size, y, -size],
            [-size, y, size],
            [size, y, size],
        ];
        renderer.upload(&[0, 1, 2, 1, 3, 2].map(|i| Vertex {
            position: p[i],
            color: [0.5; 3],
            flags: render_mesh::DOUBLE_SIDED,
            opacity: 1.0,
            ..Vertex::zeroed()
        }))
    };
    let ground = quad(0.0, 1500.0);
    let roof = quad(-500.0, 250.0);
    let camera = Mat4::orthographic_rh(-1500.0, 1500.0, -1500.0, 1500.0, 1.0, 10000.0)
        * Mat4::look_at_rh(Vec3::new(0.0, -3000.0, 0.0), Vec3::ZERO, Vec3::Z);
    let capture = |renderer: &mut Renderer, occluded: bool| {
        let casters = if occluded {
            vec![&ground, &roof]
        } else {
            vec![&ground]
        };
        renderer
            .draw_lit(
                &view,
                camera,
                crate::renderer::SceneMeshes::new(&[&ground], &[]),
                None,
                &[],
                &casters,
            )
            .unwrap();
        read_pixels(renderer, &target)
    };
    let original = capture(&mut renderer, false);
    let mut graphics = crate::settings::Graphics::default();
    graphics.sky.enabled = true;
    graphics.fog = false;
    graphics.lighting.directional.radius = 10;
    graphics.lighting.directional.resolution = 1024;
    renderer.configure(&graphics);
    let mut centers = Vec::new();
    for time in [540.0, 900.0] {
        renderer.daylight = Some(crate::visuals::sky::Daylight::at(time, &graphics.sky));
        let clear = capture(&mut renderer, false);
        let shaded = capture(&mut renderer, true);
        let shadow: Vec<_> = clear
            .chunks_exact(4)
            .zip(shaded.chunks_exact(4))
            .enumerate()
            .filter(|(_, (a, b))| a[0] > b[0].saturating_add(15))
            .map(|(index, _)| (index % 64) as f32)
            .collect();
        assert!(shadow.len() > 30);
        centers.push(shadow.iter().sum::<f32>() / shadow.len() as f32);
    }
    assert!((centers[0] - centers[1]).abs() > 12.0, "{centers:?}");
    renderer.configure(&crate::settings::Graphics::default());
    assert_eq!(original, capture(&mut renderer, false));
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU_SKY_REVIEW and a GPU; reviews time-of-day light on actual roof geometry with original and HD assets"]
fn day_cycle_on_actual_roof_geometry() {
    let disc = std::env::var_os("TENCHU_DISC").expect("Set TENCHU_DISC");
    let output = std::path::PathBuf::from(
        std::env::var_os("TENCHU_SKY_REVIEW").expect("Set TENCHU_SKY_REVIEW"),
    );
    std::fs::create_dir_all(&output).unwrap();
    let assets =
        tenchu_assets::game::GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap())
            .unwrap();
    let game = crate::session::Options::default().load(&assets).unwrap();
    let state = crate::session::tests::state(&game);
    let mut review = crate::capture::review::Review::new(&game.mission).unwrap();
    let models = review.models(&game.mission).unwrap();
    let stage = review.renderer.upload(&render_mesh::stage(
        &game.mission,
        &game.math,
        Some(&models),
    ));
    let camera = Mat4::perspective_rh(55.0_f32.to_radians(), 1280.0 / 720.0, 10.0, 200000.0)
        * Mat4::look_at_rh(
            Vec3::new(-48300.0, -7600.0, -39400.0),
            Vec3::new(-44667.0, -5000.0, -34667.0),
            Vec3::NEG_Y,
        );
    for (name, minutes, shadows, shading) in [
        ("noon", 720.0, true, true),
        ("night", 0.0, true, true),
        ("noon-no-shadows", 720.0, false, true),
        ("noon-no-baked", 720.0, true, false),
    ] {
        let mut graphics = crate::settings::Graphics::default();
        graphics.set_preset(3);
        graphics.fog = false;
        graphics.shading = shading;
        graphics.sky.enabled = true;
        graphics.lighting.shadows = shadows;
        review.renderer.daylight = Some(crate::visuals::sky::Daylight::at(minutes, &graphics.sky));
        review.configure(graphics);
        review
            .capture(
                camera,
                &[&stage],
                None,
                true,
                &output.join(format!("{name}.png")),
            )
            .unwrap();
    }
    assert_eq!(state, crate::session::tests::state(&game));
}

#[test]
#[ignore = "requires GPU; optional horizons and imported panorama compose behind geometry and disabling restores pixels"]
fn optional_backdrops_restore_original_and_import_panorama() {
    let (mut renderer, target) = fixture(&Vram::default());
    let view = target.create_view(&Default::default());
    let camera = Mat4::perspective_rh(75.0_f32.to_radians(), 1.0, 50.0, 250_000.0);
    let foreground = renderer.upload(&rectangle(-1000, 64, None, false, false, true));
    let capture = |renderer: &mut Renderer| {
        renderer.draw(&view, camera, &[&foreground], None).unwrap();
        read_pixels(renderer, &target)
    };
    let original = capture(&mut renderer);
    let mut graphics = crate::settings::Graphics::default();
    for kind in 0..4 {
        graphics.sky.stars = 100;
        graphics.sky.star_density = 100;
        graphics.sky.backdrop = kind;
        renderer.configure(&graphics);
        let pixels = capture(&mut renderer);
        assert_ne!(pixels, original);
        assert_eq!(
            pixels,
            capture(&mut renderer),
            "stable at a stopped logic tick"
        );
        let center = (32 * 64 + 32) * 4;
        assert_eq!(
            pixels[center..center + 4],
            original[center..center + 4],
            "foreground remains intact"
        );
    }
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, 4, 2);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&[20, 180, 230, 255].repeat(8))
            .unwrap();
    }
    graphics.sky.image = Some(std::sync::Arc::new(
        crate::level_editor::custom::Asset::import(
            "test panorama".into(),
            crate::level_editor::custom::Kind::Texture,
            png,
        )
        .unwrap(),
    ));
    graphics.sky.backdrop = 4;
    let saved = serde_json::to_string(&graphics).unwrap();
    graphics = serde_json::from_str(&saved).unwrap();
    renderer.configure(&graphics);
    let panorama = capture(&mut renderer);
    assert!(
        panorama
            .chunks_exact(4)
            .filter(|p| p[0] < 25 && p[1] > 170 && p[2] > 220)
            .count()
            > 1000
    );
    graphics.sky.twinkle = 100;
    graphics.sky.meteor_interval = 10;
    renderer.configure(&graphics);
    let animated = capture(&mut renderer);
    assert_ne!(animated, panorama);
    assert_eq!(animated, capture(&mut renderer));
    renderer.visual_time = 1.47;
    assert_ne!(animated, capture(&mut renderer));
    renderer.visual_time = 0.0;
    assert_eq!(animated, capture(&mut renderer));
    graphics.set_preset(0);
    assert!(graphics.sky.image.is_some());
    assert_eq!(graphics.preset(), 0);
    renderer.configure(&graphics);
    assert_eq!(capture(&mut renderer), original);
}

#[test]
#[ignore = "requires TENCHU_DISC, TENCHU_SKY_REVIEW and GPU; optional sky review above actual mission roofs"]
fn optional_sky_on_actual_mission() {
    let assets = tenchu_assets::game::GameAssets::open(
        crate::source::open_disc(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap(),
    )
    .unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_SKY_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let game = crate::session::Options::default().load(&assets).unwrap();
    let state = crate::session::tests::state(&game);
    let mut review = crate::capture::review::Review::new(&game.mission).unwrap();
    let stage = review
        .renderer
        .upload(&render_mesh::stage(&game.mission, &game.math, None));
    let camera = Mat4::perspective_rh(65.0_f32.to_radians(), 1280.0 / 720.0, 10.0, 200000.0)
        * Mat4::look_at_rh(
            Vec3::new(-48300.0, -7600.0, -39400.0),
            Vec3::new(-44667.0, -8500.0, -34667.0),
            Vec3::NEG_Y,
        );
    for (name, backdrop, stars) in [
        ("original", 0, 0),
        ("stars", 0, 70),
        ("mountains", 1, 70),
        ("forest", 2, 70),
        ("coast", 3, 70),
    ] {
        let mut graphics = crate::settings::Graphics {
            fog: false,
            ..Default::default()
        };
        graphics.sky.stars = stars;
        graphics.sky.star_density = 50;
        graphics.sky.backdrop = backdrop;
        graphics.sky.horizon = 70;
        review.configure(graphics);
        review
            .capture(
                camera,
                &[&stage],
                None,
                false,
                &output.join(format!("{name}.png")),
            )
            .unwrap();
    }
    assert_eq!(state, crate::session::tests::state(&game));
}
