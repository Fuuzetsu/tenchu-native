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

fn step(w: &mut World) -> Result<()> {
    w.tick_coop(
        [&Default::default(), &Default::default()],
        [Control::default(); 2],
        &mut || 4,
    )
}

fn load(assets: &Assets<impl ReadAt>, episode: u8, destination: Vec3) -> Result<World> {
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

fn checkpoint(w: &World) -> Result<Snapshot> {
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
        Item::RainStreaks,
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
    for item in [
        Item::Wetness,
        Item::PuddleCoverage,
        Item::RoofRunoff,
        Item::SnowCover,
    ] {
        assert!(rows.iter().all(|row| row.item != item));
    }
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
    let mut draw = |world: &World, weather: &Weather, tag: &str| -> Result<Vec<u8>> {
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
    assert!(dry == draw(&w, &settings, "")?);
    settings.streaks = 100;
    settings.heading = 90;
    let rain = draw(&w, &settings, "rain")?;
    assert!(dry != rain);
    settings.heading = 270;
    assert!(rain != draw(&w, &settings, "")?);
    settings.mode = WeatherMode::Snow;
    settings.wind = 0;
    let snow = draw(&w, &settings, "snow")?;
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
    w.restore(state.decode::<WorldSnapshot>()?)?;
    assert!(snow == draw(&w, &settings, "")?);
    Ok(())
}
