use super::*;
use glam::Vec3;
use tenchu_rfd::{
    Pad,
    campaign::{Hero, Mission},
};

#[test]
#[ignore = "requires T1/RFD discs and GPU; construction review, not mission completion"]
fn gaisen_rfd_construction_review() -> Result<()> {
    use tenchu_assets::{darkness::props::Library, game::GameAssets};
    use tenchu_rfd::extra::source::GaisenMap;
    let t1_path = PathBuf::from(std::env::var_os("TENCHU_DISC").unwrap());
    let rfd_path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let source = GameAssets::open(crate::source::open_disc(&t1_path)?)?;
    let disc = crate::source::open_disc(&rfd_path)?;
    let library = Library::open(&disc)?;
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    for id in 0..11 {
        let preview = GaisenMap::load(&source, id)?.preview(&source, &disc, &library, 0, 1)?;
        eprintln!("T1 {id}: unfinished props {:?}", preview.missing_props);
        construction_review(
            &mut gpu,
            preview.map,
            &format!("extra-t1-{id}-construction"),
        )?;
    }
    Ok(())
}

#[test]
#[ignore = "requires T2/RFD discs and GPU; construction review, not mission completion"]
fn tenchu2_rfd_construction_review() -> Result<()> {
    use tenchu_assets::tenchu2::{layout::Layout, registry::Registry};
    let path = PathBuf::from(std::env::var_os("TENCHU2_DISC").unwrap());
    let disc = crate::source::open_disc(&path)?;
    let registry = Registry::load(&disc)?;
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    for layout in Layout::available(&disc)? {
        let preview = tenchu_rfd::extra::source::tenchu2_preview(&disc, &layout, &registry)?;
        eprintln!(
            "T2 {} map {}: unfinished props {}; special actors {:?}",
            layout.sequence,
            layout.map,
            preview.missing_props.len(),
            preview.special_actors
        );
        construction_review(
            &mut gpu,
            preview.map,
            &format!(
                "extra-t2-{}-map{}-construction",
                layout.sequence, layout.map
            ),
        )?;
    }
    Ok(())
}

fn construction_review(
    gpu: &mut Drawing,
    map: tenchu_rfd::extra::Prepared,
    name: &str,
) -> Result<()> {
    use crate::debug::inspection::Scene;
    gpu.reset();
    let image = gpu.texture([1280, 720]);
    let mut settings = Settings {
        show_hud: false,
        ..Default::default()
    };
    settings.graphics.asset_pack = false;
    settings.graphics.post.enabled = false;
    settings.graphics.rfd_stencil_shadows = false;
    settings.graphics.shading = false;
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let mut game = Game::open(
        crate::source::open_disc(&path)?,
        None,
        Box::new(fixtures::EndMovies),
    )?;
    game.advance_to_title()?;
    game.start_extra_stage(map, Hero::Rikimaru, 1)?;
    fixtures::wait_for_mission(
        &mut game,
        Mission {
            stage: 31,
            difficulty: 1,
            ..Default::default()
        },
    )?;
    for _ in 0..60 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    let mut camera = game.camera().ok_or("No extra-stage camera")?;
    camera.yaw = game.state().players[0].heading;
    camera.pitch = -0.25;
    camera.fov = 60.;
    camera.position =
        Vec3::from(game.state().players[0].position) - Vec3::Y * 80. - camera.forward() * 650.;
    for (suffix, projection) in [("", None), ("-wide", inspection::projection(&game, camera))] {
        gpu.draw(
            &game,
            &image,
            &Default::default(),
            &settings,
            &Debug::default(),
            projection,
        )?;
        if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
            crate::capture::read_image(
                &gpu.device,
                &gpu.queue,
                &image,
                &PathBuf::from(dir).join(format!("{name}{suffix}.png")),
            )?;
        }
    }
    assert!(game.state().players[0].health > 0.);
    Ok(())
}

#[test]
#[ignore = "requires RFD disc and GPU; extra-stage height/material regression with optional captures"]
fn extra_scenery_uses_native_materials_and_the_rendering_height_convention() -> Result<()> {
    use crate::debug::inspection::Scene;
    use tenchu_assets::darkness::props::Library;
    use tenchu_rfd::extra::{Prepared, Surface, scenery};
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let disc = crate::source::open_disc(&path)?;
    let library = Library::open(&disc)?;
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    let image = gpu.texture([800, 600]);
    let mut settings = Settings {
        show_hud: false,
        ..Default::default()
    };
    settings.graphics.asset_pack = false;
    settings.graphics.post.enabled = false;
    settings.graphics.rfd_stencil_shadows = false;
    settings.graphics.shading = false;
    let mut captures = Vec::new();
    for height in [0., -400.] {
        gpu.reset();
        let a = [-1000., height, 1000.];
        let b = [1000., height, 1000.];
        let c = [-1000., height, -1000.];
        let d = [1000., height, -1000.];
        let mut map = Prepared {
            name: "RFD scenery height fixture".into(),
            start: [0., height - 1., 0., 0.],
            surfaces: [[a, b, c], [c, b, d]]
                .map(|points| Surface {
                    points,
                    uv: points.map(|p| [p[0] / 100., p[2] / 100.]),
                    colors: [0xffff_ffff; 3],
                    flags: 0x20000,
                    texture: "tochi13".into(),
                    visible: true,
                })
                .into(),
            texture_groups: vec!["mapobj00.con".into(), "st00_a00.con".into()],
            textures: Vec::new(),
            actors: Vec::new(),
            animals: Vec::new(),
        };
        for (id, x) in [(107, -180.), (110, 180.)] {
            map.surfaces.extend(scenery::prop(
                &library.load(&disc, id)?,
                glam::Mat4::from_translation(Vec3::new(x, height, -300.)),
            )?);
        }
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        game.advance_to_title()?;
        game.start_extra_stage(map, Hero::Rikimaru, 1)?;
        fixtures::wait_for_mission(
            &mut game,
            Mission {
                stage: 31,
                difficulty: 1,
                ..Default::default()
            },
        )?;
        for _ in 0..60 {
            game.tick([Some(Pad::default()), None, None, None])?;
        }
        let mut camera = game.camera().ok_or("No extra-stage camera")?;
        camera.yaw = 0.;
        camera.pitch = -0.3;
        camera.fov = 50.;
        camera.position = Vec3::new(0., height - 80., -240.) - camera.forward() * 850.;
        gpu.draw(
            &game,
            &image,
            &Default::default(),
            &settings,
            &Debug::default(),
            inspection::projection(&game, camera),
        )?;
        if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
            crate::capture::read_image(
                &gpu.device,
                &gpu.queue,
                &image,
                &PathBuf::from(dir).join(format!("extra-scenery-height-{}.png", height as i32)),
            )?;
        }
        captures.push(crate::capture::read_pixels(
            &gpu.device,
            &gpu.queue,
            &image,
        )?);
    }
    let changed = captures[0]
        .chunks_exact(4)
        .zip(captures[1].chunks_exact(4))
        .filter(|(a, b)| {
            a.iter()
                .zip(b.iter())
                .take(3)
                .any(|(&a, &b)| a.abs_diff(b) > 8)
        })
        .count();
    assert!(
        changed < 800 * 600 / 20,
        "Vertical translation changed {changed} pixels"
    );
    Ok(())
}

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

#[test]
#[ignore = "requires a user-supplied Xbox disc and graphics adapter"]
fn stains_need_a_surface_but_airborne_particles_draw_over_the_sky() -> Result<()> {
    use tenchu_rfd::gpu::Particle;
    let game = artwork_mission(Mission {
        hero: Hero::Rikimaru,
        stage: 3,
        ..Default::default()
    })?;
    for backend in [wgpu::Backends::VULKAN, wgpu::Backends::GL] {
        let mut gpu = drawing_on(backend)?;
        let image = gpu.texture([640, 480]);
        for samples in [1, 4] {
            if !gpu.samples.contains(&samples) {
                continue;
            }
            let mut settings = Settings {
                show_hud: false,
                ..Default::default()
            };
            settings.graphics.samples = samples;
            gpu.draw(
                &game,
                &image,
                &Default::default(),
                &settings,
                &Debug::default(),
                None,
            )?;
            // The test triangle is on the near plane, away from all geometry.
            let mut render = |material: Option<u32>| -> Result<Vec<u8>> {
                let marks = material
                    .into_iter()
                    .flat_map(|material| {
                        [[-1., -1.], [3., -1.], [-1., 3.]].map(|[x, y]| Particle {
                            clip: [x, y, 0., 1.],
                            color: [1., 0., 0., 1.],
                            uv: [0.; 2],
                            material,
                        })
                    })
                    .collect();
                gpu.renderer.set_particles(
                    &gpu.device,
                    tenchu_assets::BLOOD_SHADER,
                    [marks, Vec::new()],
                    Vec::new(),
                    Default::default(),
                    [None; 2],
                );
                let mut encoder = gpu.device.create_command_encoder(&Default::default());
                gpu.renderer.draw(
                    &gpu.device,
                    &gpu.queue,
                    &game,
                    &mut encoder,
                    &image.create_view(&Default::default()),
                    [0., 0., 640., 480.],
                )?;
                gpu.queue.submit([encoder.finish()]);
                crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
            };
            let original = render(None)?;
            let stain = render(Some(Particle::SOLID | Particle::CONTACT))?;
            assert!(original == stain, "detached stain {backend:?} x{samples}");
            let drops = render(Some(Particle::SOLID))?;
            assert!(original != drops, "missing drops {backend:?} x{samples}");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc and GPU"]
fn estate_shelters_the_eaves_and_keeps_actors_in_the_wide_margins() -> Result<()> {
    use tenchu_rfd::Command;
    let mut game = artwork_mission(Mission {
        hero: Hero::Rikimaru,
        stage: 3,
        ..Default::default()
    })?;
    game.move_player(0, [970., -451., -10800.])?;
    for _ in 0..45 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    game.move_actor(11, [1542., -451., -10728.])?;
    for _ in 0..5 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    let original = *game.state();
    let mut ground = super::super::super::weather::Contacts::default();
    ground.update(&game, false, false);
    let outside = Vec3::from(original.players[0].position) - Vec3::Y * 130.;
    let sheltered = outside + Vec3::X * 800.;
    assert!(ground.surfaces.exposed(outside * 10., Vec3::Y));
    assert!(!ground.surfaces.exposed(sheltered * 10., Vec3::Y));

    let frame = game.frame();
    let camera = frame.primary_view().unwrap().matrix();
    let wide = aspect(camera, true);
    let mut bodies = std::collections::HashSet::new();
    for command in &frame.commands {
        if let Command::Draw(d) = command
            && d.culled
            && let Some(s) = d.skin()
        {
            let on_side = s.faces().filter_map(|f| s.triangle(f)).flatten().any(|p| {
                let v = (p * Vec3::new(1., -1., 1.)).extend(1.);
                let clip = wide * v;
                clip.w > 0.
                    && clip.x.abs() < clip.w
                    && clip.y.abs() < clip.w
                    && (camera * v).x.abs() > clip.w
            });
            if on_side {
                bodies.insert(s.model);
            }
        }
    }
    // The dog and guard are to the right of the original view.
    assert!(bodies.len() >= 2);
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    // A 4:3 target exercises an 864 x 486 fractional-scale viewport.
    let image = gpu.texture([864, 648]);
    let mut settings = Settings {
        rfd_widescreen: true,
        show_hud: false,
        ..Default::default()
    };
    settings.graphics.sky.enabled = true;
    settings.graphics.sky.time = 720;
    let mut render = |name: &str, settings: &Settings| -> Result<Vec<u8>> {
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
                &PathBuf::from(dir).join(format!("rfd-estate-{name}.png")),
            )?;
        }
        crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
    };
    let roof = render("sheltered", &settings)?;
    settings.graphics.sky.rfd_shelter = false;
    let exposed = render("exposed", &settings)?;
    assert!(roof != exposed);
    settings.graphics.sky.rfd_shelter = true;
    assert!(render("restored", &settings)? == roof);
    if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
        let image = gpu.texture([960, 540]);
        settings.graphics.sky.rfd_shelter = false;
        gpu.draw(
            &game,
            &image,
            &Default::default(),
            &settings,
            &Debug::default(),
            None,
        )?;
        crate::capture::read_image(
            &gpu.device,
            &gpu.queue,
            &image,
            &PathBuf::from(dir).join("rfd-estate-wide.png"),
        )?;
    }
    assert_eq!(*game.state(), original);
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc and GPU"]
fn cavern_pool_keeps_the_additive_water_tint_in_daylight() -> Result<()> {
    // Cross the streaming triggers in order before inspecting Onikage's pool.
    let mut game = river_scene()?;
    for point in [
        [9100., -5650., -10000.],
        [10400., -3760., -10700.],
        [12800., -3500., -11900.],
        [12000., -3600., -6860.],
    ] {
        game.move_player(0, point)?;
        for _ in 0..80 {
            game.tick([Some(Pad::default()), None, None, None])?;
        }
    }
    let mut camera = crate::debug::camera::Camera {
        position: Vec3::ZERO,
        yaw: 0.,
        pitch: -1.5,
        fov: 65.,
    };
    camera.position = Vec3::new(11430., -3555., -6783.) - camera.forward() * 1250.;
    let camera = inspection::projection(&game, camera);
    let mut settings = Settings::default();
    settings.set_visual_preset(MODERN_ULTRA);
    settings.show_hud = false;
    settings.graphics.sky.enabled = true;
    settings.graphics.sky.rfd_shelter = false;
    settings.graphics.sky.time = 720;
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    let image = gpu.texture([864, 648]);
    let mut render = |name: &str, settings: &Settings| -> Result<usize> {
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
                &PathBuf::from(dir).join(format!("rfd-cavern-{name}.png")),
            )?;
        }
        let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)?;
        Ok(pixels
            .chunks_exact(4)
            .filter(|p| p[0] > 200 && p[1] > 200)
            .count())
    };
    let ripples = render("water", &settings)?;
    settings.graphics.water.enabled = false;
    let base = render("disc", &settings)?;
    assert!(
        ripples < base + 864 * 648 / 50,
        "additive highlights {ripples} vs {base}"
    );
    settings.graphics.water.enabled = true;
    settings.graphics.sky.rfd_shelter = true;
    let sheltered = render("sheltered", &settings)?;
    assert!(
        sheltered < ripples,
        "sunlight should be limited to the opening"
    );
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc and GPU"]
fn estate_rain_and_daylight_stay_out_of_the_paper_room() -> Result<()> {
    let mut game = artwork_mission(Mission {
        hero: Hero::Rikimaru,
        stage: 3,
        ..Default::default()
    })?;
    for p in [
        [2100., -451., -10800.],
        [3500., -451., -9800.],
        [4200., -451., -10100.],
    ] {
        game.move_player(0, p)?;
        for _ in 0..65 {
            game.tick([Some(Pad::default()), None, None, None])?;
        }
    }
    let mut gpu = drawing_on(wgpu::Backends::VULKAN)?;
    let image = gpu.texture([864, 648]);
    let mut env = weather::Environment::default();
    let mut s = Settings::default();
    s.set_visual_preset(MODERN_ULTRA);
    s.show_hud = false;
    s.graphics.sky.time = 720;
    s.graphics.weather.mode = settings::WeatherMode::Rain;
    s.graphics.weather.amount = 100;
    s.graphics.weather.quality = 2;
    s.graphics.weather.streaks = 200;
    s.graphics.weather.distance = 20;
    s.graphics.sky.enabled = false;
    let mut ground = weather::Contacts::default();
    ground.update(&game, false, false);
    let head = Vec3::from(game.state().players[0].position) - Vec3::Y * 140.;
    for dx in [-75., 0., 75.] {
        let p = (head + Vec3::X * dx) * 10.;
        assert!(!ground.surfaces.exposed(p, s.graphics.weather.direction()));
    }
    env.weather.advance(&game, &s.graphics.weather, Some(180));
    let mut render = |name: &str, s: &Settings, env: &weather::Environment| -> Result<Vec<u8>> {
        gpu.draw(&game, &image, env, s, &Debug::default(), None)?;
        if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
            crate::capture::read_image(
                &gpu.device,
                &gpu.queue,
                &image,
                &PathBuf::from(dir).join(format!("rfd-room-{name}.png")),
            )?;
        }
        crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
    };
    let rain = render("rain", &s, &env)?;
    s.graphics.sky.enabled = true;
    s.graphics.weather.mode = settings::WeatherMode::Original;
    let day = render("day", &s, &Default::default())?;
    s.graphics.sky.rfd_shelter = false;
    let exposed = render("exposed", &s, &Default::default())?;
    let brightness = |image: &[u8]| image.chunks_exact(4).map(|p| u64::from(p[1])).sum::<u64>();
    assert!(brightness(&day) * 2 < brightness(&exposed));
    assert!(brightness(&rain) * 2 < brightness(&exposed));
    Ok(())
}

#[test]
fn all_areas_is_a_saved_rfd_camera_choice() {
    use crate::settings::{
        menu::{Item, Page, rows_for},
        runtime::Runtime,
    };
    let mut settings = Settings::default();
    let checkbox = |runtime, settings: &Settings| {
        rows_for(runtime, Page::Camera, settings, &Debug::default(), false)
            .into_iter()
            .find(|r| r.item == Item::RfdAllAreas)
    };
    assert!(checkbox(Runtime::Gaisen, &settings).is_none());
    assert!(checkbox(Runtime::Tenchu2, &settings).is_none());
    let row = checkbox(Runtime::Darkness, &settings).unwrap();
    assert_eq!(row.value, "Off");
    assert_eq!(Runtime::Darkness.unavailable(row.item), None);
    assert!(row.item.change_setting(&mut settings, 1));
    for preset in [MODERN_HIGH, MODERN_ULTRA] {
        settings.set_visual_preset(preset);
        assert_eq!(checkbox(Runtime::Darkness, &settings).unwrap().value, "On");
    }
    let mut restored: Settings =
        serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
    assert!(restored.rfd_all_areas);
    assert!(row.item.reset_setting(&mut restored));
    assert!(!restored.rfd_all_areas);
}

#[test]
#[ignore = "requires an Xbox disc and GPU, optional TENCHU_RFD_FRAMES"]
fn all_areas_fills_a_distant_free_camera_view_while_paused() -> Result<()> {
    let mut game = artwork_mission(Mission::default())?;
    for _ in 0..6 {
        game.tick([Some(Pad::default()), None, None, None])?;
    }
    let state = *game.state();
    let camera = inspection::projection(
        &game,
        crate::debug::camera::Camera {
            position: Vec3::new(16150., -680., -5250.),
            yaw: 0.,
            pitch: 0.,
            fov: 57.,
        },
    )
    .unwrap();
    let mut gpu = drawing()?;
    let image = gpu.texture([640, 480]);
    let mut draw = |name: &str, enabled: bool, retro: bool| -> Result<Vec<u8>> {
        let settings = Settings {
            show_hud: false,
            rfd_all_areas: enabled,
            retro,
            ..Default::default()
        };
        gpu.draw(
            &game,
            &image,
            &Default::default(),
            &settings,
            &Debug::default(),
            Some(camera),
        )?;
        if let Some(dir) = std::env::var_os("TENCHU_RFD_FRAMES") {
            crate::capture::read_image(
                &gpu.device,
                &gpu.queue,
                &image,
                &PathBuf::from(dir).join(format!("rfd-all-areas-{name}.png")),
            )?;
        }
        crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)
    };
    let off = draw("off", false, false)?;
    let on = draw("on", true, false)?;
    let changed = off
        .chunks_exact(640 * 4)
        .zip(on.chunks_exact(640 * 4))
        .map(|(a, b)| {
            a[320 * 4..]
                .chunks_exact(4)
                .zip(b[320 * 4..].chunks_exact(4))
                .filter(|(a, b)| a != b)
                .count()
        })
        .sum::<usize>();
    assert!(
        changed > 320 * 240,
        "only {changed} changed pixels in the unloaded half of the room"
    );
    let original = draw("original", false, true)?;
    assert!(draw("retro", true, true)? == original);
    assert!(draw("restored", true, false)? == on);
    assert!(draw("off-again", false, false)? == off);
    assert_eq!(game.state(), &state);
    Ok(())
}
