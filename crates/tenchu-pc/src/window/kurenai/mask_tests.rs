use super::*;
use crate::capture;
use tenchu_kurenai::{input::Port, mission::GameMode, results::Results};

fn panel(assets: &Assets<impl ReadAt>) -> Result<(Results, Art)> {
    let mut save = Save::default();
    let loadout = save.loadout(Hero::Ayame);
    let mut world = loadout.load_world(assets, 0, Mission::new(0, 2), &save)?;
    world.mission.mode = GameMode::AllMissions;
    world.mission.game.next_episode = Some(1);
    world.mission.score.secret = -350;
    let mut r = Results::new(&mut world, 2, loadout, &mut save)?;
    assert_eq!(r.score.rank(), 2);
    let art = assets.menu_art(r.screen(0))?;
    let tables = assets.save_tables()?;
    for _ in 0..800 {
        r.tick(&mut save, &tables, &art, &Port::default(), &mut || 7)?;
        if r.panel.awaiting_input() && r.panel.title_flags == 7 {
            break;
        }
    }
    assert!(r.panel.awaiting_input());
    r.panel.detail = true;
    Ok((r, art))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_result_mask() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let (mut r, art) = panel(&assets)?;
    let mut graphics = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let target = graphics.gpu.capture_target([1024, 768]);
    let fade = Fade::default();
    let quads = r.draw(&art);
    let index = |page| quads.iter().position(|q| q.page == page).unwrap();
    for page in [art.page(8), art.page(12), art.extra(8)] {
        assert!(index(page) < index(art.page(29)));
    }
    if let Some(root) = std::env::var_os("TENCHU_MODEL_REVIEW") {
        r.panel.slide_x = 256;
        graphics.menu(&art, &r.draw(&art), &fade, r.preview(), &target)?;
        capture::read_image(
            &graphics.gpu.device,
            &graphics.gpu.queue,
            &target,
            &Path::new(&root).join("kurenai-result-after.png"),
        )?;
    }
    for sharp in [false, true] {
        graphics.options.sharp_text = sharp;
        let mut pixels = |slide| {
            r.panel.slide_x = slide;
            graphics.menu(&art, &r.draw(&art), &fade, r.preview(), &target)?;
            capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target)
        };
        let open = pixels(0)?;
        let closed = pixels(1280)?;
        assert!(
            open.chunks_exact(4)
                .zip(closed.chunks_exact(4))
                .filter(|(a, b)| a[..3] != b[..3])
                .count()
                > 5000
        );
        for slide in [256, 288, 416, 512, 640] {
            let frame = pixels(slide)?;
            // The GS strip edge runs from 768 - slide at y=0 to
            // 512 - slide at y=224. Test the actual target pixel center.
            for (i, pixel) in frame.chunks_exact(4).enumerate() {
                let x = (i % 1024) as f64 + 0.5;
                let y = (i / 1024) as f64 + 0.5;
                let passes = x * 512. / 1024. < 768. - f64::from(slide) - y * 256. / 768.;
                let source = if passes { &open } else { &closed };
                assert_eq!(
                    &pixel[..3],
                    &source[i * 4..i * 4 + 3],
                    "slide {slide} at {x}, {y}"
                );
            }
        }
    }
    Ok(())
}
