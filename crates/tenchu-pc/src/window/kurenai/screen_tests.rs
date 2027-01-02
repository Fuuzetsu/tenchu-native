use super::*;
use crate::capture;

pub(super) fn graphics() -> Result<Graphics> {
    pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Bgra8Unorm).await
    })
}

pub(super) fn draw(
    g: &mut Graphics,
    assets: &Assets<impl ReadAt>,
    world: &World,
    target: &wgpu::Texture,
    review: &str,
) -> Result<Vec<u8>> {
    draw_tracks(g, assets, world, target, review, None)
}

pub(super) fn draw_tracks(
    g: &mut Graphics,
    assets: &Assets<impl ReadAt>,
    world: &World,
    target: &wgpu::Texture,
    review: &str,
    tracks: Option<&super::super::tracks::Tracks>,
) -> Result<Vec<u8>> {
    g.play(
        assets,
        world,
        Interface {
            tracks,
            pause: &Default::default(),
            subtitles: false,
            result: None,
        },
        target,
    )?;
    if !review.is_empty()
        && let Some(path) = std::env::var_os("TENCHU_MODEL_REVIEW")
    {
        capture::read_image(
            &g.gpu.device,
            &g.gpu.queue,
            target,
            &Path::new(&path).join(format!("kurenai-{review}.png")),
        )?;
    }
    capture::read_pixels(&g.gpu.device, &g.gpu.queue, target)
}

pub(super) fn changed(a: &[u8], b: &[u8]) -> [usize; 2] {
    let mut n = [0; 2];
    for (i, (a, b)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
        n[(i % 1280) / 640] += usize::from(a != b);
    }
    n
}

pub(super) fn check_views(
    g: &mut Graphics,
    assets: &Assets<impl ReadAt>,
    w: &World,
    tracks: &super::super::tracks::Tracks,
    split: &[u8],
) -> Result<()> {
    let half = g.gpu.capture_target([640, 480]);
    for i in 0..2 {
        g.options.network_view = Some(i);
        let local = draw_tracks(g, assets, w, &half, "", Some(tracks))?;
        let error = local
            .chunks_exact(2560)
            .zip(split.chunks_exact(5120))
            .flat_map(|(a, b)| a.iter().zip(&b[i * 2560..][..2560]))
            .map(|(x, y)| usize::from(x.abs_diff(*y)))
            .sum::<usize>();
        assert!(error < local.len(), "camera {i} error {error}");
    }
    g.options.network_view = None;
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_scene_lens() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1024, 768]);
    for (episode, ticks) in [(7, 90), (6, 735)] {
        let hero = Hero::for_episode(episode).unwrap();
        let mut w =
            save.loadout(hero)
                .load_world(&assets, 0, Mission::new(episode.into(), 1), &save)?;
        for _ in 0..ticks {
            w.tick(&Default::default(), Default::default(), &mut || 7)?;
        }
        assert_ne!(w.mission.game.cutscene_status & 1, 0);
        let seed = w.mission.random;
        let fog = w.display.fog.current;
        // Both openings clear camera 7 on frame zero. Only EP6 had
        // a regional blend in flight, restoring the far bands.
        if episode == 7 {
            assert_eq!([fog.far_defocus, fog.near_defocus], [0., 0.]);
            continue;
        }
        assert_eq!([fog.far_defocus, fog.near_defocus], [900., -10.]);
        let clear = {
            w.display.fog.current.far_defocus = 0.;
            draw(&mut g, &assets, &w, &target, "scene-lens-off")?
        };
        w.display.fog.current = fog;
        let focused = draw(&mut g, &assets, &w, &target, "scene-lens-on")?;
        // The far bands cross the scaffolding and tree on the right.
        // The player in front of them stays sharp.
        let changed = |x: usize, y: usize| {
            let i = (y * 1024 + x) * 4;
            clear[i..i + 4] != focused[i..i + 4]
        };
        assert!((348..496).all(|y| (448..500).all(|x| !changed(x, y))));
        let count: usize = (160..460)
            .map(|y| (720..980).filter(|&x| changed(x, y)).count())
            .sum();
        assert!(count > 500, "{count}");
        g.options.stage_blur = false;
        assert!(focused == draw(&mut g, &assets, &w, &target, "")?);
        assert_eq!(w.mission.random, seed);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_hud_and_cinema_priority() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut g = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;

    let mut theater =
        tenchu_kurenai::world::Playhouse::load(&assets, &save, 0, 0, Default::default())?;
    for _ in 0..800 {
        assert!(!theater.tick(&assets, &Default::default(), &mut || 7)?);
        let p = &theater.world.story.as_ref().unwrap().director.playback;
        if (p.cut, p.frame) == (2, 118) {
            break;
        }
    }
    let mut w = theater.world;
    let p = &w.story.as_ref().unwrap().director.playback;
    assert_eq!((p.cut, p.frame), (2, 118));
    let target = g.gpu.capture_target([512, 384]);
    let status = w.mission.game.cutscene_status;
    assert_eq!(status & 0xc1, 1);
    let seed = w.mission.random;
    g.options.curtains = false;
    let open = draw(&mut g, &assets, &w, &target, "trim-open")?;
    g.options.curtains = true;
    let trim = draw(&mut g, &assets, &w, &target, "trim-on")?;
    let mut changed = [0usize; 2];
    for (i, (a, b)) in open.chunks_exact(4).zip(trim.chunks_exact(4)).enumerate() {
        let y = (i / 512) as f32 + 0.5;
        if (24.0..184.0).contains(&(y * 224. / 384.)) {
            assert_eq!(a, b);
        } else {
            assert_eq!(b, [0, 0, 0, 255]);
            changed[usize::from(y > 192.)] += usize::from(a != b);
        }
    }
    assert!(changed.iter().all(|&n| n > 500), "{changed:?}");
    // This frame's seven glyphs start at y = 184.5, on the lower bar.
    g.draw(&assets, &w, &target)?;
    let titled = capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)?;
    let line = &titled[316 * 512 * 4..];
    assert!(line.chunks_exact(4).filter(|p| p[0] > 64).count() > 100);
    w.mission.game.cutscene_status = status | 0x80;
    assert!(open == draw(&mut g, &assets, &w, &target, "")?);
    w.mission.game.cutscene_status = status | 0x40;
    w.display.fog.current.effects = 0;
    let waiting = draw(&mut g, &assets, &w, &target, "")?;
    assert!(waiting.chunks_exact(4).all(|p| p == [0, 0, 0, 255]));
    assert_eq!(w.mission.random, seed);
    // A cutscene fade stops beneath the trim. Outside a cut it also
    // covers the priority-1 sprites (checked below).
    w.mission.game.cutscene_status = status;
    w.mission.game.fade.color = 0xffffff;
    w.mission.game.fade.alpha = 128.;
    let white = draw(&mut g, &assets, &w, &target, "")?;
    assert_eq!(&white[..4], [0, 0, 0, 255]);
    assert_eq!(&white[192 * 512 * 4..][..4], [255; 4]);

    let mut w = save.loadout(Hero::for_episode(0).unwrap()).load_world(
        &assets,
        0,
        Mission::new(0, 1),
        &save,
    )?;
    w.enable_coop(&assets, 0)?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    for _ in 0..12 {
        w.tick_coop(
            [&Default::default(), &Default::default()],
            [Control::default(); 2],
            &mut || 7,
        )?;
    }
    w.mission.game.fade.alpha = 0.;
    let target = g.gpu.capture_target([1024, 384]);
    let unlit = draw(&mut g, &assets, &w, &target, "")?;
    // T-FADE writes an untextured #808080 plate. At fade tick six
    // of ten the remaining 105 is the exact increment in each RGB byte.
    w.mission
        .hit_events
        .push(tenchu_kurenai::mission::HitEvent::ClashFlash(105));
    let flash = draw(&mut g, &assets, &w, &target, "clash")?;
    w.mission.hit_events.pop();
    for (pixel, lit) in unlit.iter().zip(&flash) {
        assert_eq!(*lit, pixel.saturating_add(105));
    }
    w.mission.game.paused = true;
    draw(&mut g, &assets, &w, &target, "hud")?;
    // Replace only the priority-0 image with black. The real disc cockpit
    // and cursor must remain visible in both halves of the final picture.
    for f in [
        &mut w.display.fog.current,
        &mut w.partner.as_mut().unwrap().fog.current,
    ] {
        f.effects = 3;
        f.blur = [0, 0, 0, 128];
    }
    for samples in [1, 4] {
        g.options.samples = samples;
        g.options.hud = false;
        let hidden = draw(&mut g, &assets, &w, &target, "")?;
        g.options.hud = true;
        let shown = draw(&mut g, &assets, &w, &target, "")?;
        let mut changes = [0usize; 2];
        for (i, (a, b)) in hidden
            .chunks_exact(4)
            .zip(shown.chunks_exact(4))
            .enumerate()
        {
            if a != b {
                assert_eq!(a, [0, 0, 0, 255]);
                changes[i / 512 % 2] += 1;
            }
        }
        assert!(changes.iter().all(|&n| n > 1000), "{changes:?}");
    }
    w.mission.game.fade.color = 0xffffff;
    w.mission.game.fade.alpha = 128.;
    assert!(
        draw(&mut g, &assets, &w, &target, "")?
            .iter()
            .all(|&n| n == 255)
    );
    Ok(())
}

pub(super) fn coop() -> Result<(Graphics, Assets<crate::source::DiscSource>, World)> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut w = save
        .loadout(Hero::Ayame)
        .load_world(&assets, 0, Mission::new(3, 1), &save)?;
    w.enable_coop(&assets, 0)?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    for _ in 0..90 {
        w.tick_coop(
            [&Default::default(), &Default::default()],
            [Control::default(); 2],
            &mut || 7,
        )?;
    }
    let g = graphics()?;
    Ok((g, assets, w))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_performance() -> Result<()> {
    let (mut g, assets, w) = coop()?;
    let target = g.gpu.capture_target([512, 192]);
    let original = draw(&mut g, &assets, &w, &target, "")?;
    let supported = g
        .gpu
        .device
        .features()
        .contains(crate::renderer::timing::FEATURES);
    for (i, local) in [None, None, Some(1), Some(0), None, None]
        .into_iter()
        .enumerate()
    {
        g.options.network_view = local;
        g.gpu.measure_frame(true);
        let image = draw(&mut g, &assets, &w, &target, "")?;
        if local.is_none() {
            assert!(image == original);
        }
        let p = g.gpu.profile.as_ref().unwrap();
        assert!(p.submit_ms > 0.);
        assert_eq!(p.timer.is_some(), supported);
        if let Some(timer) = &p.timer {
            assert_eq!(timer.submitted_serial(), (i + 1) as u64);
            if i > 0 {
                let sample = timer.latest.unwrap();
                assert_eq!(sample.serial, i as u64);
                assert!(sample.milliseconds[1] > 0.);
            }
        }
    }
    g.gpu.measure_frame(false);
    assert!(g.gpu.profile.as_ref().unwrap().timer.is_none());
    assert!(draw(&mut g, &assets, &w, &target, "")? == original);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_image_effects() -> Result<()> {
    let (mut g, assets, mut w) = coop()?;
    let target = g.gpu.capture_target([1024, 384]);
    let original = draw(&mut g, &assets, &w, &target, "post-off")?;
    if g.gpu.post_backend.is_none() {
        return Ok(());
    }
    let seed = w.mission.random;
    g.options.post.enabled = true;
    g.options.post.saturation = 0;
    g.options.post.bloom_threshold = 35;
    let grade = draw(&mut g, &assets, &w, &target, "post-gray")?;
    assert!(grade == draw(&mut g, &assets, &w, &target, "")?);
    let mut changed = [0; 2];
    let mut retained = [0; 2];
    for (i, (a, b)) in original
        .chunks_exact(4)
        .zip(grade.chunks_exact(4))
        .enumerate()
    {
        let slot = (i % 1024) / 512;
        assert_eq!(b[3], 255);
        if a[0].abs_diff(a[1]) > 10 {
            if b[0] == b[1] && b[1] == b[2] {
                changed[slot] += 1;
            } else if a == b {
                retained[slot] += 1;
            }
        }
    }
    assert!(changed.into_iter().all(|n| n > 1000), "{changed:?}");
    assert!(retained.into_iter().all(|n| n > 50), "{retained:?}");
    g.options.post.enabled = false;
    assert!(original == draw(&mut g, &assets, &w, &target, "")?);
    g.options.post.enabled = true;
    g.options.post.saturation = 100;
    g.options.post.bloom = 35;
    g.options.post.sharpen = 25;
    g.options.post.vignette = 40;
    g.options.post.occlusion = 100;
    g.options.hud = false;
    for samples in [1, 4] {
        g.options.samples = samples;
        let shadowed = draw(&mut g, &assets, &w, &target, "post-graded")?;
        g.options.post.occlusion = 0;
        let bright = draw(&mut g, &assets, &w, &target, "")?;
        let darkened = shadowed
            .iter()
            .zip(bright)
            .filter(|(a, b)| **a < *b)
            .count();
        assert!(darkened > 250, "{samples}x changed {darkened} channels");
        g.options.post.occlusion = 100;
    }
    w.mission.game.paused = true;
    let odd = g.gpu.capture_target([1011, 501]);
    let paused = draw(&mut g, &assets, &w, &odd, "")?;
    assert!(paused == draw(&mut g, &assets, &w, &odd, "")?);
    assert_eq!(w.mission.random, seed);
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_full_view_post_keeps_ungraded_feedback() -> Result<()> {
    let mut gpu = graphics()?.gpu;
    if gpu.post_backend.is_none() {
        return Ok(());
    }
    let mut mesh = Mesh::default();
    mesh.rect([0., 0., 512., 224.], [1., 0., 0., 1.]);
    mesh.rect([0., 0., 512., 224.], [0., 0., 0., 1.]);
    mesh.upload(&gpu);
    let target = gpu.capture_target([128, 96]);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&Aspect::Original.clip(Projection::default().matrix));
    let post = crate::settings::Post {
        enabled: true,
        saturation: 0,
        occlusion: 0,
        ..Default::default()
    };
    for samples in [1, 4] {
        gpu.set_samples(samples);
        for tick in 0..2 {
            let slot = tick as usize;
            gpu.layers(
                gpu::Frame {
                    lists: None,
                    water: None,
                    materials: None,
                    target: &target,
                    view: &view,
                    clear: true,
                    rect: [0., 0., 128., 96.],
                    effect: gpu::ScreenEffect {
                        post: (tick == 0).then_some((post, 1.)),
                        time: Some(gpu::FrameTime {
                            aspect: Aspect::Original,
                            episode: 3,
                            layout: gpu::FrameLayout::Single(0),
                            tick,
                        }),
                        effects: tick as u8,
                        blur: [128; 4],
                        ..Default::default()
                    },
                },
                None,
                |gpu, pass| {
                    mesh.bind(pass);
                    gpu.batch(pass, &mesh, slot..slot + 1);
                },
                |_, _, _, _| {},
                |_, _| {},
            );
            let rgba = capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
            let at = (128 * 48 + 64) * 4;
            let p = &rgba[at..at + 4];
            if tick == 0 {
                assert!(p[0] > 30 && p[0] == p[1] && p[1] == p[2], "{p:?}");
            } else {
                assert_eq!(p, [255, 0, 0, 255]);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_post_cameras_keep_bloom_out_of_the_other_view() -> Result<()> {
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    if gpu.post_backend.is_none() {
        return Ok(());
    }
    let mut mesh = Mesh::default();
    mesh.rect([0., 0., 512., 224.], [1., 0., 0., 1.]);
    mesh.rect([0., 0., 512., 224.], [0., 0., 0., 1.]);
    mesh.rect([0., 0., 32., 32.], [0., 1., 0., 1.]);
    mesh.upload(&gpu);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&Aspect::Original.clip(Projection::default().matrix));
    let target = gpu.capture_target([256, 112]);
    let post = crate::settings::Post {
        enabled: true,
        bloom: 100,
        bloom_threshold: 25,
        saturation: 0,
        occlusion: 0,
        ..Default::default()
    };
    for samples in [1, 4] {
        gpu.set_samples(samples);
        for live in [false, true] {
            for slot in 0..2 {
                gpu.layers(
                    gpu::Frame {
                        lists: None,
                        water: None,
                        materials: None,
                        target: &target,
                        view: &view,
                        clear: slot == 0,
                        rect: [128. * slot as f32, 8., 128., 96.],
                        effect: gpu::ScreenEffect {
                            post: Some((post, 1.)),
                            time: live.then_some(gpu::FrameTime {
                                aspect: Aspect::Original,
                                episode: 3,
                                layout: gpu::FrameLayout::Split(Default::default()),
                                tick: 10,
                            }),
                            ..Default::default()
                        },
                    },
                    None,
                    |gpu, pass| {
                        mesh.bind(pass);
                        gpu.batch(pass, &mesh, slot..slot + 1);
                    },
                    |_, _, _, _| {},
                    |gpu, pass| {
                        mesh.bind(pass);
                        gpu.overlay(pass, &mesh, 2..3);
                    },
                );
            }
            let rgba = capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
            let pixel = |x: usize, y: usize| {
                let at = (256 * y + x) * 4;
                &rgba[at..at + 4]
            };
            assert_eq!(pixel(3, 10), [0, 255, 0, 255]);
            assert_eq!(pixel(131, 10), [0, 255, 0, 255]);
            for x in 0..256 {
                assert_eq!(pixel(x, 3), [0, 0, 0, 255]);
                let p = pixel(x, 48);
                if x < 128 {
                    assert!(p[0] > 30 && p[0] == p[1] && p[1] == p[2], "{x} {p:?}");
                } else {
                    assert_eq!(p, [0, 0, 0, 255], "{x} {samples}x live {live}");
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_surface_detail() -> Result<()> {
    let (mut g, assets, w) = coop()?;
    let target = g.gpu.capture_target([1280, 480]);
    let original = draw(&mut g, &assets, &w, &target, "surface-original")?;
    g.options.surface_strength = 100;
    g.options.surface_detail = 1;
    let bump = draw(&mut g, &assets, &w, &target, "surface-bump")?;
    g.options.surface_detail = 2;
    let parallax = draw(&mut g, &assets, &w, &target, "surface-parallax")?;
    for (a, b) in [(&original, &bump), (&bump, &parallax)] {
        let mut changed = [0; 2];
        for (i, (left, right)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
            if left != right {
                changed[i % 1280 / 640] += 1;
            }
        }
        assert!(changed.into_iter().all(|n| n > 1024), "{changed:?}");
    }
    g.options.surface_strength = 0;
    assert!(original == draw(&mut g, &assets, &w, &target, "")?);
    g.options.surface_strength = 100;
    g.options.surface_detail = 0;
    assert!(original == draw(&mut g, &assets, &w, &target, "")?);
    g.options.samples = 4;
    g.options.magnification = 2;
    g.options.filtering = 4;
    g.options.surface_detail = 2;
    let grade = draw(&mut g, &assets, &w, &target, "")?;
    g.options.shading = false;
    let flat = draw(&mut g, &assets, &w, &target, "")?;
    g.options.surface_detail = 0;
    assert!(flat == draw(&mut g, &assets, &w, &target, "")?);
    g.options.shading = true;
    assert!(grade != draw(&mut g, &assets, &w, &target, "")?);
    Ok(())
}

#[test]
fn kurenai_blood_settings_follow_the_visual_preset() {
    use crate::settings::{
        Blood, BloodStyle, Settings,
        menu::{Item, Page, rows_for},
        presets::{MODERN_HIGH, MODERN_ULTRA},
        runtime::Runtime,
    };
    let mut settings = Settings::default();
    let runtime = Runtime::Kurenai;
    for (page, items) in [
        (
            Page::ModelRefinement,
            [Item::HeroModels, Item::CharacterRefinement],
        ),
        (Page::Assets, [Item::SmoothModels, Item::ModelDetail]),
    ] {
        assert!(runtime.pages().contains(&page));
        let rows = rows_for(runtime, page, &settings, &Default::default(), false);
        for item in items {
            assert!(rows.iter().any(|row| row.item == item));
            assert_ne!(runtime.help(item, "fallback"), "fallback");
        }
    }
    let contact = Page::ContactEffects;
    assert!(runtime.pages().contains(&contact));
    let rows = rows_for(runtime, contact, &settings, &Default::default(), false);
    for item in [
        Item::GrappleDetail,
        Item::ContactSparks,
        Item::ContactSplashes,
        Item::ContactScatter,
        Item::SparkDensity,
        Item::Gunfire,
    ] {
        assert!(rows.iter().any(|row| row.item == item));
        assert_ne!(runtime.help(item, "fallback"), "fallback");
    }
    let page = Page::PersistentEffects;
    assert!(runtime.pages().contains(&page));
    let rows = rows_for(runtime, page, &settings, &Default::default(), false);
    for item in [
        Item::BloodPreset,
        Item::BloodRunoff,
        Item::BloodModels,
        Item::BloodWeapons,
        Item::WeaponBloodMetalOnly,
        Item::WeaponBloodCoverage,
        Item::WeaponBloodFlow,
        Item::BloodHit,
        Item::BloodGround,
        Item::BloodDrips,
        Item::BloodSeconds,
        Item::BloodSpurts,
        Item::GushStyle,
        Item::DeathGush,
        Item::GushSeconds,
        Item::BloodDeath,
        Item::BloodAmount,
        Item::BloodDeathSize,
        Item::BloodRetain,
        Item::BloodConform,
        Item::BloodyFootprints,
        Item::BloodFadeSeconds,
        Item::BloodWaterSeconds,
        Item::BloodWaterFlow,
        Item::BloodMarks,
        Item::BloodMemory,
        Item::ClearBlood,
    ] {
        assert!(rows.iter().any(|row| row.item == item));
        assert_ne!(runtime.help(item, "fallback"), "fallback");
    }
    let toggle = Item::KurenaiPlayerPools;
    assert!(
        rows.iter()
            .any(|row| row.item == toggle && row.value == "On")
    );
    assert!(!rows.iter().any(|row| row.item == Item::BloodPlayerDeath));
    let old = settings.graphics.blood.player_death;
    assert!(toggle.change_setting(&mut settings, 1));
    assert!(!settings.graphics.blood.kurenai_player_pools);
    assert_eq!(settings.graphics.blood.player_death, old);
    settings.retro = true;
    assert!(settings.rendering().graphics.blood.kurenai_player_pools);
    settings.retro = false;
    assert!(toggle.reset_setting(&mut settings));
    for preset in [MODERN_HIGH, MODERN_ULTRA] {
        settings.graphics.set_preset(preset);
        assert!(settings.rendering().graphics.blood.kurenai_player_pools);
        assert!(settings.rendering().graphics.models.heroes);
        assert_eq!(
            settings.rendering().graphics.models.characters,
            if preset == MODERN_HIGH { 1 } else { 2 }
        );
        assert!(settings.rendering().graphics.models.grapple);
        let effects = &settings.rendering().graphics.effects;
        assert!(effects.scatter);
        assert!(effects.splashes && effects.gunfire && effects.sparks && effects.spark_density > 0);
        let b = settings.rendering().graphics.blood;
        assert!(b.runoff && b.model_stains && b.weapons && b.weapon_metal_only);
        assert_eq!((b.water_seconds, b.water_flow), (4, 100));
        assert_eq!((b.weapon_coverage, b.weapon_flow), (140, 100));
        assert_eq!([b.hit, b.ground, b.death], [BloodStyle::Modern; 3]);
        assert!(Item::BloodHit.change_setting(&mut settings, 1));
        assert_eq!(settings.graphics.blood.hit, BloodStyle::Off);
        settings.retro = true;
        assert!(!settings.rendering().graphics.effects.sparks);
        assert!(!settings.rendering().graphics.effects.splashes);
        assert!(!settings.rendering().graphics.effects.scatter);
        assert!(!settings.rendering().graphics.effects.gunfire);
        assert!(!settings.rendering().graphics.models.heroes);
        assert_eq!(settings.rendering().graphics.models.characters, 0);
        assert!(!settings.rendering().graphics.models.grapple);
        assert_eq!(settings.rendering().graphics.blood, Blood::default());
        settings.retro = false;
        assert_eq!(settings.rendering().graphics.blood.hit, BloodStyle::Off);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_blood_layers() -> Result<()> {
    use crate::{rewind::Recorder, settings::BloodStyle};
    use glam::Vec3;
    use tenchu_kurenai::{particles::Task, player::View};

    let (mut g, assets, mut w) = coop()?;
    let c = &mut w.partner.as_mut().unwrap().player.actor;
    c.life = 0.;
    c.change_action(0x20);
    for _ in 0..225 {
        w.tick_coop(
            [&Default::default(), &Default::default()],
            [Control::default(); 2],
            &mut || 7,
        )?;
    }
    let pool = w
        .mission
        .particles
        .tasks
        .iter()
        .find_map(|task| match task {
            Task::Animation(a) if a.kind == 281 => Some(a),
            _ => None,
        })
        .unwrap();
    assert_eq!(pool.particles.len(), 4);
    g.options.cinematic = [-1., 1.].map(|side| {
        Some((
            View {
                eye: pool.position + Vec3::new(side * 95., -190., 60.),
                target: pool.position,
                ..Default::default()
            },
            450.,
        ))
    });
    g.options.hud = false;
    let snapshot = || -> Result<Vec<u8>> {
        let mut recorder = Recorder::default();
        w.capture(&mut recorder)?;
        recorder.finish()?.bytes()
    };
    let state = snapshot()?;
    let target = g.gpu.capture_target([1024, 384]);
    let original = draw(&mut g, &assets, &w, &target, "blood-original")?;
    let different = |a: &[u8], b: &[u8]| {
        let mut changed = [0; 2];
        for (i, (p, q)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
            changed[(i % 1024) / 512] += usize::from(p != q);
        }
        assert!(
            changed.into_iter().all(|n| n > 20 && n < 512 * 384 / 2),
            "{changed:?}"
        );
    };
    g.options.blood.death = BloodStyle::Off;
    let off = draw(&mut g, &assets, &w, &target, "blood-off")?;
    different(&original, &off);
    g.options.blood = Default::default();
    g.options.blood.kurenai_player_pools = false;
    assert!(off == draw(&mut g, &assets, &w, &target, "blood-no-hero-pool")?);
    // Kill spray is still running on the same field as the pool.
    g.options.blood.hit = BloodStyle::Off;
    g.options.blood.ground = BloodStyle::Off;
    let hidden = draw(&mut g, &assets, &w, &target, "blood-hidden")?;
    different(&off, &hidden);
    g.options.blood = Default::default();
    g.options.blood.death = BloodStyle::OriginalHd;
    let hd = draw(&mut g, &assets, &w, &target, "blood-hd")?;
    different(&original, &hd);
    g.options.blood.death = BloodStyle::Modern;
    let modern = draw(&mut g, &assets, &w, &target, "blood-modern")?;
    different(&hd, &modern);
    g.options.blood.death_size = 150;
    let large = draw(&mut g, &assets, &w, &target, "blood-large")?;
    different(&modern, &large);
    g.options.blood.palette = 3;
    g.options.blood.color = [4, 20, 130];
    different(&large, &draw(&mut g, &assets, &w, &target, "")?);
    g.options.blood.amount = 0;
    assert!(hidden == draw(&mut g, &assets, &w, &target, "")?);
    g.options.blood = Default::default();
    assert!(original == draw(&mut g, &assets, &w, &target, "")?);
    g.options.blood.retain_original = true;
    let mut tracks = super::super::tracks::Tracks::default();
    tracks.stains.advance(&w, &g.options.blood);
    assert_eq!(
        tracks
            .stains
            .visible(&g.options.blood)
            .filter(|(m, _)| m.pool)
            .count(),
        4
    );
    let mut old = serde_json::to_value(&tracks).unwrap();
    old["stains"].as_object_mut().unwrap().remove("wet");
    old["stains"]
        .as_object_mut()
        .unwrap()
        .remove("streams")
        .unwrap();
    for sample in old["stains"]["marks"].as_array_mut().unwrap() {
        sample["stamp"] = sample["stamp"]["Particle"].take();
    }
    let legacy = serde_json::from_value(old).unwrap();
    let retained = draw_tracks(
        &mut g,
        &assets,
        &w,
        &target,
        "blood-retained",
        Some(&tracks),
    )?;
    different(&retained, &off);
    assert!(retained == draw_tracks(&mut g, &assets, &w, &target, "", Some(&legacy))?);
    g.options.blood.kurenai_player_pools = false;
    assert!(!tracks.stains.visible(&g.options.blood).any(|(p, _)| p.pool));
    let no_pool = draw_tracks(&mut g, &assets, &w, &target, "", Some(&tracks))?;
    different(&retained, &no_pool);
    g.options.blood.kurenai_player_pools = true;
    g.options.blood.conform_retained = false;
    let flat = draw_tracks(&mut g, &assets, &w, &target, "blood-flat", Some(&tracks))?;
    different(&retained, &flat);
    g.options.blood.conform_retained = true;
    assert!(state == snapshot()?);

    // The JP task owns a finite pool ring. The retired sample must draw
    // in both views without adding another particle task or hit event.
    w.mission
        .particles
        .tasks
        .retain(|t| !matches!(t,Task::Animation(a) if a.kind == 281));
    let retired = draw_tracks(&mut g, &assets, &w, &target, "blood-retired", Some(&tracks))?;
    assert!(retired == retained);
    g.options.blood.kurenai_player_pools = false;
    assert!(no_pool == draw_tracks(&mut g, &assets, &w, &target, "", Some(&tracks))?);
    tracks.stains.clear();
    let cleared = draw_tracks(&mut g, &assets, &w, &target, "blood-cleared", Some(&tracks))?;
    g.options.blood.ground = BloodStyle::Off;
    assert!(cleared == draw(&mut g, &assets, &w, &target, "")?);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_impact_sparks() -> Result<()> {
    use crate::{kurenai::coop_tests::paired_combat_at, rewind::Recorder};
    use glam::Vec3;
    use tenchu_kurenai::{particles::render::weapon_impacts, player::View};

    // Across the room from the table so both views can see the weapon.
    let (mut w, _, ports) = paired_combat_at(true, [false, true], -80.);
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    let [a, b] = &ports;
    for _ in 0..80 {
        w.tick_coop([a, b], [Control::default(); 2], &mut || 0)?;
        if weapon_impacts(&w).any(|(_, age)| age == 3) {
            break;
        }
    }
    let (origin, fields) = weapon_impacts(&w).next().unwrap();
    assert_eq!(fields, 3);
    assert_eq!(w.partner.as_ref().unwrap().player.actor.action, 0x4a);
    g.options.cinematic = [-1., 1.].map(|side| {
        Some((
            View {
                eye: origin + Vec3::new(side * 138., -65., -18.),
                target: origin,
                ..Default::default()
            },
            450.,
        ))
    });
    g.options.hud = false;
    let state = || -> Result<Vec<u8>> {
        let mut recorder = Recorder::default();
        w.capture(&mut recorder)?;
        recorder.finish()?.bytes()
    };
    let before = state()?;
    let target = g.gpu.capture_target([1024, 384]);
    let original = draw(&mut g, &assets, &w, &target, "sparks-original")?;
    g.options.effects.sparks = true;
    let modern = draw(&mut g, &assets, &w, &target, "sparks-modern")?;
    let mut changed = [0; 2];
    for (i, (p, q)) in original
        .chunks_exact(4)
        .zip(modern.chunks_exact(4))
        .enumerate()
    {
        changed[(i % 1024) / 512] += usize::from(p[..3] != q[..3]);
    }
    assert!(
        changed.into_iter().all(|n| n > 100 && n < 512 * 384 / 2),
        "{changed:?}"
    );
    g.options.effects.spark_density = 300;
    assert!(modern != draw(&mut g, &assets, &w, &target, "sparks-max")?);
    g.options.effects.spark_density = 0;
    assert!(original == draw(&mut g, &assets, &w, &target, "")?);
    g.options.effects.spark_density = 100;
    assert!(modern == draw(&mut g, &assets, &w, &target, "")?);
    assert!(before == state()?);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_modern_gunfire() -> Result<()> {
    use glam::Vec3;
    use tenchu_kurenai::{
        input::{Pad, Port, TRIANGLE},
        items::Rack,
        mission::HitEvent,
        particles::render::gunfire,
        player::View,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    g.options.hud = false;
    let target = g.gpu.capture_target([1024, 384]);
    for (code, birth, kind) in [(0x2749, 81, 120), (0x2746, 66, 122)] {
        let mut w = World::load(
            &assets,
            Hero::Rin,
            0,
            Mission::new(0, 1),
            0,
            &Rack::from_save([-1; 100]),
        )?;
        w.story = None;
        w.mission.game.cutscene_status = 0;
        w.mission.game.cutscene_mode = 0;
        w.mission.game.hidden = false;
        w.enable_coop(&assets, 0)?;
        let mut port = Port::default();
        let mut launch = None;
        let mut impact = None;
        for t in 0..=birth + 34 {
            if t == 25 {
                w.mission.game.flags = 0;
                w.player.actor.inventory.add(code, 1);
            }
            port.update(Pad {
                buttons: if t == 25 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            w.tick_coop(
                [&port, &Port::default()],
                [Control::default(); 2],
                &mut || 9,
            )?;
            for event in &w.mission.hit_events {
                if let HitEvent::Effect {
                    kind: tag,
                    position,
                    angles,
                    ..
                } = *event
                {
                    if tag == kind {
                        assert_eq!(t, birth);
                        launch = Some((position, angles));
                    } else if tag == 121 {
                        impact = Some((t, position));
                    }
                }
            }
            if t < birth + 2 {
                assert!(gunfire(&w).next().is_none());
                continue;
            }
            if t == birth + 34 {
                assert!(gunfire(&w).all(|(_, direction, _)| direction.is_none()));
                assert!(impacts::lights(&w).next().is_none());
                break;
            }
            let (p, d) = launch.unwrap();
            let age = t - birth - 2;
            let (origin, direction, fields) = gunfire(&w).find(|(_, d, _)| d.is_some()).unwrap();
            assert_eq!((origin, fields), (p, age));
            assert!(direction.unwrap().distance(d) < 0.001);
            assert_eq!(impacts::lights(&w).count(), usize::from(age < 6));
            if let Some((at, hit)) = impact
                && t == at + 2
            {
                assert!(gunfire(&w).any(|a| a == (hit, None, 0)));
            }
            if !matches!(age, 1 | 13) {
                continue;
            }
            g.options.cinematic = [-1., 1.].map(|side| {
                Some((
                    View {
                        eye: p + Vec3::new(-95., -70., side * 62.),
                        target: p + d * 12.,
                        ..Default::default()
                    },
                    450.,
                ))
            });
            let name = format!("gun-{code}-{age}");
            g.options.effects.gunfire = false;
            let original = draw(&mut g, &assets, &w, &target, &format!("{name}-original"))?;
            g.options.effects.gunfire = true;
            let modern = draw(&mut g, &assets, &w, &target, &format!("{name}-modern"))?;
            assert!(original != modern, "{name}");
            g.options.effects.gunfire = false;
            assert!(original == draw(&mut g, &assets, &w, &target, "")?);
        }
        assert_eq!(impact.is_some(), code == 0x2749);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_braided_grapple() -> Result<()> {
    use glam::Vec3;
    use tenchu_kurenai::player::View;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = crate::kurenai::player_tests::hook::grappling_world(&assets, 90);
    w.story = None;
    w.mission.game.hidden = false;
    let rope = w.mission.items.items[0].rope_points();
    let center = rope[rope.len() / 2];
    let mut g = graphics()?;
    g.options.hud = false;
    g.options.focal = 450.;
    g.options.camera = Some(View {
        eye: center + Vec3::Z * 190.,
        target: center,
        ..Default::default()
    });
    let target = g.gpu.capture_target([768, 576]);
    for paused in [false, true] {
        w.mission.game.paused = paused;
        let name = if paused { "grapple-paused" } else { "grapple" };
        let original = draw(&mut g, &assets, &w, &target, &format!("{name}-original"))?;
        g.options.grapple = true;
        let modern = draw(&mut g, &assets, &w, &target, &format!("{name}-modern"))?;
        let pixels = original
            .chunks_exact(4)
            .zip(modern.chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count();
        assert!(pixels > 150, "{name} changed {pixels} pixels");
        g.options.grapple = false;
        assert!(original == draw(&mut g, &assets, &w, &target, "")?);
        assert_eq!(w.mission.items.items[0].rope_points(), rope);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_first_taut_rope() -> Result<()> {
    use crate::kurenai::coop_tests::traversal::launch_pair;
    use glam::Vec3;
    use tenchu_kurenai::player::View;

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let (mut w, _) = launch_pair([0x2710, 0x2713], 114)?;
    let id = w.player.item.held.unwrap();
    let item = w.mission.items.item(id).unwrap();
    assert_ne!(item.body.flags & 0x4000, 0);
    // Frame the middle of the strip away from either actor and the head,
    // whose model is also omitted by the original pause callback.
    let center = (w.player.model.bone_position(9) + item.body.position) * 0.5;
    let mut g = graphics()?;
    g.options.hud = false;
    g.options.network_view = Some(0);
    g.options.camera = Some(View {
        eye: center + Vec3::Z * 190.,
        target: center,
        ..Default::default()
    });
    g.options.focal = 450.;
    let target = g.gpu.capture_target([768, 576]);
    for (name, braid) in [("original", false), ("braided", true)] {
        g.options.grapple = braid;
        let curved = draw(&mut g, &assets, &w, &target, &format!("hook-wait-{name}"))?;
        w.mission.game.paused = true;
        let taut = draw(&mut g, &assets, &w, &target, &format!("hook-taut-{name}"))?;
        assert!(curved != taut);
        w.mission.game.paused = false;
        assert!(curved == draw(&mut g, &assets, &w, &target, "")?);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_interrupted_grapple_and_tether() -> Result<()> {
    use crate::kurenai::coop_tests::traversal::launch_pair;
    use glam::Vec3;
    use tenchu_kurenai::{player::View, world::ActorEdit};

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    g.options.hud = false;
    let target = g.gpu.capture_target([1280, 480]);
    for (code, field, owner) in [(0x2710, 90, 0), (0x2748, 80, 1)] {
        let mut codes = [0x2713; 2];
        codes[owner] = code;
        let (mut w, _) = launch_pair(codes, field)?;
        let slot = w
            .mission
            .items
            .items
            .iter()
            .position(|i| i.code == code)
            .unwrap();
        let head = &w.mission.items.items[slot];
        let action = head.user_action;
        let rope = head.rope_points();
        // A returning tether has its own paused path starting at the head.
        let center = rope
            .get(rope.len() / 2)
            .copied()
            .unwrap_or(head.body.position);
        g.options.cinematic = [-20., 20.].map(|x| {
            Some((
                View {
                    eye: center + Vec3::new(x, -18., 190.),
                    target: center,
                    ..Default::default()
                },
                450.,
            ))
        });
        w.mission.game.paused = true;
        w.edit_actor(owner, ActorEdit::Move(Vec3::new(3487.5, -1300., -1780.)))?;
        let interrupted = w.mission.items.items[slot].user_action;
        assert_ne!(action, interrupted);
        for braid in [false, true] {
            if braid && code != 0x2710 {
                continue;
            }
            let name = match (code, braid) {
                (0x2710, true) => "braid",
                (0x2710, false) => "grapple",
                _ => "tether",
            };
            g.options.grapple = braid;
            // Restore the last valid request to isolate the obsolete
            // display from the move itself. No item task runs here.
            w.mission.items.items[slot].user_action = action;
            let stale = draw(&mut g, &assets, &w, &target, &format!("{name}-move-before"))?;
            w.mission.items.items[slot].user_action = interrupted;
            let moved = draw(&mut g, &assets, &w, &target, &format!("{name}-move-after"))?;
            let pixels = changed(&stale, &moved);
            assert!(pixels.into_iter().all(|n| n > 1), "{name} {pixels:?}");
            let task = w.mission.items.items.remove(slot);
            assert!(moved == draw(&mut g, &assets, &w, &target, "")?);
            w.mission.items.items.insert(slot, task);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_grapple_head() -> Result<()> {
    use glam::Vec3;
    use tenchu_kurenai::player::View;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = crate::kurenai::player_tests::hook::grappling_world(&assets, 60);
    w.story = None;
    w.mission.game.hidden = false;
    let p = w.player.actor.position;
    let head = w.item_models(p, p).find(|m| m.mounted).unwrap();
    assert!(w.mission.items.items[0].rope_points().is_empty());
    let center = head.matrix.w_axis.truncate();
    let mut g = graphics()?;
    g.options.hud = false;
    g.options.focal = 450.;
    g.options.camera = Some(View {
        eye: center + Vec3::new(16., -18., 40.),
        target: center,
        ..Default::default()
    });
    let target = g.gpu.capture_target([768, 576]);
    let original = draw(&mut g, &assets, &w, &target, "hook-original")?;
    g.options.grapple = true;
    let smooth = draw(&mut g, &assets, &w, &target, "hook-modern")?;
    let pixels = original
        .chunks_exact(4)
        .zip(smooth.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    assert!(pixels > 150, "curved hook changed {pixels} pixels");
    g.options.grapple = false;
    assert!(original == draw(&mut g, &assets, &w, &target, "")?);
    assert_eq!(w.item_models(p, p).find(|m| m.mounted), Some(head));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_character_detail() -> Result<()> {
    use glam::Vec3;
    use tenchu_kurenai::player::View;
    let (mut g, assets, w) = coop()?;
    let target = g.gpu.capture_target([1280, 480]);
    g.options.hud = false;
    let heroes = [&w.player, &w.partner.as_ref().unwrap().player];
    let hands = heroes.map(|p| p.model.bone_position(7));
    g.options.cinematic = heroes.map(|p| {
        let center = p.actor.position - Vec3::Y * 109.;
        let (x, z) = p.model.rotation.y.sin_cos();
        Some((
            View {
                eye: center + Vec3::new(-x, -0.15, -z) * 190.,
                target: center,
                ..Default::default()
            },
            450.,
        ))
    });
    let original = draw(&mut g, &assets, &w, &target, "bodies-original")?;
    let mut refined = None;
    for (name, detail) in [
        (
            "lighting",
            Detail {
                lighting: true,
                ..Default::default()
            },
        ),
        (
            "contours",
            Detail {
                contours: 1,
                ..Default::default()
            },
        ),
        (
            "round",
            Detail {
                contours: 2,
                ..Default::default()
            },
        ),
        (
            "refined",
            Detail {
                surfaces: 1,
                ..Default::default()
            },
        ),
        (
            "heroes",
            Detail {
                heroes: true,
                ..Default::default()
            },
        ),
        (
            "fine",
            Detail {
                surfaces: 2,
                ..Default::default()
            },
        ),
    ] {
        g.options.detail = detail;
        let pixels = draw(&mut g, &assets, &w, &target, &format!("bodies-{name}"))?;
        let mut changed = [0; 2];
        for (i, (a, b)) in pixels
            .chunks_exact(4)
            .zip(original.chunks_exact(4))
            .enumerate()
        {
            changed[(i % 1280) / 640] += usize::from(a != b);
        }
        assert!(changed.iter().all(|&n| n > 50), "{name} {changed:?}");
        if name == "refined" {
            refined = Some(pixels);
        } else if name == "fine" {
            assert!(refined.as_ref().unwrap() != &pixels);
        }
    }
    g.options.detail = Detail::default();
    assert!(original == draw(&mut g, &assets, &w, &target, "")?);
    assert_eq!(hands, heroes.map(|p| p.model.bone_position(7)));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_stow_split_views() -> Result<()> {
    use tenchu_kurenai::input::{Pad, Port, R3};
    let (mut g, assets, mut w) = coop()?;
    let target = g.gpu.capture_target([1024, 384]);
    g.options.hud = false;
    let mut p = Port::default();
    p.update(Pad {
        buttons: R3,
        ..Default::default()
    });
    w.mission.practice.actions.sheathing.controls.enabled = true;
    w.tick_coop([&p, &p], [Control::default(); 2], &mut || 7)?;
    let mut flags = [0; 2];
    for (i, hero) in [&w.player, &w.partner.as_ref().unwrap().player]
        .into_iter()
        .enumerate()
    {
        flags[i] = hero.model.parts;
        assert_eq!(
            w.mission.weapon_display(hero.actor.id),
            Some(!hero.weapons.primary.visible)
        );
    }
    let edited = draw(&mut g, &assets, &w, &target, "stow-switch")?;
    g.options.detail.heroes = true;
    let mut preset = crate::settings::Graphics::default();
    preset.set_preset(crate::settings::presets::MODERN_HIGH);
    g.options.motion = preset.motion;
    let refined = draw(&mut g, &assets, &w, &target, "stow-refined")?;
    assert!(refined != edited);
    w.mission.set_practice(Default::default());
    assert_eq!(
        flags,
        [
            w.player.model.parts,
            w.partner.as_ref().unwrap().player.model.parts
        ]
    );
    let sheathed = draw(&mut g, &assets, &w, &target, "stow-refined-original")?;
    g.options.detail = Detail::default();
    g.options.motion = Default::default();
    let normal = draw(&mut g, &assets, &w, &target, "stow-original")?;
    for (normal, edited) in [(normal, edited), (sheathed, refined)] {
        for side in 0..2 {
            let changed = normal
                .chunks_exact(4)
                .zip(edited.chunks_exact(4))
                .enumerate()
                .filter(|(i, (a, b))| i % 1024 / 512 == side && a != b)
                .count();
            assert!(changed > 15, "view {side} changed {changed} pixels");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_water_contacts() -> Result<()> {
    use glam::Vec3;
    use tenchu_kurenai::{
        input::{Pad, Port},
        particles::render::splashes,
        player::View,
    };

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = super::weather_tests::load(&assets, 0, Vec3::new(12637., -5000., -3637.))?;
    // Put both players in the same streaming room before looking at the spray.
    for _ in 0..9 {
        super::weather_tests::step(&mut w)?;
    }
    let nearby = w.floor_below(Vec3::new(12502., -5000., -3670.)).unwrap();
    w.edit_actor(0, tenchu_kurenai::world::ActorEdit::Move(nearby))?;
    let mut port = Port::default();
    for _ in 0..35 {
        port.update(Pad {
            left: [127, 254],
            ..Default::default()
        });
        w.tick_coop(
            [&Port::default(), &port],
            [Control::default(); 2],
            &mut || 4,
        )?;
        if splashes(&w).any(|(_, age, _)| age == 10) {
            break;
        }
    }
    // Running through BOH attribute 13 creates layers 38 and 41.
    // Only one modern burst should accompany the pair.
    let contacts = splashes(&w).collect::<Vec<_>>();
    assert_eq!(contacts.len(), 1);
    let (origin, age, layer) = contacts[0];
    assert_eq!((origin.y, age, layer), (-1580., 10, 38));
    let before = super::weather_tests::checkpoint(&w)?.bytes()?;
    let mut g = graphics()?;
    g.options.cinematic = [-1., 1.].map(|side| {
        Some((
            View {
                eye: origin + Vec3::new(side * 158., -90., 98.),
                target: origin,
                ..Default::default()
            },
            450.,
        ))
    });
    g.options.hud = false;
    let target = g.gpu.capture_target([1024, 384]);
    let original = draw(&mut g, &assets, &w, &target, "splashes-original")?;
    g.options.effects.splashes = true;
    let modern = draw(&mut g, &assets, &w, &target, "splashes-modern")?;
    let mut changed = [0; 2];
    for (i, (p, q)) in original
        .chunks_exact(4)
        .zip(modern.chunks_exact(4))
        .enumerate()
    {
        changed[(i % 1024) / 512] += usize::from(p[..3] != q[..3]);
    }
    assert!(
        changed.into_iter().all(|n| n > 60 && n < 512 * 384 / 4),
        "{changed:?}"
    );
    assert!(modern == draw(&mut g, &assets, &w, &target, "")?);
    g.options.effects.splashes = false;
    assert!(original == draw(&mut g, &assets, &w, &target, "")?);
    assert!(before == super::weather_tests::checkpoint(&w)?.bytes()?);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_contact_scatter() -> Result<()> {
    use crate::{
        settings::{Weather, WeatherMode},
        window::kurenai::tracks::Tracks,
    };
    use glam::Vec3;
    use tenchu_kurenai::{
        input::{CROSS, Pad, Port},
        player::View,
    };

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = super::weather_tests::load(&assets, 0, Vec3::new(2350., -5000., -8650.))?;
    w.mission.practice.stealth = true;
    let weather = [WeatherMode::Snow, WeatherMode::Rain].map(|mode| Weather {
        mode,
        wind: 0,
        amount: 200,
        snow: 100,
        puddles: 100,
        wetness: 100,
        pooling: 200,
        footprints: false,
        ..Default::default()
    });
    let mut tracks = [Tracks::default(), Tracks::default()];
    let mut port = Port::default();
    for field in 0..560 {
        port.update(Pad {
            buttons: if field == 465 { CROSS } else { 0 },
            ..Default::default()
        });
        w.tick_coop(
            [&Port::default(), &port],
            [Control::default(); 2],
            &mut || 4,
        )?;
        for (track, s) in tracks.iter_mut().zip(&weather) {
            track.advance(&w, s, true);
        }
        if tracks[0]
            .steps()
            .any(|(p, age)| p.owner == 1 && p.strength > 2. && age == 10)
        {
            break;
        }
    }
    let before = super::weather_tests::checkpoint(&w)?.bytes()?;
    let mut g = graphics()?;
    g.options.hud = false;
    let target = g.gpu.capture_target([1024, 384]);
    for ((track, s), name) in tracks.iter().zip(weather).zip(["snow", "puddle"]) {
        assert!(track.empty());
        let (step, age) = track
            .steps()
            .find(|(p, age)| p.owner == 1 && p.strength > 2. && *age == 10)
            .unwrap_or_else(|| {
                panic!(
                    "{name} {:?}",
                    track
                        .steps()
                        .map(|(p, age)| (p.owner, p.position, p.strength, age))
                        .collect::<Vec<_>>()
                )
            });
        assert_eq!(age, 10);
        assert_eq!(step.snow, s.mode.snow());
        g.options.weather = s;
        g.options.cinematic = [-1., 1.].map(|side| {
            Some((
                View {
                    eye: step.position + Vec3::new(side * 92., -128., -120.),
                    target: step.position,
                    ..Default::default()
                },
                450.,
            ))
        });
        g.options.effects.scatter = false;
        let plain = draw_tracks(
            &mut g,
            &assets,
            &w,
            &target,
            &format!("{name}-plain"),
            Some(track),
        )?;
        g.options.effects.scatter = true;
        let kicked = draw_tracks(
            &mut g,
            &assets,
            &w,
            &target,
            &format!("{name}-scatter"),
            Some(track),
        )?;
        let mut changed = [0; 2];
        for (i, (p, q)) in plain
            .chunks_exact(4)
            .zip(kicked.chunks_exact(4))
            .enumerate()
        {
            changed[(i % 1024) / 512] += usize::from(p[..3] != q[..3]);
        }
        assert!(
            changed.into_iter().all(|n| n > 20 && n < 20_000),
            "{name} {changed:?}"
        );
        assert!(plain == draw(&mut g, &assets, &w, &target, "")?);
        let recovered = serde_json::from_str(&serde_json::to_string(track).unwrap()).unwrap();
        assert!(kicked == draw_tracks(&mut g, &assets, &w, &target, "", Some(&recovered))?);
    }
    assert!(before == super::weather_tests::checkpoint(&w)?.bytes()?);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_magic_during_hook_aim() -> Result<()> {
    use crate::kurenai::coop_tests::flashes::disguise_and_hook;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1024, 384]);
    for owner in [0, 1] {
        let w = disguise_and_hook(owner)?;
        for (blur, suffix) in [(true, ""), (false, "-sharp")] {
            g.options.stage_blur = blur;
            let name = format!("disguise-{owner}{suffix}");
            let rgba = draw(&mut g, &assets, &w, &target, &name)?;
            let mut white = [0usize; 2];
            for (i, px) in rgba.chunks_exact(4).enumerate() {
                white[i / 512 % 2] += usize::from(px[..3] == [255; 3]);
            }
            assert_eq!(white[owner], 512 * 384);
            assert!(white[1 - owner] < 512 * 384 / 2, "{white:?}");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_bloody_footprints() -> Result<()> {
    use crate::kurenai::coop_tests::{fallen_guard, position_for_carry};
    use glam::Vec3;
    use tenchu_kurenai::{
        input::{CIRCLE, Pad, Port, R1},
        player::View,
    };

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    g.options.blood.retain_original = true;
    g.options.blood.footprints = true;
    g.options.blood.smears = true;
    g.options.hud = false;
    let target = g.gpu.capture_target([1024, 384]);
    let (mut w, slot) = fallen_guard(false);
    g.options.blood.kurenai_player_pools = false;
    let mut tracks = super::super::tracks::Tracks::default();
    let update = |w: &mut World, port: &Port| {
        w.tick_coop([&Port::default(), port], [Control::default(); 2], &mut || 7)
    };
    let mut port = Port::default();
    for _ in 0..100 {
        update(&mut w, &port)?;
    }
    tracks.stains.advance(&w, &g.options.blood);
    assert!(
        tracks
            .stains
            .visible(&g.options.blood)
            .any(|(p, _)| p.pool && !p.player_pool)
    );
    position_for_carry(&mut w, slot, 1);
    for tick in 0..170 {
        port.update(Pad {
            buttons: CIRCLE | R1,
            left: if tick < 65 { [127; 2] } else { [127, 0] },
            ..Default::default()
        });
        update(&mut w, &port)?;
        tracks.stains.advance(&w, &g.options.blood);
        if tick == 0 {
            assert_eq!(tracks.stains.prints(&g.options.blood).count(), 0);
            tracks = serde_json::from_str(&serde_json::to_string(&tracks).unwrap()).unwrap();
        }
        if tick == 1 || tick == 88 {
            // The torso slides once. The first foot command after
            // lifting the body won't arrive until field 90.
            assert_eq!(tracks.stains.prints(&g.options.blood).count(), 1);
            tracks = serde_json::from_str(&serde_json::to_string(&tracks).unwrap()).unwrap();
        }
    }
    // The stationary player would otherwise cover the first mark.
    let clear = w.partner.as_ref().unwrap().player.actor.position + Vec3::Z * 40.;
    w.edit_actor(0, tenchu_kurenai::world::ActorEdit::Move(clear))?;
    let (step, smear, alpha) = tracks.stains.prints(&g.options.blood).next().unwrap();
    assert_eq!((step.strength, smear, alpha), (8, None, 1.));
    assert!(
        step.position
            .distance(w.partner.as_ref().unwrap().player.actor.position)
            > 100.
    );
    let before = super::weather_tests::checkpoint(&w)?.bytes()?;
    let restored = serde_json::from_str(&serde_json::to_string(&tracks).unwrap()).unwrap();
    let binary = postcard::to_allocvec(&tracks).unwrap();
    let replay = postcard::from_bytes(&binary).unwrap();
    g.options.blood.footprints = false;
    let (body, length, alpha) = tracks.stains.prints(&g.options.blood).next().unwrap();
    // Once lifted, the body must leave no trail at the carrier's feet.
    assert_eq!(tracks.stains.prints(&g.options.blood).count(), 1);
    assert_eq!((body.strength, alpha), (8, 1.));
    assert!((24.0..26.0).contains(&length.unwrap()));
    assert!(
        body.position
            .distance(w.roster.get(slot).unwrap().unit.actor.position)
            > 150.
    );
    for (smear, point, limit, label, plain_label) in [
        (true, body.position, 24_000, "body-smear", "body-clean"),
        (false, step.position, 4096, "blood-steps", "blood-no-steps"),
    ] {
        g.options.cinematic = [-1., 1.].map(|side| {
            Some((
                View {
                    eye: point + Vec3::new(side * 30., -155., -15.),
                    target: point,
                    ..Default::default()
                },
                450.,
            ))
        });
        g.options.blood.footprints = false;
        g.options.blood.smears = false;
        let plain = draw_tracks(&mut g, &assets, &w, &target, plain_label, Some(&tracks))?;
        g.options.blood.footprints = !smear;
        g.options.blood.smears = smear;
        let ink = draw_tracks(&mut g, &assets, &w, &target, label, Some(&tracks))?;
        let mut changed = [0; 2];
        for (i, (p, q)) in ink.chunks_exact(4).zip(plain.chunks_exact(4)).enumerate() {
            changed[(i % 1024) / 512] += usize::from(p != q);
        }
        assert!(
            changed.into_iter().all(|n| (50..limit).contains(&n)),
            "{label} {changed:?}"
        );
        assert!(ink == draw_tracks(&mut g, &assets, &w, &target, "", Some(&restored))?);
        assert!(ink == draw_tracks(&mut g, &assets, &w, &target, "", Some(&replay))?);
    }
    assert!(before == super::weather_tests::checkpoint(&w)?.bytes()?);
    g.options.blood.marks = 1;
    assert_eq!(tracks.stains.visible(&g.options.blood).count(), 0);
    assert_eq!(tracks.stains.prints(&g.options.blood).count(), 1);
    tracks.stains.clear();
    assert_eq!(tracks.stains.prints(&g.options.blood).count(), 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_wound_spray() -> Result<()> {
    use crate::{settings::BloodStyle, window::kurenai::tracks::Tracks};
    use glam::Vec3;
    use tenchu_kurenai::{particles::render::blood_contacts, player::View};

    let (mut g, assets, mut w) = coop()?;
    let c = &mut w.partner.as_mut().unwrap().player.actor;
    c.life = 0.;
    c.change_action(0x20);
    g.options.hud = false;
    g.options.blood.drips = BloodStyle::Modern;
    g.options.blood.spurts = 200;
    g.options.blood.death_gush = 150;
    g.options.blood.gush_style = BloodStyle::Modern;
    let target = g.gpu.capture_target([1024, 384]);
    let mut tracks = Tracks::default();
    let mut replay = Tracks::default();
    let mut triggers = [0; 2];
    let mut center = Vec3::ZERO;
    for t in 0..152 {
        w.tick_coop(
            [&Default::default(), &Default::default()],
            [Control::default(); 2],
            &mut || 7,
        )?;
        for (owner, origin, yaw) in blood_contacts(&w) {
            assert_eq!(owner, 1);
            triggers[usize::from(yaw.is_none())] += 1;
            center = origin;
        }
        tracks
            .spray
            .advance(&w, &g.options.blood, &Default::default());
        if t == 4 {
            assert!(!tracks.spray.empty());
            replay = serde_json::from_str(&serde_json::to_string(&tracks).unwrap()).unwrap();
        } else if t > 4 {
            replay
                .spray
                .advance(&w, &g.options.blood, &Default::default());
        }
        if !matches!(t, 9 | 143) {
            continue;
        }
        let before = super::weather_tests::checkpoint(&w)?.bytes()?;
        let bytes = postcard::to_allocvec(&tracks).unwrap();
        assert_eq!(bytes, postcard::to_allocvec(&replay).unwrap());
        let restored = postcard::from_bytes(&bytes).unwrap();
        tracks
            .spray
            .advance(&w, &g.options.blood, &Default::default());
        assert_eq!(bytes, postcard::to_allocvec(&tracks).unwrap());
        let death = t > 100;
        let point = center - Vec3::Y * if death { 40. } else { 0. };
        g.options.cinematic = [-1., 1.].map(|side| {
            Some((
                View {
                    eye: point + Vec3::new(side * 135., -80., 85.),
                    target: point,
                    ..Default::default()
                },
                450.,
            ))
        });
        let plain = draw(
            &mut g,
            &assets,
            &w,
            &target,
            if death { "gush-off" } else { "drips-off" },
        )?;
        let on = draw_tracks(
            &mut g,
            &assets,
            &w,
            &target,
            if death { "gush" } else { "drips" },
            Some(&tracks),
        )?;
        let mut changed = [0; 2];
        for (i, (p, q)) in on.chunks_exact(4).zip(plain.chunks_exact(4)).enumerate() {
            changed[i / 512 % 2] += usize::from(p != q);
        }
        assert!(
            changed.into_iter().all(|n| n > 5),
            "field {t}, pixels {changed:?}"
        );
        assert!(on == draw_tracks(&mut g, &assets, &w, &target, "", Some(&restored))?);
        assert!(before == super::weather_tests::checkpoint(&w)?.bytes()?);
    }
    assert_eq!(triggers, [1, 1]);
    w.mission.particles.kill_practice_blood();
    tracks
        .spray
        .advance(&w, &g.options.blood, &Default::default());
    assert!(tracks.spray.empty());
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_player_models() -> Result<()> {
    use super::super::wardrobe::{PLAYERS, Wardrobe};
    use crate::settings::Settings;
    let (mut g, assets, mut w) = coop()?;
    let target = g.gpu.capture_target([1280, 480]);
    g.options.hud = false;
    let mut costumes = Wardrobe::default();
    let mut settings = Settings::default();
    let random = w.mission.random;
    let original = draw(&mut g, &assets, &w, &target, "looks-equipped")?;
    let ayame = w.data.definition.hero as usize;
    assert_eq!(w.data.definition.hero, Hero::Ayame);
    for (rin_model, ayame_model) in [(1, 6), (2, 7), (5, 0), (8, 2), (9, 1)] {
        settings.kurenai_bodies = [Some(rin_model), Some(ayame_model)];
        costumes.fit(&assets, &w, &settings)?;
        g.poses.dress(&costumes, 1.);
        for (i, actor) in PLAYERS.into_iter().enumerate() {
            let hero = if i == 0 { ayame } else { 1 - ayame };
            assert_eq!(
                g.poses.replacement(actor).map(|s| s.resource),
                settings.kurenai_bodies[hero]
            );
            let model = if i == 0 {
                &w.player.model
            } else {
                &w.partner.as_ref().unwrap().player.model
            };
            assert_eq!(
                g.poses.model(actor).unwrap().bone_position(7),
                model.bone_position(7)
            );
        }
        let image = draw(
            &mut g,
            &assets,
            &w,
            &target,
            &format!("looks-{rin_model}-{ayame_model}"),
        )?;
        assert!(
            changed(&original, &image)
                .into_iter()
                .all(|count| count > 800)
        );
        costumes.fit(&assets, &w, &settings)?;
        g.poses.dress(&costumes, 1.);
        assert!(draw(&mut g, &assets, &w, &target, "")? == image);
        if rin_model == 5 {
            check_views(&mut g, &assets, &w, &Default::default(), &image)?;
        }
    }
    assert_eq!(random, w.mission.random);
    settings.retro = true;
    costumes.fit(&assets, &w, &settings.rendering())?;
    g.poses.dress(&costumes, 1.);
    assert!(draw(&mut g, &assets, &w, &target, "")? == original);
    settings.retro = false;
    w.player.actor.model_resource = 26;
    costumes.fit(&assets, &w, &settings)?;
    g.poses.dress(&costumes, 1.);
    assert!(g.poses.replacement(PLAYERS[0]).is_none());
    assert!(g.poses.replacement(PLAYERS[1]).is_some());
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and graphics adapter"]
fn kurenai_disc_partner_map_views() -> Result<()> {
    use tenchu_kurenai::{
        input::{Pad, Port, SELECT},
        world::ActorEdit,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut w = save
        .loadout(Hero::Ayame)
        .load_world(&assets, 0, Mission::new(0, 1), &save)?;
    w.enable_coop(&assets, 0)?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    let mut p = Port::default();
    for field in 0..90 {
        if field == 40 {
            w.edit_actor(1, ActorEdit::Move(glam::Vec3::new(8200., -1401., -6750.)))?;
        }
        p.update(Pad {
            buttons: if field == 50 { SELECT } else { 0 },
            ..Default::default()
        });
        w.tick_coop([&p; 2], [Control::default(); 2], &mut || 7)?;
    }
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    g.options.partner_marker = false;
    let solo = draw(&mut g, &assets, &w, &target, "map-off")?;
    g.options.partner_marker = true;
    let split = draw(&mut g, &assets, &w, &target, "map-on")?;
    let counts = changed(&solo, &split);
    assert!(counts.iter().all(|n| (30..600).contains(n)), "{counts:?}");
    check_views(&mut g, &assets, &w, &Default::default(), &split)?;
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_partner_room_lighting() -> Result<()> {
    use crate::kurenai::coop_tests::lamps::enter;
    let p = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(p.as_ref())?)?;
    let mut g = graphics()?;
    let t = g.gpu.capture_target([1280, 480]);
    for ep in [9, 7, 11, 16] {
        let mut w = enter(ep, 1)?;
        for _ in 0..28 {
            w.tick_coop([&Default::default(); 2], Default::default(), &mut || 7)?;
        }
        // This isolated state has no opening director to clear the curtain.
        w.mission.game.hidden = false;
        w.mission.game.fade.alpha = 0.;
        let record = super::weather_tests::checkpoint(&w)?;
        let _ = draw(&mut g, &assets, &w, &t, "")?;
        let lit = draw(&mut g, &assets, &w, &t, &format!("room-lamps-{ep}"))?;
        check_views(&mut g, &assets, &w, &Default::default(), &lit)?;
        // Keep effect lights (notably the fire on EP11's actor) and
        // suppress only this model's second-room slots.
        let model = &mut w.partner.as_mut().unwrap().player.model;
        let suppress = |s| if s >= 129 { 0 } else { s };
        model.nearest_lights = model.nearest_lights.map(suppress);
        model.weapon_lights = model.weapon_lights.map(suppress);
        let dark = draw(&mut g, &assets, &w, &t, "")?;
        let [lead, partner] = changed(&lit, &dark);
        assert_eq!(lead, 0, "EP{ep}");
        assert!(partner > 1000, "EP{ep} lit {partner} pixels");
        w.restore(record.decode()?)?;
        assert!(lit == draw(&mut g, &assets, &w, &t, "")?);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_room_visibility() -> Result<()> {
    use crate::kurenai::coop_tests::areas::leave_guard_room;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    for moved in 0..2 {
        let mut w = leave_guard_room(true, moved)?;
        for _ in 0..15 {
            w.tick_coop([&Default::default(); 2], Default::default(), &mut || 7)?;
        }
        // The isolated state has no opening director to clear the curtain.
        w.mission.game.hidden = false;
        w.mission.game.fade.alpha = 0.;
        let state = super::weather_tests::checkpoint(&w)?;
        let _ = draw(&mut g, &assets, &w, &target, "")?;
        let scene = draw(
            &mut g,
            &assets,
            &w,
            &target,
            &format!("inactive-14-18-{moved}-after"),
        )?;
        check_views(&mut g, &assets, &w, &Default::default(), &scene)?;

        // Re-submit the last pose to distinguish the inactive-room gate
        // from occlusion by the foreground or a model beyond the frustum.
        let unit = &mut w.roster.get_mut(18).unwrap().unit;
        assert_ne!(unit.actor.flags & 0x4000, 0);
        unit.actor.flags &= !0x4000;
        let stale = draw(&mut g, &assets, &w, &target, "")?;
        let diff = changed(&scene, &stale);
        assert!(diff[moved] > 3000, "{diff:?}");
        assert_eq!(diff[1 - moved], 0);
        w.restore(state.decode()?)?;
        assert!(scene == draw(&mut g, &assets, &w, &target, "")?);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_room_split_views() -> Result<()> {
    use crate::kurenai::coop_tests::areas::split_guard_room;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    for moved in 0..2 {
        let mut w = split_guard_room(moved)?;
        for _ in 0..15 {
            w.tick_coop([&Default::default(); 2], Default::default(), &mut || 7)?;
        }
        w.mission.game.hidden = false;
        w.mission.game.fade.alpha = 0.;
        let state = super::weather_tests::checkpoint(&w)?;
        let _ = draw(&mut g, &assets, &w, &target, "")?;
        let scene = draw(
            &mut g,
            &assets,
            &w,
            &target,
            &format!("active-14-18-{moved}-after"),
        )?;
        check_views(&mut g, &assets, &w, &Default::default(), &scene)?;
        w.roster.get_mut(18).unwrap().state.sleep = true;
        let hidden = draw(&mut g, &assets, &w, &target, "")?;
        let diff = changed(&scene, &hidden);
        assert_eq!(diff[moved], 0);
        assert!(diff[1 - moved] > 1000, "{diff:?}");
        w.restore(state.decode()?)?;
        assert!(scene == draw(&mut g, &assets, &w, &target, "")?);
    }
    Ok(())
}

type RoomPair = (&'static str, u8, [f32; 3], [f32; 3], f32, bool);

pub(super) const ROOM_PAIRS: [RoomPair; 6] = [
    // The stage camera can see an actor floating over a gap where
    // their room's walls and ground are absent. Both feet are on
    // the actual floor in the player's own room.
    (
        "castle",
        15,
        [5900., -1899., -15380.],
        [6020., -1900., -14420.],
        0.08,
        false,
    ),
    (
        "alley",
        3,
        [12620., -1300., -11300.],
        [11420., -1300., -11420.],
        0.27,
        false,
    ),
    (
        "yard",
        11,
        [3500., -500., -7340.],
        [3260., -100., -8300.],
        0.27,
        false,
    ),
    // The same pair of area numbers in EP15 meets over a shared
    // floor. EP0 shares whole models despite separate object masks.
    (
        "passage",
        15,
        [7820., -1900., -14780.],
        [7700., -1899., -14900.],
        0.27,
        true,
    ),
    (
        "seam",
        0,
        [5780., -1400., -11780.],
        [5900., -1400., -11660.],
        0.27,
        true,
    ),
    (
        "door",
        9,
        [1120., -2000., -1240.],
        [1120., -2000., -1480.],
        0.25,
        true,
    ),
];

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_partner_room_occlusion() -> Result<()> {
    use crate::kurenai::coop_tests::areas::standing_pair;
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    for (name, ep, p, q, angle, open) in ROOM_PAIRS {
        for index in 0..2 {
            let mut points = [p, q].map(Vec3::from);
            points.swap(0, index);
            let mut w = standing_pair(ep, points, angle)?;
            if name == "door" {
                assert_ne!(w.stage.groups[1].flags & 0x10, 0);
            } else {
                assert!(!w.stage.object_visible(p, q) && !w.stage.object_visible(q, p));
            }
            let state = super::weather_tests::checkpoint(&w)?;
            let _ = draw(&mut g, &assets, &w, &target, "")?;
            let scene = draw(
                &mut g,
                &assets,
                &w,
                &target,
                &format!("partner-{name}-{index}"),
            )?;
            check_views(&mut g, &assets, &w, &Default::default(), &scene)?;
            let remove = |w: &mut World| {
                let remote = if index == 1 {
                    &mut w.player
                } else {
                    &mut w.partner.as_mut().unwrap().player
                };
                remote.model.skipped_request = true;
                remote.model.render_flags |= 0x3000;
            };
            remove(&mut w);
            let hidden = draw(&mut g, &assets, &w, &target, "")?;
            let diff = changed(&scene, &hidden);
            if open {
                assert!(diff[index] > 500, "{name} {index} {diff:?}");
            } else {
                assert_eq!(diff[index], 0, "{name} {index} {diff:?}");
                assert!(diff[1 - index] > 500, "{name} {index} {diff:?}");
            }
            w.restore(state.decode()?)?;
            assert!(scene == draw(&mut g, &assets, &w, &target, "")?);
            if name == "castle" && index == 0 {
                g.options.camera = Some(w.partner.as_ref().unwrap().camera.view());
                g.options.focal = 450.;
                g.options.all_areas = true;
                let full = draw(&mut g, &assets, &w, &target, "partner-all-areas")?;
                remove(&mut w);
                let hidden = draw(&mut g, &assets, &w, &target, "")?;
                assert!(changed(&full, &hidden)[0] > 500);
                g.options.camera = None;
                g.options.all_areas = false;
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_route_maps() -> Result<()> {
    use crate::kurenai::coop_tests::maps::route_map;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    for episode in [10, 3] {
        for coop in [true, false] {
            let mut w = route_map(episode, coop)?;
            let target = g.gpu.capture_target([if coop { 1280 } else { 640 }, 480]);
            let name = format!(
                "mission-map-{episode}-{}",
                if coop { "pair" } else { "solo" }
            );
            let scene = draw(&mut g, &assets, &w, &target, &name)?;
            if coop {
                check_views(&mut g, &assets, &w, &Default::default(), &scene)?;
            }
            assert!(scene == draw(&mut g, &assets, &w, &target, "")?);
            w.mission.game.judgment = if episode == 3 { 1 } else { 2 };
            let other = draw(&mut g, &assets, &w, &target, "")?;
            if coop {
                let counts = changed(&scene, &other);
                assert!(
                    counts.into_iter().all(|n| n > 20),
                    "EP{episode}: {counts:?}"
                );
            } else {
                assert!(scene != other);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and a graphics adapter"]
fn kurenai_disc_paused_guard_range() -> Result<()> {
    use tenchu_kurenai::player::View;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut w = save.loadout(Hero::for_episode(8).unwrap()).load_world(
        &assets,
        0,
        Mission::new(8, 1),
        &save,
    )?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    for _ in 0..35 {
        w.tick(&Default::default(), Default::default(), &mut || 7)?;
    }
    // The isolated mission has no director to uncover the opening scene.
    w.mission.game.hidden = false;
    w.mission.game.fade.alpha = 0.;
    let guard = w.roster.get(6).unwrap();
    let id = guard.unit.actor.id;
    let pos = guard.unit.actor.position;
    assert!((3500.0..4000.).contains(&guard.state.player_distance));
    assert!(!guard.unit.model.skipped_request);
    w.mission.game.paused = true;
    w.tick(&Default::default(), Default::default(), &mut || 7)?;
    assert!(w.mission.combat.target(Some(id)).is_some());
    let guard = w.roster.get(6).unwrap();
    assert!(guard.unit.model.skipped_request);
    assert_eq!(guard.unit.actor.position, pos);

    let mut g = graphics()?;
    let target = g.gpu.capture_target([640, 480]);
    g.options.focal = 400.;
    g.options.all_areas = true;
    g.options.camera = Some(View {
        eye: pos + glam::Vec3::new(0., -125., 310.),
        target: pos - glam::Vec3::Y * 80.,
        ..Default::default()
    });
    let paused = super::weather_tests::checkpoint(&w)?;
    let empty = draw(&mut g, &assets, &w, &target, "paused-range-8-6")?;
    // Re-submit the frozen pose in the same free camera.
    w.roster.get_mut(6).unwrap().unit.model.skipped_request = false;
    let stale = draw(&mut g, &assets, &w, &target, "paused-range-8-6-stale")?;
    let pixels = empty
        .chunks_exact(4)
        .zip(stale.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    assert!(pixels > 1000, "{pixels} changed pixels");
    w.restore(paused.decode()?)?;
    assert!(empty == draw(&mut g, &assets, &w, &target, "")?);
    w.mission.game.paused = false;
    w.tick(&Default::default(), Default::default(), &mut || 7)?;
    assert!(!w.roster.get(6).unwrap().unit.model.skipped_request);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_stealth_letterbox() -> Result<()> {
    use glam::Vec3;
    use tenchu_kurenai::input::{Pad, Port, SQUARE};

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = super::weather_tests::load(&assets, 0, Vec3::new(2350., -5000., -8650.))?;
    for _ in 0..12 {
        super::weather_tests::step(&mut w)?;
    }
    let (place, _, _) = crate::kurenai::coop_tests::active_guard(&w);
    w.mission.master.precaution = 1;
    w.player.actor.rotation.y = 0.;
    w.player.model.set_direction(w.player.actor.rotation);
    w.spawn_actor(place, w.player.actor.position - Vec3::Z * 60., 0, &mut || 7)?;
    let mut port = Port::default();
    port.update(Pad {
        buttons: SQUARE,
        ..Default::default()
    });
    w.tick_coop(
        [&port, &Port::default()],
        [Control::default(); 2],
        &mut || 7,
    )?;
    assert!(w.mission.stealth.event.is_some());
    for _ in 0..12 {
        super::weather_tests::step(&mut w)?;
    }
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    let seed = w.mission.random;
    g.options.hud = false;
    let bars = draw(&mut g, &assets, &w, &target, "stealth-bars")?;
    g.options.hud = true;
    let hud = draw(&mut g, &assets, &w, &target, "stealth-hud")?;
    assert_ne!(w.mission.stealth.blur(), 0);
    g.options.stealth_blur = false;
    let sharp = draw(&mut g, &assets, &w, &target, "stealth-sharp")?;
    assert!(changed(&hud, &sharp)[0] > 1000);
    g.options.stealth_blur = true;
    g.options.curtains = false;
    let open = draw(&mut g, &assets, &w, &target, "stealth-open")?;
    let lower = 400 * 1280 * 4;
    assert!(changed(&bars[lower..], &hud[lower..])[0] > 1000);
    assert!(changed(&hud, &open)[0] > 1000);
    assert_eq!(changed(&hud, &open)[1], 0);
    g.options.widescreen = true;
    g.options.curtains = true;
    g.options.network_view = Some(0);
    let wide = g.gpu.capture_target([960, 540]);
    let wide_hud = draw(&mut g, &assets, &w, &wide, "stealth-wide")?;
    assert!(
        wide_hud[..960 * 4 * 10]
            .chunks_exact(4)
            .all(|p| p == [0, 0, 0, 255])
    );
    assert_eq!(w.mission.random, seed);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_stage_blur() -> Result<()> {
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = super::weather_tests::load(&assets, 0, Vec3::new(2350., -5000., -8650.))?;
    for _ in 0..161 {
        super::weather_tests::step(&mut w)?;
    }
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    let seed = w.mission.random;
    g.options.fog = None;
    let blurred = draw(&mut g, &assets, &w, &target, "stage-blurred")?;
    g.options.stage_blur = false;
    let sharp = draw(&mut g, &assets, &w, &target, "stage-sharp")?;
    assert!(changed(&blurred, &sharp).iter().all(|&n| n > 1000));
    // Compare the switch against a stage that requests no defocus.
    g.options.stage_blur = true;
    for f in [
        &mut w.display.fog.current,
        &mut w.partner.as_mut().unwrap().fog.current,
    ] {
        f.far_defocus = 0.;
        f.near_defocus = 0.;
    }
    assert!(sharp == draw(&mut g, &assets, &w, &target, "")?);
    assert_eq!(w.mission.random, seed);

    // Separate temporal blur from defocus. Removing textures for the
    // next field makes the previous image easy to distinguish.
    super::weather_tests::step(&mut w)?;
    g.options.textures = false;
    let filter = assets.environment(&assets.stage(11)?)?.fog_color(0);
    for f in [
        &mut w.display.fog.current,
        &mut w.partner.as_mut().unwrap().fog.current,
    ] {
        f.far_defocus = 0.;
        f.near_defocus = 0.;
        f.effects = filter.effects;
        f.blur = filter.blur;
    }
    let trail = draw(&mut g, &assets, &w, &target, "")?;
    g.options.stage_blur = false;
    let clear = draw(&mut g, &assets, &w, &target, "")?;
    assert!(changed(&trail, &clear).iter().all(|&n| n > 1000));
    // Without a prior field the stage still applies its color tint.
    let mut first = graphics()?;
    first.options = g.options;
    first.options.stage_blur = true;
    let target = first.gpu.capture_target([1280, 480]);
    assert!(clear == draw(&mut first, &assets, &w, &target, "")?);
    Ok(())
}

#[test]
#[ignore = "requires Kurenai, Gaisen, T2 JP, RFD and a graphics adapter"]
fn kurenai_disc_connected_outfits() -> Result<()> {
    use super::super::wardrobe::{PLAYERS, Wardrobe};
    use crate::settings::Settings;
    let (mut g, assets, w) = coop()?;
    let target = g.gpu.capture_target([1280, 480]);
    g.options.hud = false;
    let mut wardrobe = Wardrobe::default();
    let random = w.mission.random;
    let original = draw(&mut g, &assets, &w, &target, "connected-original")?;
    for (i, models) in [
        ["disc:0", "tenchu2-jp:tatumaru"],
        ["pack:rfd/pl00", "pack:rfd/pl01"],
    ]
    .into_iter()
    .enumerate()
    {
        let settings = Settings {
            kurenai_imported_bodies: models.map(String::from),
            ..Default::default()
        };
        wardrobe.fit(&assets, &w, &settings)?;
        g.poses.dress(&wardrobe, 1.);
        for actor in PLAYERS {
            assert!(g.poses.replacement(actor).unwrap().resource >= 0x8000);
        }
        let image = draw(&mut g, &assets, &w, &target, &format!("connected-{i}"))?;
        assert!(
            changed(&original, &image)
                .into_iter()
                .all(|count| count > 800)
        );
        assert_eq!(random, w.mission.random);
    }
    let unavailable = Settings {
        kurenai_imported_bodies: ["disc:missing".into(), String::new()],
        ..Default::default()
    };
    wardrobe.fit(&assets, &w, &unavailable)?;
    assert!(wardrobe.heroes.iter().all(Option::is_none));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_brazier_frames() -> Result<()> {
    use glam::Vec3;
    use tenchu_kurenai::player::View;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();

    let mut g = graphics()?;
    let target = g.gpu.capture_target([640, 480]);

    let mut world = save
        .loadout(Hero::Ayame)
        .load_world(&assets, 0, Mission::new(13, 1), &save)?;
    world.story = None;
    world.mission.game.cutscene_status = 0;
    world.mission.game.cutscene_mode = 0;
    world.mission.game.hidden = false;
    for _ in 0..16 {
        world.tick(&Default::default(), Default::default(), &mut || 7)?;
    }
    world.mission.game.flags = 0;
    world.mission.enemy_control = 1;
    world.player.actor.rotation.y = std::f32::consts::FRAC_PI_2;
    world.edit_actor(
        0,
        tenchu_kurenai::world::ActorEdit::Move(Vec3::new(1544., -2100., -2850.)),
    )?;
    g.options.hud = false;
    // The two braziers at the foot of the steps beside the stream.
    let at = Vec3::new(1800., -2208., -3103.);
    let view = View {
        eye: at + Vec3::new(-210., -50., -68.),
        target: at - Vec3::Y * 25.,
        ..Default::default()
    };
    g.options.cinematic[0] = Some((view, 360.));
    for t in 0..=154 {
        world.tick(&Default::default(), Default::default(), &mut || 7)?;
        if !matches!(t, 42 | 112 | 154) {
            continue;
        }
        world.mission.game.fade.alpha = 0.;
        let seed = world.mission.random;
        let mut cells = 0;
        use tenchu_kurenai::particles::render::{self, Blend, Primitive, Texture};
        render::draw(
            &world,
            tenchu_kurenai::projection::Projection::player(view, 360.),
            world.player.actor.position,
            |texture, blend, shape| {
                if let (Texture::Page(5), Blend::Add, Primitive::Quad(q)) = (texture, blend, shape)
                    && q[0].uv[1] == 0.5
                    && q[0].uv[0] < 128.
                {
                    let u = q[0].uv[0];
                    assert_eq!(u % 32., 0.5);
                    assert_eq!(q[3].uv, [u + 31., 31.5]);
                    cells += 1;
                }
            },
        );
        assert!(cells >= 8);
        let original = draw(
            &mut g,
            &assets,
            &world,
            &target,
            &format!("torch-{t}-original"),
        )?;
        g.options.compact_flames = true;
        let compact = draw(
            &mut g,
            &assets,
            &world,
            &target,
            &format!("torch-{t}-compact"),
        )?;
        g.options.compact_flames = false;
        if t == 154 {
            assert!(original != compact);
            assert!(original == draw(&mut g, &assets, &world, &target, "")?);
        }
        assert_eq!(world.mission.random, seed);
    }
    Ok(())
}
