use super::{
    weather_tests::{checkpoint, load, step},
    *,
};
use crate::{
    capture,
    settings::{
        Settings,
        menu::{Item, Page as Menu, rows_for},
        presets::{MODERN_HIGH, MODERN_ULTRA},
        runtime::Runtime,
    },
};
use glam::Vec3;
use tenchu_kurenai::{checkpoint::WorldSnapshot, player::View};

#[test]
fn kurenai_sky_pages() {
    let mut settings = Settings::default();
    for page in [Menu::Time, Menu::Sky] {
        let runtime = Runtime::Kurenai;
        assert!(runtime.pages().contains(&page));
        let rows = rows_for(runtime, page, &settings, &Default::default(), false);
        assert!(rows.iter().any(|r| r.item == Item::DirectionalResolution));
        assert!(
            rows.iter()
                .any(|r| r.item == Item::DirectionalRadius && r.value.ends_with(" m"))
        );
        if page == Menu::Time {
            for item in [
                Item::TimeClock,
                Item::TimeOfDay,
                Item::TimeSpeed,
                Item::IndoorLighting,
                Item::SunPath,
                Item::DayRelighting,
                Item::Shadows,
            ] {
                assert!(rows.iter().any(|r| r.item == item));
            }
        }
    }
    for preset in [MODERN_HIGH, MODERN_ULTRA] {
        settings.graphics.set_preset(preset);
        let g = &settings.rendering().graphics;
        assert!(g.sky.enabled && g.shading && g.lighting.shadows);
        assert_eq!(g.sky.time, 22 * 60);
        settings.retro = true;
        let g = &settings.rendering().graphics;
        assert!(!g.sky.enabled && !g.sky.scenery());
        settings.retro = false;
    }
    settings.graphics.set_preset(0);
    assert!(!settings.graphics.sky.enabled && !settings.graphics.sky.scenery());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_sky_catalog() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut counts = [0; 4];
    for episode in (0..=17).chain(19..=39) {
        let env = assets.environment(&assets.stage(episode)?)?;
        assert_eq!(
            env.sky.is_none(),
            matches!(episode, 9 | 10 | 26 | 27 | 32 | 36)
        );
        if matches!(episode, 5 | 6) {
            let dome = env.sky.as_ref().unwrap();
            assert!(dome.visible([1350., 0., -5820.]));
            assert!(dome.visible([13610., 0., -1390.]));
            assert!(!dome.visible([7000., 0., -4000.]));
        }
        counts[0] += usize::from(env.sky.is_some());
        counts[1] += usize::from(env.landscape.is_some());
        counts[2] += env.moons.len();
        counts[3] += usize::from(env.material(false).light.enabled);
    }
    assert_eq!(counts, [33, 21, 30, 39]);
    // Episode 13's rain grid covers the eaves beside the courtyard.
    let w = load(&assets, 13, Vec3::new(5900., -8000., -7350.))?;
    let mut atmosphere = weather::Atmosphere::default();
    let mut options = Options::default();
    options.sky.enabled = true;
    let actor = atmosphere.actors(&w, &options).unwrap();
    let roof = [Vec3::new(800., -2300., -1800.); 2];
    let yard = [Vec3::new(502., -2300., -1954.); 2];
    assert!(actor.key(&w, roof, false).is_none());
    assert!(actor.key(&w, yard, true).is_none());
    let key = actor.key(&w, yard, false).unwrap();
    let mut light =
        w.display
            .environment
            .material(false)
            .model_lighting(yard[0].into(), yard[0].into(), &[]);
    let before = light;
    key.apply(&mut light);
    assert_eq!(light.directions[2], actor.daylight.direction.to_array());
    assert_eq!(before.colors[..2], light.colors[..2]);
    assert_eq!(before.directions[..2], light.directions[..2]);
    assert_ne!(before.ambient, light.ambient);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_sky_cameras() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut world = load(&assets, 0, Vec3::new(12970., -2200., -2890.))?;
    for _ in 0..9 {
        step(&mut world)?;
    }
    world.mission.game.fade.alpha = 0.;
    let before = checkpoint(&world)?;
    let mut g = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    g.options.widescreen = true;
    g.options.hud = false;
    g.options.cinematic[1] = Some((
        View {
            eye: Vec3::new(12501., -1980., -2620.),
            target: Vec3::new(12801., -2010., -3018.),
            ..Default::default()
        },
        360.,
    ));
    let draw = |g: &mut Graphics, world: &World, name: &str| -> Result<Vec<u8>> {
        let width = if g.options.network_view.is_some() {
            512
        } else {
            1024
        };
        let target = g.gpu.capture_target([width, 288]);
        g.draw(&assets, world, &target)?;
        if !name.is_empty()
            && let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW")
        {
            capture::read_image(
                &g.gpu.device,
                &g.gpu.queue,
                &target,
                &Path::new(&dir).join(format!("kurenai-sky-{name}.png")),
            )?;
        }
        capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
    };
    let difference = |a: &[u8], b: &[u8]| {
        let mut pixels = [0; 2];
        for (i, (p, q)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
            pixels[i % 1024 / 512] += usize::from(p[..3] != q[..3]);
        }
        pixels
    };
    let original = draw(&mut g, &world, "original")?;
    g.options.lighting.enabled = true;
    g.options.lighting.count = 0;
    g.options.lighting.directional.resolution = 512;
    let ambient = draw(&mut g, &world, "")?;
    g.options.lighting.directional.intensity = 130;
    let manual = draw(&mut g, &world, "manual")?;
    let changed = difference(&ambient, &manual);
    assert!(changed.iter().all(|&n| n > 500), "{changed:?}");
    g.options.lighting.shadows = false;
    let changed = difference(&manual, &draw(&mut g, &world, "open")?);
    assert!(changed[0] + changed[1] > 500, "{changed:?}");
    g.options.lighting.shadows = true;
    g.options.lighting.enabled = false;
    g.options.sky.enabled = true;
    let noon = draw(&mut g, &world, "noon")?;
    let updates = |g: &Graphics| match &g.scene {
        Scene::Stage(stage) => stage.casters.as_ref().map_or(0, |c| c.updates),
        _ => unreachable!(),
    };
    let submitted = updates(&g);
    assert!(submitted > 0);
    let changed = difference(&original, &noon);
    assert!(changed.iter().all(|&n| n > 10000), "{changed:?}");
    for index in 0..2 {
        g.options.network_view = Some(index);
        let half = draw(&mut g, &world, "")?;
        let error = half
            .chunks_exact(2048)
            .zip(noon.chunks_exact(4096))
            .flat_map(|(a, b)| a.iter().zip(&b[index * 2048..][..2048]))
            .map(|(x, y)| usize::from(x.abs_diff(*y)))
            .sum::<usize>();
        assert!(error < half.len(), "camera {index} error {error}");
    }
    g.options.network_view = None;
    assert_eq!(updates(&g), submitted);
    g.options.lighting.enabled = true;
    g.options.lighting.count = 8;
    g.options.lighting.shadow_count = 1;
    g.options.lighting.resolution = 256;
    g.options.surface_detail = 1;
    g.options.surface_strength = 50;
    let both = draw(&mut g, &world, "lamps")?;
    assert!(both != noon);
    assert!((2..=7).contains(&(updates(&g) - submitted)));
    g.options.surface_detail = 0;
    g.options.lighting.enabled = false;
    assert!(noon == draw(&mut g, &world, "")?);
    g.options.sky.heading = 180;
    let rotated = draw(&mut g, &world, "rotated")?;
    let changed = difference(&noon, &rotated);
    assert!(changed.iter().all(|&n| n > 500), "{changed:?}");
    g.options.sky.heading = 0;
    g.options.sky.rfd_shelter = false;
    let changed = difference(&noon, &draw(&mut g, &world, "exposed")?);
    assert!(changed[0] + changed[1] > 500, "{changed:?}");
    g.options.sky.rfd_shelter = true;
    g.options.sky.time = 1070;
    let evening = draw(&mut g, &world, "evening")?;
    g.options.sky.time = 0;
    g.options.sky.stars = 100;
    let night = draw(&mut g, &world, "midnight")?;
    assert!(difference(&evening, &night).iter().all(|&n| n > 10000));
    assert!(before.bytes()? == checkpoint(&world)?.bytes()?);
    g.options.sky.speed = 120;
    let frozen = g.options.daylight(&world).unwrap();
    world.mission.game.paused = true;
    for _ in 0..4 {
        step(&mut world)?;
    }
    assert!(g.options.daylight(&world) == Some(frozen));
    world.mission.game.paused = false;
    for _ in 0..16 {
        step(&mut world)?;
    }
    assert!(g.options.daylight(&world) != Some(frozen));
    world.restore(before.decode::<WorldSnapshot>()?)?;
    assert!(g.options.daylight(&world) == Some(frozen));
    g.options.sky.speed = 0;
    assert!(night == draw(&mut g, &world, "")?);
    world.mission.game.cutscene_status = 1;
    let story = draw(&mut g, &world, "")?;
    g.options.sky = Default::default();
    assert!(story == draw(&mut g, &world, "")?);
    world.mission.game.cutscene_status = 0;
    assert!(original == draw(&mut g, &world, "")?);

    // Look along the sun ray using a different lens from player two.
    g.options.samples = 4;
    g.options.sky.enabled = true;
    let eye = Vec3::new(0., -5000., 0.);
    g.options.camera = Some(View {
        eye,
        target: eye + g.options.daylight(&world).unwrap().direction * 900.,
        ..Default::default()
    });
    g.options.focal = 450.;
    let centered = draw(&mut g, &world, "solar")?;
    let at = (144 * 1024 + 256) * 4;
    assert!(
        centered[at..at + 3].iter().all(|&c| c > 225),
        "{:?}",
        &centered[at..at + 3]
    );
    g.options.sky.heading = 180;
    let rotated = draw(&mut g, &world, "")?;
    assert!(rotated[at] < centered[at] - 40);
    // A standalone backdrop can replace a dome without changing lights.
    g.options.sky.enabled = false;
    g.options.camera = None;
    g.options.sky.backdrop = 2;
    let forest = draw(&mut g, &world, "forest")?;
    g.options.sky.backdrop = 0;
    let disc = draw(&mut g, &world, "")?;
    let changed = difference(&forest, &disc);
    assert!(changed[1] > 1000, "{changed:?}");
    Ok(())
}
