use super::*;
use crate::{
    capture,
    settings::{
        Settings,
        menu::{Item, Page as MenuPage, rows_for},
        presets,
        runtime::Runtime,
    },
};
use glam::Vec3;
use tenchu_assets::pixels::Image;

#[test]
fn kurenai_filter_presets_and_retro() {
    let mut settings = Settings::default();
    let displayed = |runtime, settings: &Settings| {
        rows_for(
            runtime,
            MenuPage::Graphics,
            settings,
            &Default::default(),
            false,
        )
        .into_iter()
        .find(|row| row.item == Item::Filtering)
        .unwrap()
        .value
    };
    assert_eq!(displayed(Runtime::Darkness, &settings), "Xbox");
    assert_eq!(displayed(Runtime::Gaisen, &settings), "Nearest");
    for label in [
        "PS2",
        "Bilinear",
        "Trilinear",
        "2x aniso",
        "4x aniso",
        "8x aniso",
        "16x aniso",
    ] {
        assert_eq!(displayed(Runtime::Kurenai, &settings), label);
        assert!(Item::Filtering.change_setting(&mut settings, 1));
    }
    assert_eq!(settings.graphics.filtering(), 0);
    assert!(Runtime::Kurenai.unavailable(Item::Magnification).is_none());
    assert!(Item::Magnification.change_setting(&mut settings, 2));
    assert_eq!(settings.graphics.magnification, 2);
    for (index, label, samples) in [
        (presets::MODERN_HIGH, "8x aniso", 2),
        (presets::MODERN_ULTRA, "16x aniso", 4),
    ] {
        settings.set_visual_preset(index);
        assert_eq!(displayed(Runtime::Kurenai, &settings), label);
        assert_eq!(settings.graphics.magnification, 1);
        assert_eq!(settings.graphics.samples, samples);
        assert!(Runtime::Kurenai.unavailable(Item::Antialiasing).is_none());
        settings.retro = true;
        assert_eq!(displayed(Runtime::Kurenai, &settings.rendering()), "PS2");
        assert_eq!(settings.rendering().graphics.magnification, 0);
        assert_eq!(settings.rendering().graphics.samples, 1);
        assert_eq!(displayed(Runtime::Kurenai, &settings), label);
    }
    settings.set_visual_preset(0);
    assert_eq!(settings.graphics.samples, 1);
    assert_eq!(displayed(Runtime::Kurenai, &settings), "PS2");
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_filter_material_sampling() -> Result<()> {
    let (mut gpu, aniso) = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        let aniso = adapter
            .get_downlevel_capabilities()
            .flags
            .contains(wgpu::DownlevelFlags::ANISOTROPIC_FILTERING);
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm)
            .await
            .map(|gpu| (gpu, aniso))
    })?;
    let image = Image {
        size: [32, 32],
        rgba: (0..32 * 32)
            .flat_map(|i| {
                let red = if i % 2 == 0 { 255 } else { 0 };
                [red, if i / 128 % 2 == 0 { 0 } else { 255 }, 255 - red, 255]
            })
            .collect(),
    };
    gpu.mipmaps = true;
    let world = gpu.upload_world(std::slice::from_ref(&image), &[]);
    let plain = gpu.upload(&[image]);
    let target = gpu.capture_target([32, 32]);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&glam::Mat4::IDENTITY.to_cols_array_2d());
    view[5][1] = 1.;
    let mut draw = |page, level, closeup: u16, sx: f32, sy: f32, clamp| -> Result<Vec<u8>> {
        gpu.filtering = level;
        view[6][2] = f32::from(closeup);
        let mut mesh = Mesh::default();
        let mut face = super::material_tests::quad(0.6, 1., [255; 3]);
        face.texture = Some(0);
        for v in &mut face.vertices {
            v.uv = [
                (v.position[0] + 1.) * 0.5 * sx + 0.5 / 32.,
                (1. - v.position[1]) * 0.5 * sy,
            ];
        }
        mesh.scenery_batch(page, &face, 0x44, Vec3::ZERO, clamp);
        mesh.upload(&gpu);
        gpu.draw(&target, &view, [0., 0., 32., 32.], true, |gpu, pass| {
            mesh.bind(pass);
            gpu.batch(pass, &mesh, 0..mesh.batches.len());
        });
        capture::read_pixels(&gpu.device, &gpu.queue, &target)
    };
    // Each pixel covers eight texels horizontally but just one vertically.
    // Level zero aliases to red. Trilinear averages the fine red/blue
    // pattern and the green bands. Anisotropy can resolve the bands.
    let ps2 = draw(world, 0, 0, 8., 1., false)?;
    assert!(ps2.chunks_exact(4).all(|p| p[0] > 250 && p[2] < 5));
    let tri = draw(world, 2, 0, 8., 1., false)?;
    assert!(
        tri.chunks_exact(4)
            .all(|p| p[..3].iter().all(|x| x.abs_diff(128) <= 1))
    );
    let filtered = draw(world, 6, 0, 8., 1., false)?;
    if aniso {
        assert!(filtered.chunks_exact(4).any(|p| p[1].abs_diff(128) > 20));
    }
    assert!(draw(plain, 6, 3, 8., 1., false)? == ps2);
    let smooth = draw(world, 1, 0, 0.25, 0.25, false)?;
    let crisp = draw(world, 1, 1, 0.25, 0.25, false)?;
    let cubic = draw(world, 1, 2, 0.25, 0.25, false)?;
    let pixel = draw(world, 1, 3, 0.25, 0.25, false)?;
    assert!(pixel.chunks_exact(4).all(|p| p[0] == 0 || p[0] == 255));
    assert!(smooth != crisp && crisp != cubic && cubic != pixel && pixel != smooth);
    assert!(draw(plain, 6, 3, 0.25, 0.25, false)? == smooth);
    let clamp = draw(world, 6, 3, 2., 1., true)?;
    assert!(clamp != draw(world, 6, 3, 2., 1., false)?);
    assert!(draw(world, 0, 0, 8., 1., false)? == ps2);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_filter_split_and_retro() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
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
    w.mission.game.paused = true;
    let snapshot = || -> Result<Vec<u8>> {
        let mut rec = crate::rewind::Recorder::default();
        w.capture(&mut rec)?;
        rec.finish()?.bytes()
    };
    let state = snapshot()?;
    let mut g = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let target = g.gpu.capture_target([1024, 384]);
    let samples = crate::settings::edit::supported_samples(g.gpu.sample_counts(), 4);
    let mut draw = |level, closeup, samples, tag: &str| -> Result<Vec<u8>> {
        g.options.samples = samples;
        g.options.filtering = level;
        g.options.magnification = closeup;
        g.draw(&assets, &w, &target)?;
        if !tag.is_empty()
            && let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW")
        {
            capture::read_image(
                &g.gpu.device,
                &g.gpu.queue,
                &target,
                &Path::new(&dir).join(format!("kurenai-filter-{tag}.png")),
            )?;
        }
        capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
    };
    let source = draw(0, 0, 1, "ps2")?;
    assert!(source == draw(1, 0, 1, "")?);
    let tri = draw(2, 0, 1, "trilinear")?;
    let modern = draw(6, 1, 1, "16x")?;
    let pixel = draw(1, 3, 1, "pixel")?;
    let aa = draw(0, 0, samples, "msaa")?;
    assert!(aa.chunks_exact(4).all(|p| p[3] == 255));
    let mut modes = vec![("trilinear", &tri), ("16x", &modern), ("pixel", &pixel)];
    if samples > 1 {
        modes.push(("msaa", &aa));
    }
    for (tag, frame) in modes {
        let mut changed = [0usize; 2];
        for (i, (a, b)) in source
            .chunks_exact(4)
            .zip(frame.chunks_exact(4))
            .enumerate()
        {
            if a != b {
                changed[i / 512 % 2] += 1;
            }
        }
        eprintln!("{tag} changed {changed:?} pixels");
        assert!(changed.iter().all(|&n| n > 100));
    }
    assert!(source == draw(0, 0, 1, "")?);
    assert!(modern == draw(6, 1, 1, "")?);
    assert!(aa == draw(0, 0, samples, "")?);
    assert!(snapshot()? == state);
    Ok(())
}
