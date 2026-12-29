use super::*;
use crate::capture;

fn draw(
    g: &mut Graphics,
    assets: &Assets<impl ReadAt>,
    world: &World,
    target: &wgpu::Texture,
    review: &str,
) -> Result<Vec<u8>> {
    g.play(
        assets,
        world,
        Interface {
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
