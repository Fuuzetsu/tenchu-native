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
    ] {
        assert!(rows.iter().any(|r| r.item == item));
        assert_ne!(runtime.help(item, "fallback"), "fallback");
    }
    for item in [Item::WaterFoam, Item::WaterSpray, Item::WaterDetail] {
        assert!(rows.iter().all(|r| r.item != item));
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
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut counts = [0; 40];
    let mut frame = 0;
    let mut scrolling = 0;
    for episode in (0..=17).chain(19..=39) {
        let count = &mut counts[usize::from(episode)];
        let stage = assets.stage(episode)?;
        let scene = assets.scenery(&stage)?;
        for chunk in &scene.chunks {
            for batch in &chunk.batches {
                let name = batch.texture.map_or("", |i| &scene.texture_names[i]);
                if !gpu::water_material(chunk, batch, name) {
                    assert_eq!(chunk.flags & 0xc000_0000, 0);
                    continue;
                }
                *count += 1;
                frame += usize::from(chunk.flags & 0x8000_0000 != 0);
                scrolling += usize::from(chunk.flags & 0x4000_0000 != 0);
                assert!(!batch.indices.is_empty());
                assert!(batch.translucent);
                assert!(matches!(chunk.alpha, 0x44 | 0x48));
            }
        }
    }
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
    graphics.options.water.enabled = false;
    assert!(original == draw(&mut graphics, "")?);
    assert!(before == state()?);
    Ok(())
}
