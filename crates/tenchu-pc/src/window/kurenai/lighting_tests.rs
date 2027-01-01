use super::{
    weather_tests::{checkpoint, load, step},
    *,
};
use crate::{capture, settings::Lighting};
use glam::Vec3;
use tenchu_kurenai::player::View;

#[test]
fn kurenai_stage_lighting_presets() {
    use crate::settings::{
        Settings,
        menu::{Item, Page, rows_for},
        presets::{MODERN_HIGH, MODERN_ULTRA},
        runtime::Runtime,
    };
    let runtime = Runtime::Kurenai;
    let mut settings = Settings::default();
    let rows = rows_for(
        runtime,
        Page::Lighting,
        &settings,
        &Default::default(),
        false,
    );
    for item in [
        Item::Lighting,
        Item::LampLights,
        Item::FireLights,
        Item::LightCount,
        Item::LightRadius,
        Item::LightIntensity,
        Item::LightAmbient,
        Item::FlameMotion,
        Item::HeatShimmer,
        Item::LightResolution,
        Item::ShadowCount,
        Item::ShadowPreview,
        Item::ShadowSoftness,
        Item::LightSourceSize,
    ] {
        assert!(rows.iter().any(|r| r.item == item));
        assert_ne!(runtime.help(item, "fallback"), "fallback");
    }
    for preset in [MODERN_HIGH, MODERN_ULTRA] {
        settings.graphics.set_preset(preset);
        let g = &settings.rendering().graphics;
        assert!(g.shading && g.lighting.enabled && g.lighting.fires && g.lighting.lamps);
        assert!(g.lighting.count > 0 && g.lighting.flame_motion > 0);
        assert!(g.kurenai_compact_flames);
        assert!(g.lighting.shadow_count > 0);
        assert!(g.post.enabled && g.lighting.heat_shimmer > 0);
        assert_eq!(g.lighting.kurenai_shadow_resolution(false), 1024);
        assert_eq!(g.lighting.kurenai_shadow_resolution(true), 512);
        settings.retro = true;
        assert!(!settings.rendering().graphics.lighting.enabled);
        assert!(!settings.rendering().graphics.kurenai_compact_flames);
        settings.retro = false;
    }
    settings.graphics.set_preset(0);
    assert!(!settings.rendering().graphics.lighting.enabled);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_lighting_catalog() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut counts = [0; 5];
    // One capped model search per stage with all area bits set.
    for episode in (0..=17).chain(19..=39) {
        let env = assets.environment(&assets.stage(episode)?)?;
        let lights = env.lights([0.; 3], u32::MAX);
        assert!(lights.len() * 2 + 18 < crate::lighting::MAX_SCENE_LIGHTS);
        for l in lights {
            if !l.is_point() || l.radius <= 0. {
                continue;
            }
            let i = match l.flags {
                0 => 0,
                0x100 => 1,
                0x200 => 2,
                0x4000 => 3,
                0x8000 => 4,
                _ => panic!("unknown {episode} flags {:04x}", l.flags),
            };
            counts[i] += 1;
        }
    }
    assert_eq!(counts, [1329, 48, 694, 711, 420]);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_lighting_rooms() -> Result<()> {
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
    // Keep the first player's game camera. Frame a distant torch from
    // the dock in the partner-only room.
    g.options.cinematic[1] = Some((
        View {
            eye: Vec3::new(12501., -1980., -2620.),
            target: Vec3::new(12801., -1680., -3018.),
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
                &Path::new(&dir).join(format!("kurenai-light-{name}.png")),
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
    g.options.lighting = Lighting {
        enabled: true,
        count: 8,
        shadow_count: 0,
        ..Default::default()
    };
    let points = g.options.stage_lights(&world);
    assert_eq!((world.display.lights.len(), points.len()), (28, 35));
    let lit = draw(&mut g, &world, "lit")?;
    g.options.lighting.fires = false;
    let lamps = draw(&mut g, &world, "lamps")?;
    g.options.lighting.lamps = false;
    let ambient = draw(&mut g, &world, "ambient")?;
    g.options.lighting.fires = true;
    let fire = draw(&mut g, &world, "fire")?;
    assert!(difference(&original, &lit).iter().all(|&n| n > 1000));
    // The lead view has ordinary lamps. The partner sees an additional
    // torch. Neither group's switch should change the other view.
    let [left, right] = difference(&ambient, &fire);
    assert!(left == 0 && right > 1000, "{left} {right}");
    let [left, right] = difference(&ambient, &lamps);
    assert!(left > 1000 && right == 0, "{left} {right}");
    if g.gpu.post_backend.is_some() {
        // Only the second room has a lit torch when the lantern bank is off.
        g.options.post.enabled = true;
        for samples in [1, 4] {
            g.options.samples = samples;
            g.options.lighting.heat_shimmer = 0;
            let still = draw(&mut g, &world, "still")?;
            g.options.lighting.heat_shimmer = 100;
            let heat = draw(&mut g, &world, "heat")?;
            let [left, right] = difference(&still, &heat);
            assert!(left == 0 && right > 10, "{samples}x heat {left} {right}");
            assert!(heat == draw(&mut g, &world, "")?);
            g.options.lighting.fires = false;
            let cold = draw(&mut g, &world, "")?;
            g.options.lighting.heat_shimmer = 0;
            assert!(cold == draw(&mut g, &world, "")?);
            g.options.lighting.fires = true;
        }
        g.options.samples = 1;
        g.options.post.enabled = false;
    }
    g.options.lighting.lamps = true;
    assert!(draw(&mut g, &world, "")? == lit);
    g.options.lighting.shadow_count = 2;
    let shadow = draw(&mut g, &world, "shadows")?;
    let updates = |g: &Graphics| match &g.scene {
        Scene::Stage(stage) => stage.casters.as_ref().map_or(0, |c| c.updates),
        _ => unreachable!(),
    };
    let first = updates(&g);
    assert!(difference(&lit, &shadow).iter().all(|&n| n > 1000));
    assert!(first > 0 && first <= 12);
    assert!(shadow == draw(&mut g, &world, "")?);
    g.options.lighting.flame_motion = 50;
    assert!(shadow != draw(&mut g, &world, "")?);
    g.options.lighting.flame_motion = 0;
    assert_eq!(updates(&g), first);
    for index in 0..2 {
        g.options.network_view = Some(index);
        let peer = draw(&mut g, &world, "")?;
        let error = peer
            .chunks_exact(2048)
            .zip(shadow.chunks_exact(4096))
            .flat_map(|(a, b)| a.iter().zip(&b[index * 2048..][..2048]))
            .map(|(x, y)| usize::from(x.abs_diff(*y)))
            .sum::<usize>();
        assert!(error < peer.len(), "camera {index} error {error}");
    }
    g.options.network_view = None;
    assert_eq!(updates(&g), first);
    g.options.lighting.softness = 4;
    g.options.lighting.source_size = 0;
    let sharp = draw(&mut g, &world, "sharp")?;
    assert!(difference(&shadow, &sharp).iter().all(|&n| n > 100));
    assert_eq!(updates(&g), first);
    g.options.lighting.resolution = 256;
    let low = draw(&mut g, &world, "")?;
    assert!(updates(&g) > first);
    assert!(difference(&sharp, &low).iter().all(|&n| n > 100));
    g.options.lighting.shadow_count = 0;
    assert!(lit == draw(&mut g, &world, "")?);
    // A movable light in the lead room can use the first slot
    // independently of both the stage and transient banks.
    g.options.lighting.lamps = false;
    g.options.lighting.fires = false;
    g.options.debug_light = Some(Light {
        position: [2850., -1640., -7650.],
        color: [1., 0.88, 0.7],
        radius: 1200.,
        flags: 0,
        ..Light::FALLBACK
    });
    let free = draw(&mut g, &world, "movable")?;
    g.options.lighting.shadow_count = 1;
    let blocked = draw(&mut g, &world, "blocked")?;
    let [left, right] = difference(&free, &blocked);
    assert!(left > 1000 && right == 0, "{left} {right}");
    g.options.debug_light = None;
    g.options.lighting.fires = true;
    g.options.lighting.lamps = true;
    g.options.lighting.shadow_count = 0;
    g.options.lighting.count = 0;
    assert!(ambient == draw(&mut g, &world, "")?);
    g.options.lighting.ambient = 100;
    assert!(
        difference(&ambient, &draw(&mut g, &world, "")?)
            .iter()
            .all(|&n| n > 1000)
    );
    g.options.lighting.ambient = 60;
    g.options.lighting.count = 8;
    g.options.lighting.intensity = 0;
    assert!(ambient == draw(&mut g, &world, "")?);
    g.options.lighting.intensity = 150;
    g.options.lighting.radius = 18;
    let larger = draw(&mut g, &world, "larger")?;
    g.options.lighting.radius = 12;
    g.options.lighting.flame_motion = 100;
    let flicker = draw(&mut g, &world, "flicker")?;
    let [left, right] = difference(&lit, &larger);
    assert!(left > 1000 && right == 0, "{left} {right}");
    assert!(difference(&lit, &flicker).iter().all(|&n| n > 100));
    g.options.lighting.enabled = false;
    assert!(original == draw(&mut g, &world, "")?);
    assert!(before.bytes()? == checkpoint(&world)?.bytes()?);
    g.options.lighting.enabled = true;
    g.options.lighting.shadow_count = 2;
    let flicker = draw(&mut g, &world, "")?;
    for _ in 0..6 {
        step(&mut world)?;
    }
    assert!(flicker != draw(&mut g, &world, "")?);
    world.restore(before.decode::<tenchu_kurenai::checkpoint::WorldSnapshot>()?)?;
    assert!(flicker == draw(&mut g, &world, "")?);
    g.options.samples = 4;
    g.options.weather.mode = crate::settings::WeatherMode::Rain;
    g.options.weather.amount = 100;
    g.options.weather.wetness = 100;
    g.options.weather.pooling = 1000;
    let rain = draw(&mut g, &world, "rain")?;
    g.options.lighting.count = 0;
    let wet = draw(&mut g, &world, "")?;
    assert!(difference(&rain, &wet).iter().all(|&n| n > 1000));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_lighting_effects_and_lanterns() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut world = load(&assets, 3, Vec3::new(16987., -1150., -8291.))?;
    let mut options = Options {
        lighting: Lighting {
            enabled: true,
            fires: false,
            ..Default::default()
        },
        ..Default::default()
    };
    let lantern = world
        .display
        .lights
        .iter()
        .find(|l| l.flags == 0x200)
        .unwrap();
    let lamps = options.stage_lights(&world);
    assert_eq!(lamps.len(), world.display.lights.len());
    assert!(lamps.iter().any(|l| l.flame
        && l.color == lantern.color
        && l.position == Vec3::from(lantern.position) * 10.
        && l.radius == 25. * lantern.radius));
    options.lighting.lamps = false;
    options.lighting.fires = true;
    assert!(options.stage_lights(&world).is_empty());
    // The last effect slot must survive the regional selection input.
    for i in 0..18 {
        world.mission.particles.lights.push(Light {
            position: [16987., -1150., -8291. + i as f32],
            color: [4., 2.4, 1.5],
            radius: 100.,
            flags: 0,
            mode: 0,
            enabled: true,
        });
    }
    options.lighting.radius = 18;
    let effects = options.stage_lights(&world);
    assert_eq!(effects.len(), 18);
    assert!(effects.iter().all(|l| l.radius == 2500.));
    world.mission.game.paused = true;
    assert!(options.stage_lights(&world).is_empty());
    options.debug_light = Some(Light {
        position: [200., -100., 50.],
        flags: 0,
        ..Light::FALLBACK
    });
    let movable = options.stage_lights(&world);
    assert_eq!(movable.len(), 1);
    assert_eq!(movable[0].position, Vec3::new(2000., -1000., 500.));
    assert_eq!(movable[0].radius, 18000.);
    options.shading = false;
    assert!(options.stage_lights(&world).is_empty());
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_stage_lighting_shadow_cutout() -> Result<()> {
    use crate::renderer::shelter::Points;
    use glam::{Mat4, Vec4};
    use tenchu_assets::{kurenai::scenery::AlphaTest, pixels::Image};
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    // A cutout halfway between the source and a floor. Only the
    // left half of the cutout passes GREATER(63).
    let texture = gpu.upload(&[Image {
        size: [2, 1],
        rgba: vec![255, 255, 255, 255, 255, 255, 255, 0],
    }]);
    let mut mesh = Mesh::default();
    for (i, y) in [100., 50.].into_iter().enumerate() {
        let mut tile = material_tests::quad(1., 1., [110; 3]);
        for vertex in &mut tile.vertices {
            let [x, z, _] = vertex.position;
            vertex.position = [x * y * 2., y, z * y];
        }
        if i == 1 {
            tile.texture = Some(0);
            tile.test = AlphaTest::Greater(63);
        }
        mesh.scenery_batch(texture, &tile, 0x44, Vec3::ZERO, true);
    }
    mesh.upload(&gpu);
    let mut casters = gpu::Casters::new(&gpu, &mesh, &[0..1, 1..2], |_| false);
    let mut surface = gpu::WeatherSurface::new(&gpu, &[]);
    let target = gpu.capture_target([128, 64]);
    let mut view = gpu::SCREEN;
    let clip = Mat4::from_cols(Vec4::X / 200., Vec4::Z / 200., Vec4::Y / 100., Vec4::W);
    view[..4].copy_from_slice(&clip.to_cols_array_2d());
    view[5][1] = 1.;
    let mut draw = |rooms: Vec<usize>, count, elevation| -> Result<([u8; 4], usize)> {
        let lights = [crate::lighting::Light {
            flame: false,
            emission_radius: 0.,
            position: Vec3::Y * elevation,
            color: [1.; 3],
            radius: 6000.,
        }];
        let settings = Lighting {
            enabled: true,
            shadows: false,
            count: 1,
            shadow_count: count,
            ambient: 0,
            resolution: 256,
            ..Default::default()
        };
        let faces = surface.prepare(
            &gpu,
            Mat4::IDENTITY,
            None,
            Default::default(),
            &Default::default(),
            Some(Points {
                settings: &settings,
                lights: &lights,
                daylight: None,
                shelter: false,
                time: 0.,
                clip: (clip * Mat4::from_scale(Vec3::splat(0.1)), None),
            }),
        );
        casters.draw(&gpu, &mesh, rooms, &faces);
        gpu.draw(&target, &view, [0., 0., 128., 64.], true, |gpu, pass| {
            mesh.bind(pass);
            gpu.stage_batch(pass, &mesh, 0..1, Some(&surface));
        });
        let image = capture::read_pixels(&gpu.device, &gpu.queue, &target)?;

        // The outer samples are on the X faces. Both triangles cross
        // the point-light eye there, unlike the two inner samples.
        Ok((
            [20, 48, 80, 108].map(|x| image[(32 * 128 + x) * 4]),
            casters.updates,
        ))
    };
    let (lit, _) = draw(vec![0, 1], 0, 0.)?;
    let (shadow, count) = draw(vec![0, 1], 1, 0.)?;
    let same = draw(vec![0, 1], 1, 0.)?;
    let (unloaded, second) = draw(vec![0], 1, 0.)?;
    let (moved, third) = draw(vec![0, 1], 1, 750.)?;
    assert!(lit.iter().all(|&v| v > 60), "{lit:?}");
    assert!(
        shadow[..2].iter().all(|&v| v < 10) && shadow[2..].iter().all(|&v| v > 60),
        "{shadow:?}"
    );
    assert_eq!((shadow, count), same);
    assert!(unloaded.iter().all(|&v| v > 60), "{unloaded:?}");
    assert!(moved.iter().all(|&v| v > 30), "{moved:?}");
    assert!(third > second && second > count);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_shadow_preview() -> Result<()> {
    let (mut g, assets, mut w) = super::screen_tests::coop()?;
    let rin = &mut w.partner.as_mut().unwrap().player;
    rin.weapons.event(
        tenchu_assets::kurenai::sequence::Event::Weapon(true),
        &rin.actor,
        &mut rin.model,
    );
    rin.weapons
        .update(&rin.model, &w.data.weapons, w.mission.total_count);
    let target = g.gpu.capture_target([1280, 480]);
    let draw =
        |g: &mut Graphics, w: &World, name| super::screen_tests::draw(g, &assets, w, &target, name);
    g.options.hud = false;
    let before = checkpoint(&w)?;
    let original = draw(&mut g, &w, "")?;
    let saved = g.options.clone();
    g.options.preview_shadows();
    let pos = w.player.actor.position;
    g.options.debug_light = Some(Light {
        position: (pos + Vec3::new(200., -400., 200.)).to_array(),
        color: [2.5, 2.2, 1.75],
        radius: 1200.,
        flags: 0,
        mode: 0,
        enabled: true,
    });
    g.options.lighting.shadow_count = 0;
    let unblocked = draw(&mut g, &w, "preview-clear")?;
    g.options.lighting.shadow_count = 1;
    let both = draw(&mut g, &w, "preview-cast")?;
    assert!(w.partner.as_ref().unwrap().player.weapons.primary.visible);
    for (caster, name) in ["preview-rin", "preview-ayame", "preview-no-sword"]
        .into_iter()
        .enumerate()
    {
        let show = |w: &mut World, visible: bool| {
            let rin = &mut w.partner.as_mut().unwrap().player;
            match caster {
                0 => w.player.model.skipped_request = !visible,
                1 => rin.model.skipped_request = !visible,
                _ => rin.weapons.primary.visible = visible,
            }
        };
        // Keep the camera, lamp, room masks and simulation fixed. A
        // disappearing caster must clear its depth on this same frame.
        show(&mut w, false);
        let single = draw(&mut g, &w, name)?;
        assert!(single == draw(&mut g, &w, "")?);
        g.options.lighting.shadow_count = 0;
        let clear = draw(&mut g, &w, "")?;
        let mut darker = [0; 2];
        for (i, ((a, b), (c, d))) in unblocked
            .chunks_exact(4)
            .zip(clear.chunks_exact(4))
            .zip(both.chunks_exact(4).zip(single.chunks_exact(4)))
            .enumerate()
        {
            // Exclude the model itself, even where it obscures the floor.
            if a == b && c[0].saturating_add(4) < d[0] {
                darker[(i % 1280) / 640] += 1;
            }
        }
        if caster < 2 {
            assert!(darker[caster] > 100, "{name} {darker:?}");
        } else {
            assert!(darker[0] + darker[1] > 5, "{name} {darker:?}");
        }
        show(&mut w, true);
        g.options.lighting.shadow_count = 1;
        assert!(both == draw(&mut g, &w, "")?);
    }
    g.options = saved;
    assert!(original == draw(&mut g, &w, "")?);
    assert!(before.bytes()? == checkpoint(&w)?.bytes()?);
    Ok(())
}
