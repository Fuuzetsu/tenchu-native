use super::*;

#[test]
fn kurenai_water_settings_preserve_original_and_retro() {
    use crate::settings::{
        Settings,
        menu::{Item, Page, rows_for},
        presets::{MODERN_HIGH, MODERN_ULTRA},
        runtime::Runtime,
    };
    let runtime = Runtime::Kurenai;
    assert!(runtime.pages().contains(&Page::Water));
    let mut settings = Settings::default();
    let rows = rows_for(runtime, Page::Water, &settings, &Default::default(), false);
    for item in [
        Item::Water,
        Item::WaterRipples,
        Item::WaterReflective,
        Item::WaterReflections,
        Item::WaterFlow,
        Item::WaterFoam,
        Item::WaterSpray,
        Item::WaterDetail,
    ] {
        assert!(rows.iter().any(|r| r.item == item));
        assert_ne!(runtime.help(item, "fallback"), "fallback");
    }
    for preset in [MODERN_HIGH, MODERN_ULTRA] {
        settings.graphics.set_preset(preset);
        assert!(settings.rendering().graphics.water.enabled);
        assert!(!settings.rendering().graphics.water.reflective);
        settings.retro = true;
        assert!(!settings.rendering().graphics.water.enabled);
        settings.retro = false;
    }
    settings.graphics.set_preset(0);
    assert!(!settings.rendering().graphics.water.enabled);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_water_material_catalog() -> Result<()> {
    use crate::visuals::water::Kind;
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut counts = [0; 40];
    let mut frame = 0;
    let mut scrolling = 0;
    let mut falls = Vec::new();
    for episode in (0..=17).chain(19..=39) {
        let count = &mut counts[usize::from(episode)];
        let stage = assets.stage(episode)?;
        let mut steep = 0;
        let scene = assets.scenery(&stage)?;
        for chunk in &scene.chunks {
            for batch in &chunk.batches {
                let name = batch.texture.map_or("", |i| &scene.texture_names[i]);
                let kind = gpu::water_material(chunk, batch, name);
                if kind == Kind::Off {
                    assert_eq!(chunk.flags & 0xc000_0000, 0);
                    continue;
                }
                for tri in batch.indices.chunks_exact(3) {
                    let [a, b, c] =
                        [0, 1, 2].map(|i| Vec3::from(batch.vertices[tri[i] as usize].position));
                    let normal = (b - a).cross(c - a);
                    if normal.y.abs() < 0.5 * normal.length() {
                        if kind == Kind::Waterfall {
                            steep += 1;
                        } else {
                            assert_eq!(name, "zzwater");
                        }
                    }
                }
                *count += 1;
                frame += usize::from(chunk.flags & 0x8000_0000 != 0);
                scrolling += usize::from(chunk.flags & 0x4000_0000 != 0);
                assert!(!batch.indices.is_empty());
                assert!(batch.translucent);
                assert!(matches!(chunk.alpha, 0x44 | 0x48));
            }
        }
        if steep > 0 {
            falls.push((episode, steep));
        }
    }
    assert_eq!(
        falls,
        [
            (5, 14),
            (6, 14),
            (13, 10),
            (14, 10),
            (21, 6),
            (23, 6),
            (24, 6),
            (28, 6),
            (35, 6),
            (37, 6)
        ]
    );
    assert_eq!((frame, scrolling), (15, 9));
    assert_eq!(
        counts,
        [
            4, 4, 4, 4, 4, 4, 4, 3, 3, 2, 2, 0, 0, 6, 6, 3, 3, 3, 0, 0, 0, 2, 1, 2, 2, 0, 0, 0, 1,
            0, 1, 1, 1, 1, 1, 2, 0, 1, 0, 1
        ]
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_water_split_cameras() -> Result<()> {
    use crate::{capture, rewind::Recorder};
    use glam::Vec3;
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
    for _ in 0..120 {
        world.tick_coop(
            [&Default::default(), &Default::default()],
            [Control::default(); 2],
            &mut || 7,
        )?;
    }
    world.mission.game.fade.alpha = 0.;
    let state = || {
        let mut r = Recorder::default();
        world.capture(&mut r)?;
        r.finish()?.bytes()
    };
    let before = state()?;
    let mut graphics = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    graphics.options.widescreen = true;
    graphics.options.cinematic = [
        ([17200., -1208., -8385.], [16600., -940., -8920.]),
        ([17120., -1170., -8100.], [16540., -940., -7400.]),
    ]
    .map(|(eye, target)| {
        Some((
            View {
                eye: Vec3::from(eye),
                target: Vec3::from(target),
                ..Default::default()
            },
            360.,
        ))
    });
    graphics.options.samples = 4;
    let draw = |graphics: &mut Graphics, tag: &str| -> Result<Vec<u8>> {
        let width = if graphics.options.network_view.is_some() {
            512
        } else {
            1024
        };
        let target = graphics.gpu.capture_target([width, 288]);
        graphics.draw(&assets, &world, &target)?;
        if !tag.is_empty()
            && let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW")
        {
            capture::read_image(
                &graphics.gpu.device,
                &graphics.gpu.queue,
                &target,
                &Path::new(&dir).join(format!("kurenai-water-split-{tag}.png")),
            )?;
        }
        capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target)
    };
    let changed = |a: &[u8], b: &[u8]| {
        a.chunks_exact(4)
            .zip(b.chunks_exact(4))
            .filter(|(p, q)| p[..3] != q[..3])
            .count()
    };
    let original = draw(&mut graphics, "original")?;
    graphics.options.water.enabled = true;
    graphics.options.water.reflections = 100;
    let waves = draw(&mut graphics, "waves")?;
    assert!(changed(&original, &waves) > 1000);
    graphics.options.water.flow = 0;
    assert!(changed(&waves, &draw(&mut graphics, "")?) > 1000);
    graphics.options.water.flow = 100;
    graphics.options.water.reflective = true;
    let reflective = draw(&mut graphics, "reflective")?;
    assert!(changed(&waves, &reflective) > 1000);
    graphics.options.debug_light = Some(Light {
        position: [16000., -1208., -9455.],
        color: [1., 0.7, 0.4],
        radius: 2400.,
        enabled: true,
        mode: 0,
        flags: 0,
    });
    let lit = draw(&mut graphics, "lamp")?;
    // Restrict the lamp comparison to the waterway. The debug light can
    // also affect the hero at the right side of this camera.
    let reflected = (133..156)
        .map(|row| {
            let start = 4 * (row * 1024 + 228);
            changed(&lit[start..start + 224], &reflective[start..start + 224])
        })
        .sum::<usize>();
    assert!(reflected > 100, "{reflected} lamp pixels");
    for i in 0..2 {
        graphics.options.network_view = Some(i);
        let local = draw(&mut graphics, "")?;
        let error = local
            .chunks_exact(2048)
            .zip(lit.chunks_exact(4096))
            .flat_map(|(a, b)| a.iter().zip(&b[i * 2048..][..2048]))
            .map(|(x, y)| usize::from(x.abs_diff(*y)))
            .sum::<usize>();
        assert!(error < local.len(), "camera {i} error {error}");
    }
    graphics.options.network_view = None;
    graphics.options.debug_light = None;
    graphics.options.sky.enabled = true;
    graphics.options.lighting.directional.resolution = 512;
    // Align the afternoon reflection with the first camera.
    graphics.options.sky.time = 995;
    graphics.options.sky.heading = 307;
    let afternoon = draw(&mut graphics, "afternoon")?;
    graphics.options.sky.custom_lights = true;
    graphics.options.sky.sun_rgb = [255, 0, 0];
    let red = draw(&mut graphics, "")?;
    graphics.options.water.enabled = false;
    let red_dry = draw(&mut graphics, "")?;
    graphics.options.sky.custom_lights = false;
    let dry = draw(&mut graphics, "")?;
    let glints = afternoon
        .chunks_exact(4)
        .zip(red.chunks_exact(4))
        .zip(dry.chunks_exact(4).zip(red_dry.chunks_exact(4)))
        .filter(|((a, b), (c, d))| c == d && a != b && *a != *c)
        .count();
    assert!(glints > 10, "changed water highlights {glints}");
    graphics.options.sky.enabled = false;
    assert!(original == draw(&mut graphics, "")?);
    assert!(before == state()?);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_waterfalls() -> Result<()> {
    use crate::capture;
    use glam::Vec3;
    use tenchu_kurenai::{game::Screen, player::View};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut graphics = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    graphics.options.hud = false;
    graphics.options.focal = 360.;
    for (episode, file, point, offset) in [
        (5, 3, [9724., -2250., 290.], [0., -110., -570.]),
        (5, 4, [11533., -1763., -4927.], [0., -125., 570.]),
        (9, 2, [3214., -1150., -2653.], [0., -170., -230.]),
        (9, 3, [4216., -1130., -2148.], [0., -35., 250.]),
        (13, 4, [70., -2100., -10226.], [965., -125., 0.]),
        (13, 0, [1293., -2300., -645.], [0., -80., -810.]),
    ] {
        let mut world = save
            .loadout(Hero::for_episode(episode).unwrap())
            .load_world(&assets, 0, Mission::new(i16::from(episode), 1), &save)?;
        world.story = None;
        world.mission.game.cutscene_mode = 0;
        world.mission.game.cutscene_status = 0;
        world.mission.game.hidden = false;
        world.mission.game.screen = Screen::Playing;
        world.mission.game.fade.alpha = 0.;
        world.player.actor.position = Vec3::from(point);
        let stream = &mut world.streaming;
        stream.resident = Default::default();
        for entry in stream.layout.entries(file) {
            stream.resident.install(entry);
            stream.animations.install(entry);
        }
        stream
            .animations
            .tick(&stream.layout, &stream.resident, u32::MAX, false, |_| 0);
        let rng = world.mission.random;
        graphics.options.camera = Some(View {
            eye: Vec3::from(point) + Vec3::from(offset),
            target: Vec3::from(point),
            ..Default::default()
        });
        for wide in [false, true] {
            graphics.options.widescreen = wide;
            graphics.options.samples = if wide { 4 } else { 1 };
            assert_eq!(graphics.options.aspect(&world) == Aspect::Wide, wide);
            let target = graphics
                .gpu
                .capture_target([if wide { 640 } else { 480 }, 360]);
            let mut draw = |enabled, detail, foam, spray, tag: &str| -> Result<Vec<u8>> {
                graphics.options.water = crate::settings::Water {
                    enabled,
                    detail,
                    foam,
                    spray,
                    reflections: 0,
                    ..Default::default()
                };
                graphics.draw(&assets, &world, &target)?;
                if !tag.is_empty()
                    && let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW")
                {
                    capture::read_image(
                        &graphics.gpu.device,
                        &graphics.gpu.queue,
                        &target,
                        &Path::new(&dir)
                            .join(format!("kurenai-falls-{episode}-{file}-{wide}-{tag}.png")),
                    )?;
                }
                capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target)
            };
            let changed = |a: &[u8], b: &[u8]| {
                a.chunks_exact(4)
                    .zip(b.chunks_exact(4))
                    .filter(|(p, q)| p[..3] != q[..3])
                    .count()
            };
            let source = draw(false, 0, 0, 0, "original")?;
            assert!(source == draw(true, 0, 0, 0, "")?);
            let foam = draw(true, 0, 100, 0, "foam")?;
            let curve = draw(true, 1, 100, 0, "")?;
            let fine = draw(true, 2, 100, 0, "fine")?;
            let spray = draw(true, 2, 100, 100, "spray")?;
            let changes = [
                changed(&source, &foam),
                changed(&foam, &curve),
                changed(&curve, &fine),
                changed(&fine, &spray),
            ];
            if episode == 9 {
                // Both drain walls are painted with the same animated
                // caustics as the water plane. No waterfall is present.
                assert_eq!(changes, [0; 4]);
            } else {
                assert!(
                    changes.iter().all(|&n| n > 50),
                    "episode {episode} file {file}, wide={wide}, {changes:?}"
                );
            }
            assert!(source == draw(false, 0, 0, 0, "")?);
            assert_eq!(world.mission.random, rng);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_waterfall_spray_uses_camera_depth() -> Result<()> {
    use crate::{capture, render_mesh, settings::Water, visuals::water::Spray};
    use bytemuck::Zeroable;
    use glam::Vec3;
    use tenchu_kurenai::player::View;
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let projection = Projection::player(
        View {
            eye: Vec3::new(0., -100., 0.),
            target: Vec3::new(0., -100., 300.),
            ..Default::default()
        },
        360.,
    );
    let points = [
        [-800., -2000., 3000.],
        [800., -2000., 3000.],
        [-800., 0., 3000.],
        [800., 0., 3000.],
    ];
    let spray = Spray::new(&[0, 1, 2, 2, 1, 3].map(|i| render_mesh::Vertex {
        position: points[i],
        flags: render_mesh::WATER | render_mesh::WATERFALL,
        ..Zeroable::zeroed()
    }));
    let settings = Water {
        enabled: true,
        spray: 100,
        ..Default::default()
    };
    let mist = spray.geometry_for_eye(2., projection.eye * 10., Vec3::X, Vec3::NEG_Y, &settings);
    assert!(!mist.vertices.is_empty());
    let mut mesh = Mesh::default();
    let mut wall = super::material_tests::quad(200., 1., [0; 3]);
    for point in &mut wall.vertices {
        point.position[0] = (point.position[0] - 1.) * 200.;
        point.position[1] = point.position[1] * 400. - 100.;
    }
    mesh.scenery_batch(0, &wall, 0x44, Vec3::ZERO, true);
    mesh.weather(&mist.vertices);
    mesh.upload(&gpu);
    for (aspect, width, samples) in [(Aspect::Original, 480, 1), (Aspect::Wide, 640, 4)] {
        gpu.set_samples(samples);
        let mut view = gpu::SCREEN;
        view[..4].copy_from_slice(&aspect.clip(projection.matrix));
        view[5][1] = 1.;
        view[6][0] = aspect.horizontal();
        let target = gpu.capture_target([width, 360]);
        let mut draw = |start| -> Result<Vec<u8>> {
            gpu.draw(
                &target,
                &view,
                [0., 0., width as f32, 360.],
                true,
                |gpu, pass| {
                    mesh.bind(pass);
                    gpu.batch(pass, &mesh, start..mesh.batches.len());
                },
            );
            capture::read_pixels(&gpu.device, &gpu.queue, &target)
        };
        let visible = draw(1)?;
        let hidden = draw(0)?;
        let brightness = |pixels: &[u8]| {
            let mut sides = [0usize; 2];
            for row in pixels.chunks_exact(width as usize * 4) {
                for (i, part) in row.chunks_exact(width as usize * 2).enumerate() {
                    sides[i] += part
                        .chunks_exact(4)
                        .map(|p| usize::from(p[0]))
                        .sum::<usize>();
                }
            }
            sides
        };
        let [left, right] = brightness(&visible);
        assert!(left > 1000 && right > 1000);
        assert_eq!(brightness(&hidden), [0, right]);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_water_diffusion() -> Result<()> {
    use super::screen_tests::{coop, draw_tracks};
    use crate::{settings::Blood, window::kurenai::tracks::Tracks};
    use glam::Vec3;
    use tenchu_kurenai::{player::View, world::ActorEdit};

    let (mut g, assets, mut world) = coop()?;
    world.mission.game.flags = 0;
    world.mission.enemy_control = 1;
    let center = Vec3::new(16600., -901., -8920.);
    world.edit_actor(1, ActorEdit::Move(center))?;
    let victim = &mut world.partner.as_mut().unwrap().player.actor;
    victim.life = 0.;
    victim.change_action(0x20);

    let mut tracks = Tracks::default();
    g.options.blood = Blood::modern();
    for _ in 0..202 {
        world.tick_coop(
            [&Default::default(), &Default::default()],
            [Control::default(); 2],
            &mut || 7,
        )?;
        tracks.stains.advance(&world, &g.options.blood);
    }
    assert!(
        tracks
            .stains
            .water(&g.options.blood)
            .any(|(_, pool, age, _)| pool && age >= 50)
    );
    g.options.blood.kurenai_player_pools = false;
    assert!(
        !tracks
            .stains
            .water(&g.options.blood)
            .any(|(_, pool, _, _)| pool)
    );
    g.options.blood.kurenai_player_pools = true;
    // Inspect the surface before the defeat fade obscures both cameras.
    world.mission.game.fade.alpha = 0.;
    let saved = postcard::to_allocvec(&tracks).unwrap();
    let restored = postcard::from_bytes(&saved).unwrap();

    let target = g.gpu.capture_target([1024, 384]);
    g.options.cinematic = [-1., 1.].map(|side| {
        Some((
            View {
                eye: center + Vec3::new(side * 110., -225., 100.),
                target: center - Vec3::Y * 40.,
                ..Default::default()
            },
            420.,
        ))
    });
    g.options.hud = false;
    let show = |g: &mut Graphics, t: &Tracks, name| {
        draw_tracks(g, &assets, &world, &target, name, Some(t))
    };
    let flow = show(&mut g, &tracks, "water-drift")?;
    assert!(flow == show(&mut g, &restored, "")?);
    g.options.blood.water_flow = 0;
    let still = show(&mut g, &tracks, "water-still")?;
    g.options.blood.water_seconds = 1;
    assert!(
        tracks
            .stains
            .water(&g.options.blood)
            .all(|(_, _, age, _)| age < 60)
    );
    g.options.blood.water_seconds = 0;
    let off = show(&mut g, &tracks, "water-dry")?;
    for (a, b) in [(&flow, &still), (&still, &off)] {
        let mut changed = [0; 2];
        for (i, (p, q)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
            changed[(i % 1024) / 512] += usize::from(p != q);
        }
        assert!(
            changed.into_iter().all(|n| n > 50 && n < 512 * 384 / 3),
            "{changed:?}"
        );
    }
    g.options.blood = Blood::modern();
    assert_eq!(postcard::to_allocvec(&tracks).unwrap(), saved);
    tracks.stains.clear();
    assert!(tracks.stains.water(&g.options.blood).next().is_none());
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_ayame_stream() -> Result<()> {
    use glam::Vec3;
    use tenchu_kurenai::player::View;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut world = save
        .loadout(Hero::Ayame)
        .load_world(&assets, 0, Mission::new(0, 1), &save)?;
    world.story = None;
    world.mission.game.cutscene_status = 0;
    world.mission.game.cutscene_mode = 0;
    world.mission.game.hidden = false;
    for _ in 0..120 {
        world.tick(&Default::default(), Default::default(), &mut || 7)?;
    }
    world.mission.game.fade.alpha = 0.;
    let mut g = super::screen_tests::graphics()?;
    let target = g.gpu.capture_target([1280, 720]);
    g.options.cinematic[0] = Some((
        View {
            eye: Vec3::new(1170., -1579., -7550.),
            target: Vec3::new(1150., -1479., -7820.),
            ..Default::default()
        },
        360.,
    ));
    g.options.hud = false;
    let capture = |g: &mut Graphics, world: &World, modern, tag| {
        g.options.water.enabled = modern;
        super::screen_tests::draw(g, &assets, world, &target, tag)
    };
    let rng = world.mission.random;
    let options = std::mem::take(&mut g.options);
    for (retro, tag) in [(true, "stream-retro"), (false, "stream-high")] {
        g.options = super::super::live::high_preset(retro);
        g.options.cinematic = options.cinematic;
        g.options.all_areas = true;
        g.options.hud = false;
        assert_ne!(g.options.water.enabled, retro);
        super::screen_tests::draw(&mut g, &assets, &world, &target, tag)?;
    }
    g.options = options;
    let original = capture(&mut g, &world, false, "stream-original")?;
    let modern = capture(&mut g, &world, true, "stream-modern")?;
    assert!(original != modern);
    // Change only the packet's random samples, holding scene and time still.
    let stream = &mut world.streaming;
    assert_eq!(stream.animations.water(8).len(), 112);
    stream
        .animations
        .tick(&stream.layout, &stream.resident, 1 << 8, true, |_| 0);
    assert!(modern == capture(&mut g, &world, true, "stream-modern-next")?);
    assert!(original != capture(&mut g, &world, false, "stream-original-next")?);
    assert_eq!(rng, world.mission.random);
    Ok(())
}
