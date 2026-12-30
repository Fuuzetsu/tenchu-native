use super::{Assets, Control, Graphics, Hero, Mission, Projection, ReadAt, Result, Save, World};
use crate::{
    capture,
    rewind::{Recorder, Snapshot},
};
use glam::Vec3;
use tenchu_kurenai::{
    camera::Camera,
    checkpoint::WorldSnapshot,
    ground::Ground,
    particles::render::{self, Primitive, Texture},
};

pub(super) fn step(w: &mut World) -> Result<()> {
    w.tick_coop(
        [&Default::default(), &Default::default()],
        [Control::default(); 2],
        &mut || 4,
    )
}

pub(super) fn load(assets: &Assets<impl ReadAt>, episode: u8, destination: Vec3) -> Result<World> {
    let save = Save::default();
    let mut w = save
        .loadout(Hero::for_episode(episode).unwrap())
        .load_world(assets, 0, Mission::new(episode.into(), 1), &save)?;
    w.enable_coop(assets, 0)?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    // Place the other player before priority 23000's first setup pass.
    let point = w.floor_below(destination).unwrap();
    let p = w.partner.as_mut().unwrap();
    let unit = &mut p.player;
    unit.actor.position = point;
    unit.actor.stage_position = point;
    unit.actor.previous_stage_position = point;
    unit.actor.rotation.y = 2.5;
    unit.model.set_position(point);
    unit.model.set_direction(unit.actor.rotation);
    p.camera = Camera::new(unit, &p.data.camera);
    for _ in 0..3 {
        step(&mut w)?;
    }
    w.mission.game.fade.alpha = 0.;
    Ok(w)
}

pub(super) fn checkpoint(w: &World) -> Result<Snapshot> {
    let mut r = Recorder::default();
    w.capture(&mut r)?;
    r.finish()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_partner_weather() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    for (point, expected) in [
        (
            Vec3::new(4000., -5000., -10500.),
            vec![43, 25, 25, 25, 25, 24, 24],
        ),
        (Vec3::new(8100., -5000., -7100.), vec![135, 134, 43]),
    ] {
        let w = load(&assets, 0, point)?;
        let stage = &w.mission.particles.stage;
        assert_eq!(
            stage.weather_frames(false).map(|f| f.0).collect::<Vec<_>>(),
            [43]
        );
        assert_eq!(
            stage
                .partner_weather_frames(false)
                .map(|f| f.0)
                .collect::<Vec<_>>(),
            expected
        );
    }
    // Straddle the source's X=3000 visibility edge. The extra visible
    // leaf tasks on P2 use no gameplay rolls or timer readings.
    let mut seeds = Vec::new();
    for x in [2999., 3001.] {
        let mut world = load(&assets, 0, Vec3::new(x, -5000., -7700.))?;
        let mut reads = 0;
        for _ in 0..8 {
            world.tick_coop(
                [&Default::default(), &Default::default()],
                [Control::default(); 2],
                &mut || {
                    reads += 1;
                    4
                },
            )?;
        }
        let leaves = world
            .mission
            .particles
            .stage
            .partner_weather_frames(false)
            .any(|f| f.0 == 134);
        assert_eq!(leaves, x > 3000.);
        seeds.push((world.mission.random, reads));
    }
    assert_eq!(seeds[0], seeds[1]);
    let mut w = load(&assets, 13, Vec3::new(5900., -8000., -7350.))?;
    let stage = &w.mission.particles.stage;
    let primary = stage.weather_frames(false).collect::<Vec<_>>();
    let second = stage.partner_weather_frames(false).collect::<Vec<_>>();
    let p = &w.partner.as_ref().unwrap().player;
    assert_eq!(second.len(), 15);
    for ((k, origin, drops), bone) in second.iter().zip([24, 21, 18, 17, 14, 13, 10]) {
        assert_eq!(
            (*k, *origin, drops.len()),
            (268, p.model.bone_position(bone), 2)
        );
    }
    let ground = Ground::new(&w.stage);
    let mut landed = 0;
    for ((kind, _, a), (other, _, b)) in primary.iter().zip(&second) {
        assert_eq!(kind, other);
        for (first, local) in a.iter().zip(*b) {
            assert_eq!((first.life, first.color), (local.life, local.color));
            if *kind == 145 {
                assert_eq!(local.position.y, ground.rain_height(local.position).y - 1.5);
                landed += 1;
            }
            if matches!(*kind, 143..=145 | 253) {
                assert!(first.position.distance(local.position) > 1000.);
            }
        }
    }
    assert_eq!(landed, 32);
    // The two thunder banks share timing. A remote camera looking along
    // its own horizon needs its own strike positions.
    let count = |camera, bank, precipitation| {
        let projection = w.projection_for(camera);
        let view = Projection::player(
            tenchu_kurenai::player::View {
                eye: projection.eye,
                target: projection.target.with_y(projection.eye.y),
                ..Default::default()
            },
            450.,
        );
        let mut bolts = 0;
        render::draw_with_precipitation(
            &w,
            view,
            view.eye,
            bank,
            precipitation,
            |texture, _, shape| {
                if let (Texture::Page(5), Primitive::Quad(q)) = (texture, shape)
                    && q[0].uv == [32., 130.]
                {
                    bolts += 1;
                }
            },
        );
        bolts
    };
    for i in 0..=1 {
        assert_eq!(count(i, i, true), 120);
        assert!(count(i, 1 - i, true) < 120);
        assert_eq!(count(i, i, false), 0);
    }
    assert_eq!(w.mission.particles.stage.weather_fields(), 3);
    let sample = |w: &World, paused| {
        w.mission
            .particles
            .stage
            .partner_weather_frames(paused)
            .filter(|f| f.0 == 143)
            .flat_map(|f| f.2)
            .map(|p| (p.position, p.life))
            .collect::<Vec<_>>()
    };
    let after = sample(&w, true);
    assert!(!after.is_empty());
    for (a, b) in sample(&w, false).iter().zip(&after) {
        assert_eq!(a.1 - 1, b.1);
    }
    w.mission.game.paused = true;
    for _ in 0..5 {
        step(&mut w)?;
    }
    assert_eq!(sample(&w, true), after);
    assert_eq!(w.mission.particles.stage.weather_fields(), 3);
    w.mission.game.paused = false;
    let state = checkpoint(&w)?;
    for _ in 0..64 {
        step(&mut w)?;
    }
    assert_eq!(w.mission.particles.stage.weather_fields(), 67);
    let expected = checkpoint(&w)?.bytes()?;
    w.restore(state.decode::<WorldSnapshot>()?)?;
    assert_eq!(w.mission.particles.stage.weather_fields(), 3);
    assert_eq!(sample(&w, true), after);
    for _ in 0..64 {
        step(&mut w)?;
    }
    assert!(checkpoint(&w)?.bytes()? == expected);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_partner_weather_viewports() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = load(&assets, 13, Vec3::new(5900., -8000., -7350.))?;
    for _ in 0..24 {
        step(&mut w)?;
    }
    let before = checkpoint(&w)?.bytes()?;
    let mut g = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    use crate::settings::{Weather, WeatherMode};
    let mut draw = |camera: Option<usize>, mode: WeatherMode| -> Result<_> {
        g.options.network_view = camera;
        g.options.weather = Weather {
            mode,
            quality: 2,
            amount: 100,
            wind: 25,
            heading: 240,
            ..Default::default()
        };
        let size = if camera.is_none() {
            [768, 288]
        } else {
            [384, 288]
        };
        let target = g.gpu.capture_target(size);
        g.draw(&assets, &w, &target)?;
        if let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW") {
            let tag = camera.map_or("split", |i| if i == 1 { "peer" } else { "lead" });
            let tag = if mode == WeatherMode::Original {
                tag.to_owned()
            } else {
                format!("{tag}-{}", mode.name())
            };
            capture::read_image(
                &g.gpu.device,
                &g.gpu.queue,
                &target,
                &std::path::Path::new(&dir).join(format!("kurenai-weather-{tag}.png")),
            )?;
        }
        capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
    };
    let original = draw(None, WeatherMode::Original)?;
    let clear = draw(None, WeatherMode::Clear)?;
    assert!(clear != original);
    for mode in [
        WeatherMode::Original,
        WeatherMode::Rain,
        WeatherMode::Snow,
        WeatherMode::Blizzard,
    ] {
        let split = draw(None, mode)?;
        for index in 0..2 {
            let local = draw(Some(index), mode)?;
            let width = 384 * 4;
            // Shifting the viewport origin can move a filtered sample across
            // a subpixel boundary. Require a mean RGB error below one level.
            let mut error = 0;
            for (r, row) in split.chunks_exact(width * 2).zip(local.chunks_exact(width)) {
                error += r[index * width..(index + 1) * width]
                    .chunks_exact(4)
                    .zip(row.chunks_exact(4))
                    .map(|(a, b)| {
                        (0..3)
                            .map(|c| usize::from(a[c].abs_diff(b[c])))
                            .sum::<usize>()
                    })
                    .sum::<usize>();
            }
            assert!(error < 384 * 288 * 3, "camera {index} RGB error {error}");
        }
        for index in 0..2 {
            let differs = split
                .chunks_exact(768 * 4)
                .zip(clear.chunks_exact(768 * 4))
                .any(|(a, b)| {
                    let x = index * 384 * 4;
                    a[x..x + 384 * 4] != b[x..x + 384 * 4]
                });
            assert!(differs, "{} left camera {index} clear", mode.name());
        }
        assert!(split == draw(None, mode)?);
    }
    assert!(original == draw(None, WeatherMode::Original)?);
    assert!(before == checkpoint(&w)?.bytes()?);
    Ok(())
}

#[test]
fn kurenai_weather_settings_affect_presentation_only() {
    use crate::settings::{
        Settings, WeatherMode,
        menu::{Item, Page, rows_for},
        presets::{MODERN_HIGH, MODERN_ULTRA},
        runtime::Runtime,
    };
    let runtime = Runtime::Kurenai;
    assert!(runtime.pages().contains(&Page::Weather));
    let mut settings = Settings::default();
    let rows = rows_for(
        runtime,
        Page::Weather,
        &settings,
        &Default::default(),
        false,
    );
    for item in [
        Item::Weather,
        Item::WeatherAmount,
        Item::WeatherHeading,
        Item::WeatherWind,
        Item::WeatherDistance,
        Item::WeatherQuality,
        Item::Wetness,
        Item::RainReflections,
        Item::PuddleCoverage,
        Item::PoolingSpeed,
        Item::SnowCover,
        Item::SnowDrift,
        Item::Footprints,
        Item::FootprintSeconds,
        Item::ClearFootprints,
        Item::RainHaze,
        Item::RainStreaks,
        Item::RoofRunoff,
        Item::RunoffAmount,
        Item::ClearWeather,
        Item::StormInterval,
        Item::StormLightning,
        Item::StormBolts,
        Item::StormThunder,
        Item::ThunderStyle,
        Item::RainVolume,
        Item::WindVolume,
    ] {
        assert!(rows.iter().any(|row| row.item == item));
        assert_ne!(runtime.help(item, "fallback"), "fallback");
    }
    assert!(rows.iter().all(|row| row.item != Item::BakedSnowFootprints));
    assert_eq!(
        settings.rendering().graphics.weather.mode,
        WeatherMode::Original
    );
    assert!(Item::Weather.change_setting(&mut settings, 3));
    for (preset, quality) in [(MODERN_HIGH, 1), (MODERN_ULTRA, 2)] {
        settings.graphics.set_preset(preset);
        assert_eq!(settings.graphics.weather.mode, WeatherMode::Snow);
        assert_eq!(settings.graphics.weather.quality, quality);
        settings.retro = true;
        assert_eq!(
            settings.rendering().graphics.weather.mode,
            WeatherMode::Original
        );
        settings.retro = false;
    }
    settings.graphics.set_preset(0);
    assert_eq!(settings.graphics.weather.mode, WeatherMode::Original);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_dry_bridge_weather() -> Result<()> {
    use crate::settings::{Weather, WeatherMode};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut w = save.loadout(Hero::for_episode(3).unwrap()).load_world(
        &assets,
        0,
        Mission::new(3, 1),
        &save,
    )?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    for _ in 0..120 {
        w.tick(&Default::default(), Control::default(), &mut || 7)?;
    }
    w.mission.game.fade.alpha = 0.;
    let state = checkpoint(&w)?;
    let mut g = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let eye = w.projection().eye;
    g.options.widescreen = true;
    g.options.focal = 360.;
    g.options.camera = Some(tenchu_kurenai::player::View {
        eye,
        target: eye + Vec3::new(-340., 80., 25.),
        ..Default::default()
    });
    g.options.samples = crate::settings::edit::supported_samples(g.gpu.sample_counts(), 4);
    let target = g.gpu.capture_target([1024, 576]);
    let mut render = |world: &World, weather: &Weather, tag: &str, detail| -> Result<Vec<u8>> {
        g.options.surface_detail = detail;
        g.options.surface_strength = 65;
        g.options.weather = weather.clone();
        g.draw(&assets, world, &target)?;
        if !tag.is_empty()
            && let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW")
        {
            capture::read_image(
                &g.gpu.device,
                &g.gpu.queue,
                &target,
                &std::path::Path::new(&dir).join(format!("kurenai-weather-bridge-{tag}.png")),
            )?;
        }
        capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
    };
    let mut draw = |world: &World, weather: &Weather, tag: &str| render(world, weather, tag, 0);
    let mut settings = Weather::default();
    let dry = draw(&w, &settings, "original")?;
    settings.mode = WeatherMode::Clear;
    assert!(dry == draw(&w, &settings, "")?);
    settings.mode = WeatherMode::Rain;
    settings.amount = 0;
    assert!(dry == draw(&w, &settings, "")?);
    settings.amount = 100;
    settings.quality = 2;
    settings.streaks = 0;
    settings.runoff = false;
    settings.wetness = 0;
    settings.puddles = 0;
    settings.haze = 0;
    assert!(dry == draw(&w, &settings, "")?);
    settings.haze = 100;
    let mist = draw(&w, &settings, "surface-haze")?;
    assert!(mist != dry);
    settings.haze = 0;
    settings.streaks = 100;
    settings.heading = 90;
    let rain = draw(&w, &settings, "rain")?;
    assert!(dry != rain);
    settings.heading = 270;
    assert!(rain != draw(&w, &settings, "")?);
    settings.mode = WeatherMode::Snow;
    settings.snow = 0;
    settings.wind = 0;
    let snow = draw(&w, &settings, "snow")?;
    settings.haze = 100;
    assert!(snow == draw(&w, &settings, "")?);
    settings.haze = 0;
    settings.quality = 0;
    let low = draw(&w, &settings, "")?;
    let changed = |pixels: &[u8]| pixels.iter().zip(&dry).filter(|(a, b)| a != b).count();
    assert!(changed(&snow) > changed(&low));
    assert!(checkpoint(&w)?.bytes()? == state.bytes()?);

    // Rebuild the same picture from a restored field, even after a seek
    // and a different amount of work at the intervening camera.
    settings.quality = 2;
    for _ in 0..30 {
        w.tick(&Default::default(), Control::default(), &mut || 7)?;
    }
    assert!(snow != draw(&w, &settings, "")?);
    // Twenty seconds into a dry stage, compare the optional surface effects
    // without changing camera, packet order or particle positions.
    for _ in 0..1050 {
        w.tick(&Default::default(), Control::default(), &mut || 7)?;
    }
    w.mission.game.fade.alpha = 0.;
    let late = checkpoint(&w)?;
    let plain = draw(&w, &Weather::default(), "surface-dry")?;
    let flakes = draw(&w, &settings, "surface-flakes")?;
    settings.snow = 100;
    let settled = draw(&w, &settings, "surface-snow")?;
    let delta = |a: &[u8], b: &[u8]| {
        a.chunks_exact(4)
            .zip(b.chunks_exact(4))
            .filter(|(a, b)| a[..3] != b[..3])
            .count()
    };
    assert!(delta(&flakes, &settled) > 1000);
    settings.mode = WeatherMode::Rain;
    settings.wetness = 100;
    settings.reflections = 0;
    settings.streaks = 0;
    let wet = draw(&w, &settings, "surface-wet")?;
    assert!(delta(&plain, &wet) > 1000);
    assert!(
        wet.chunks_exact(4)
            .zip(plain.chunks_exact(4))
            .filter(|(a, b)| a[0] < b[0])
            .count()
            > 1000
    );
    settings.pooling = 1000;
    settings.puddles = 100;
    let pooled = draw(&w, &settings, "surface-puddles")?;
    assert!(delta(&wet, &pooled) > 100);
    settings.reflections = 100;
    let highlights = draw(&w, &settings, "surface-reflections")?;
    assert!(delta(&pooled, &highlights) > 1000);
    assert!(plain == draw(&w, &Weather::default(), "")?);
    assert!(late.bytes()? == checkpoint(&w)?.bytes()?);
    w.restore(state.decode::<WorldSnapshot>()?)?;
    settings.mode = WeatherMode::Snow;
    settings.snow = 0;
    settings.streaks = 100;
    assert!(snow == draw(&w, &settings, "")?);
    w.restore(late.decode::<WorldSnapshot>()?)?;
    settings.snow = 100;
    assert!(settled == draw(&w, &settings, "")?);
    let flakes = render(&w, &settings, "surface-relief", 2)?;
    settings.snow = 0;
    assert!(delta(&flakes, &render(&w, &settings, "", 2)?) > 1000);
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_surface_weather_uses_directional_shelter() -> Result<()> {
    use super::{
        Mesh,
        gpu::{self, Gpu, WeatherSurface},
    };
    use crate::{
        settings::{Weather, WeatherMode},
        visuals::weather::SurfaceWeather,
    };
    use glam::{Mat4, Vec4};
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let roof = [
        [-3000., 500., -1800.],
        [0., 500., -1800.],
        [-3000., 500., 1800.],
        [0., 500., 1800.],
    ];
    let mut surface = WeatherSurface::new(&gpu, &[0, 1, 2, 2, 1, 3].map(|i| roof[i]));
    let texture = gpu.upload(&[tenchu_assets::pixels::Image {
        size: [1, 1],
        rgba: vec![80, 80, 80, 255],
    }]);
    let mut tile = super::material_tests::quad(1., 1., [255; 3]);
    tile.texture = Some(0);
    for vertex in &mut tile.vertices {
        let [x, y, _] = vertex.position;
        vertex.position = [x * 200., 100., y * 100.];
    }
    let mut floor = Mesh::default();
    floor.scenery_batch(texture, &tile, 0x44, Vec3::ZERO, true);
    floor.upload(&gpu);
    let target = gpu.capture_target([128, 32]);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(
        &Mat4::from_cols(Vec4::X / 200., Vec4::Z / 200., Vec4::Y / 100., Vec4::W)
            .to_cols_array_2d(),
    );
    view[5][1] = 1.;
    let mut draw = |mode, wind| -> Result<[u8; 2]> {
        let sample = SurfaceWeather {
            wet: f32::from(mode == WeatherMode::Rain),
            snow: f32::from(mode != WeatherMode::Rain),
            ..Default::default()
        };
        let weather = Weather {
            mode,
            wind,
            heading: 90,
            reflections: 0,
            quality: 2,
            ..Default::default()
        };
        surface.prepare(&gpu, Mat4::IDENTITY, None, sample, &weather, None);
        gpu.draw(&target, &view, [0., 0., 128., 32.], true, |gpu, pass| {
            floor.bind(pass);
            gpu.stage_batch(pass, &floor, 0..floor.batches.len(), Some(&surface));
        });
        let image = capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
        Ok([32, 96].map(|x| image[(16 * 128 + x) * 4]))
    };
    let rain = draw(WeatherMode::Rain, 0)?;
    let snow = draw(WeatherMode::Snow, 0)?;
    let blowing = draw(WeatherMode::Blizzard, 55)?;
    assert!(rain[0] == 80 && rain[1] < 65, "{rain:?}");
    assert!(snow[0] == 80 && snow[1] > 140, "{snow:?}");
    assert_eq!(blowing[1], 80);
    assert_eq!(rain, draw(WeatherMode::Rain, 0)?);
    sheltered_mist(&mut gpu)
}

fn sheltered_mist(gpu: &mut super::gpu::Gpu) -> Result<()> {
    use super::{
        Aspect, Mesh,
        gpu::{self, WeatherSurface},
    };
    use crate::settings::{Weather, WeatherMode};
    use glam::Mat4;
    // A white wall 11 metres ahead. Only the left half of the view is
    // roofed. Move the principal point so the roof edge is off-centre.
    let projection = Projection::camera(
        tenchu_kurenai::player::View {
            eye: Vec3::ZERO,
            target: Vec3::Z,
            ..Default::default()
        },
        340.,
        glam::vec2(2112., 2048.),
        0.,
    );
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&Aspect::Original.clip(projection.matrix));
    view[5][1] = 1.;
    view[14] = [1. / 340., 0., 0., 0.];
    view[15] = [0., 1. / (340. * 0.625), 0., 0.];
    view[16] = [-2112. / 340., -2048. / (340. * 0.625), 1., 0.];
    let roof = [
        [-14000., -7000., -500.],
        [0., -7000., -500.],
        [-14000., -7000., 12000.],
        [0., -7000., 12000.],
    ];
    let mut surface = WeatherSurface::new(gpu, &[0, 1, 2, 2, 1, 3].map(|i| roof[i]));
    let mut tile = super::material_tests::quad(1100., 1., [180; 3]);
    for vertex in &mut tile.vertices {
        vertex.position[0] *= 1400.;
        vertex.position[1] *= 800.;
    }
    let mut mesh = Mesh::default();
    mesh.scenery_batch(0, &tile, 0x44, Vec3::ZERO, true);
    mesh.upload(gpu);
    let target = gpu.capture_target([128, 64]);
    for samples in [1, 4] {
        gpu.set_samples(samples);
        for mode in [WeatherMode::Rain, WeatherMode::Blizzard] {
            let settings = Weather {
                mode,
                amount: 100,
                wind: 0,
                quality: 2,
                haze: 100,
                ..Default::default()
            };
            surface.prepare(
                gpu,
                Mat4::from_scale(Vec3::splat(0.1)),
                None,
                Default::default(),
                &settings,
                None,
            );
            gpu.layers(
                gpu::Frame {
                    lists: Some(gpu::DrawLists {
                        mist: Some(&surface),
                        blades: None,
                        mesh: &mesh,
                        actors: 0..0,
                        camouflage: &[],
                        sprites: 0..0,
                        captures: &[],
                    }),
                    water: None,
                    materials: None,
                    effect: Default::default(),
                    view: &view,
                    target: &target,
                    rect: [0., 0., 128., 64.],
                    clear: true,
                },
                None,
                |gpu, pass| {
                    mesh.bind(pass);
                    gpu.batch(pass, &mesh, 0..1);
                },
                |_, _, _, _| {},
                |_, _| {},
            );
            let pixels = capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
            let red = [16, 68, 118].map(|x| pixels[(32 * 128 + x) * 4]);
            assert!(
                red[0] > 175 && red[1] > red[2].saturating_add(30),
                "{mode:?} {samples}x {red:?}"
            );
            let range = if mode == WeatherMode::Rain {
                103..127
            } else {
                70..92
            };
            assert!(range.contains(&red[2]), "{mode:?} {samples}x {red:?}");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_roof_runoff() -> Result<()> {
    use crate::settings::{Weather, WeatherMode};
    use tenchu_kurenai::player::View;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut world = save.loadout(Hero::for_episode(3).unwrap()).load_world(
        &assets,
        0,
        Mission::new(3, 1),
        &save,
    )?;
    world.enable_coop(&assets, 0)?;
    world.story = None;
    world.mission.game.cutscene_status = 0;
    world.mission.game.cutscene_mode = 0;
    world.mission.game.hidden = false;
    for _ in 0..140 {
        step(&mut world)?;
    }
    world.mission.game.fade.alpha = 0.;
    let mut g = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    g.options.hud = false;
    g.options.widescreen = true;
    let mut settings = Weather {
        mode: WeatherMode::Rain,
        amount: 100,
        runoff_amount: 100,
        pooling: 1000,
        quality: 2,
        wetness: 0,
        puddles: 0,
        haze: 0,
        streaks: 0,
        ..Default::default()
    };
    // Two distant roofs, with both player views in the same output.
    for (i, (file, point, offset)) in [
        (0, [15201., -1592., -8489.], [100., -230., 410.]),
        (5, [6456., -1602., -8370.], [400., -280., 50.]),
    ]
    .into_iter()
    .enumerate()
    {
        let actor = if i == 0 {
            &mut world.player.actor
        } else {
            &mut world.partner.as_mut().unwrap().player.actor
        };
        actor.position = Vec3::from(point);
        let stream = &mut world.streaming;
        for entry in stream.layout.entries(file) {
            stream.resident.install(entry);
            stream.animations.install(entry);
        }
        g.options.cinematic[i] = Some((
            View {
                eye: Vec3::from(point) + Vec3::from(offset),
                target: Vec3::from(point),
                ..Default::default()
            },
            360.,
        ));
    }
    let state = checkpoint(&world)?;
    let mut draw =
        |world: &World, weather: &Weather, index: Option<usize>, tag: &str| -> Result<Vec<u8>> {
            g.options.weather = weather.clone();
            g.options.network_view = index;
            let target = g
                .gpu
                .capture_target([if index.is_some() { 640 } else { 1280 }, 360]);
            g.draw(&assets, world, &target)?;
            if !tag.is_empty()
                && let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW")
            {
                capture::read_image(
                    &g.gpu.device,
                    &g.gpu.queue,
                    &target,
                    &std::path::Path::new(&dir).join(format!("kurenai-roof-{tag}.png")),
                )?;
            }
            capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
        };
    let rain = draw(&world, &settings, None, "drips")?;
    settings.runoff = false;
    let hidden = draw(&world, &settings, None, "dry")?;
    settings.runoff = true;
    settings.runoff_amount = 0;
    assert!(hidden == draw(&world, &settings, None, "")?);
    settings.runoff_amount = 100;
    let mut changes = [0usize; 2];
    for (a, b) in rain
        .chunks_exact(1280 * 4)
        .zip(hidden.chunks_exact(1280 * 4))
    {
        for (x, (p, q)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
            changes[x / 640] += usize::from(p[..3] != q[..3]);
        }
    }
    assert!(changes.iter().all(|&count| count > 100), "{changes:?}");
    for index in 0..2 {
        let peer = draw(&world, &settings, Some(index), "")?;
        let offset = index * 640 * 4;
        let error: usize = rain
            .chunks_exact(1280 * 4)
            .zip(peer.chunks_exact(640 * 4))
            .map(|(pair, local)| {
                pair[offset..offset + local.len()]
                    .iter()
                    .zip(local)
                    .map(|(&a, &b)| usize::from(a.abs_diff(b)))
                    .sum::<usize>()
            })
            .sum();
        assert!(error < 640 * 360 * 3, "camera {index} RGB error {error}");
    }
    assert!(rain == draw(&world, &settings, None, "")?);
    assert!(state.bytes()? == checkpoint(&world)?.bytes()?);
    for _ in 0..8 {
        step(&mut world)?;
    }
    assert!(rain != draw(&world, &settings, None, "")?);
    world.restore(state.decode::<WorldSnapshot>()?)?;
    assert!(rain == draw(&world, &settings, None, "")?);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_snow_footprints() -> Result<()> {
    use super::Interface;
    use crate::{
        settings::{Weather, WeatherMode},
        window::kurenai::tracks::Tracks,
    };
    use tenchu_kurenai::input::{Pad, Port};

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = load(&assets, 0, Vec3::new(2410., -5000., -8100.))?;
    w.mission.practice.stealth = true;
    let settings = Weather {
        mode: WeatherMode::Snow,
        amount: 200,
        wind: 0,
        snow: 100,
        ..Default::default()
    };
    let mut tracks = Tracks::default();
    let mut pads = [Port::default(), Port::default()];
    for field in 0..600 {
        for (i, port) in pads.iter_mut().enumerate() {
            port.update(Pad {
                left: if (468..570).contains(&field) {
                    [127, if i == 0 { 0 } else { 254 }]
                } else {
                    [127; 2]
                },
                ..Default::default()
            });
        }
        w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 4)?;
        tracks.advance(&w, &settings, false);
    }
    let saved = checkpoint(&w)?.bytes()?;
    assert!(!tracks.empty());
    let mut g = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let mut actors = std::collections::BTreeSet::new();
    for (mark, _) in tracks.marks(&settings) {
        actors.insert(mark.owner);
    }
    assert!(
        actors.contains(&0) && actors.contains(&1) && actors.len() > 2,
        "{actors:?}"
    );
    let (anchor, _) = tracks
        .marks(&settings)
        .filter(|(mark, _)| mark.owner == 1)
        .nth(2)
        .unwrap();
    let courtyard = tenchu_kurenai::player::View {
        eye: anchor.position + Vec3::new(-45., -165., -110.),
        target: anchor.position,
        ..Default::default()
    };
    g.options.focal = 340.;
    let mut draw = |tracks: &Tracks, enabled, camera, review: &str| -> Result<_> {
        g.options.camera = camera;
        g.options.weather = settings.clone();
        g.options.weather.footprints = enabled;
        let target = g.gpu.capture_target([1536, 576]);
        g.play(
            &assets,
            &w,
            Interface {
                pause: &Default::default(),
                tracks: Some(tracks),
                subtitles: false,
                result: None,
            },
            &target,
        )?;
        if !review.is_empty()
            && let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW")
        {
            capture::read_image(
                &g.gpu.device,
                &g.gpu.queue,
                &target,
                &std::path::Path::new(&dir).join(format!("kurenai-snow-{review}.png")),
            )?;
        }
        capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
    };
    let compare = |with: &[u8], blank: &[u8]| {
        let mut changed = [0; 2];
        for (i, (a, b)) in with.chunks_exact(4).zip(blank.chunks_exact(4)).enumerate() {
            changed[(i / 768) % 2] += usize::from(a != b);
        }
        changed
    };
    // P1 faces an interior wall, with a sliver of the courtyard on the left.
    let inside = compare(
        &draw(&tracks, true, None, "inside")?,
        &draw(&tracks, false, None, "")?,
    );
    assert!(inside[0] < 30 && inside[1] > 30, "{inside:?}");
    let blank = draw(&tracks, false, Some(courtyard), "blank")?;
    let with = draw(&tracks, true, Some(courtyard), "footprints")?;
    let changed = compare(&with, &blank);
    assert!(
        changed[0] > 30 && changed[1] == inside[1],
        "{changed:?} {inside:?}"
    );
    assert!(draw(&tracks, true, Some(courtyard), "")? == with);
    let mut burial: Tracks =
        postcard::from_bytes(&postcard::to_allocvec(&tracks).unwrap()).unwrap();
    tracks.clear();
    assert!(draw(&tracks, true, Some(courtyard), "")? == blank);
    assert!(checkpoint(&w)?.bytes()? == saved);
    let mut snowfall = settings;
    snowfall.footprint_seconds = 10;
    // At double snowfall a fresh step disappears within five seconds.
    for _ in 0..300 {
        step(&mut w)?;
        burial.advance(&w, &snowfall, false);
    }
    assert!(burial.marks(&snowfall).all(|(mark, _)| mark.owner > 1));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_weather_preview() -> Result<()> {
    use super::screen_tests::{changed, coop, draw, draw_tracks};
    use crate::{settings::WeatherMode, window::kurenai::tracks::Tracks};
    let (mut g, assets, w) = coop()?;
    let target = g.gpu.capture_target([1280, 480]);
    let before = checkpoint(&w)?.bytes()?;
    let original = draw(&mut g, &assets, &w, &target, "")?;
    let mut tracks = Tracks::default();
    g.options.weather.mode = WeatherMode::Snow;
    g.options.weather.amount = 200;
    g.options.weather.snow = 100;
    let mut preview = |seconds, tag| -> Result<_> {
        tracks.preview(&w, seconds);
        draw_tracks(&mut g, &assets, &w, &target, tag, Some(&tracks))
    };
    let dry = preview(0, "weather-dry")?;
    let snow = preview(300, "weather-built-up")?;
    let pixels = changed(&dry, &snow);
    assert!(pixels.into_iter().all(|n| n > 5000), "{pixels:?}");
    assert!(dry == preview(0, "")?);
    assert!(snow == preview(300, "")?);
    g.options.weather.mode = WeatherMode::Original;
    assert!(original == draw_tracks(&mut g, &assets, &w, &target, "", Some(&tracks))?);
    assert!(before == checkpoint(&w)?.bytes()?);
    Ok(())
}
