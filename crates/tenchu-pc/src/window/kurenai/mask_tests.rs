use super::*;
use crate::capture;
use tenchu_kurenai::{input::Port, mission::GameMode, results::Results};

fn graphics() -> Result<Graphics> {
    pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })
}

fn panel(assets: &Assets<impl ReadAt>, detected: u32) -> Result<(Results, Art)> {
    let mut save = Save::default();
    let loadout = save.loadout(Hero::Ayame);
    let mut world = loadout.load_world(assets, 0, Mission::new(0, 2), &save)?;
    world.mission.mode = GameMode::AllMissions;
    world.mission.game.next_episode = Some(1);
    if detected != 0 {
        world.mission.score.start_detection(0, 0);
        world.mission.stage_ticks = detected;
    } else {
        world.mission.score.secret = -350;
    }
    let mut r = Results::new(&mut world, 2, loadout, &mut save)?;
    assert_eq!(r.score.rank(), if detected == 0 { 2 } else { 0 });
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
    let (mut r, art) = panel(&assets, 0)?;
    let mut graphics = graphics()?;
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
                assert_eq!(pixel[3], 255, "transparent score wipe at pixel {i}");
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
    if let Some(root) = std::env::var_os("TENCHU_MODEL_REVIEW") {
        let (mut r, art) = panel(&assets, (20 * 60 + 8) * 60)?;
        r.panel.scroll_y = -96;
        graphics.options.sharp_text = false;
        graphics.menu(&art, &r.draw(&art), &fade, r.preview(), &target)?;
        capture::read_image(
            &graphics.gpu.device,
            &graphics.gpu.queue,
            &target,
            &Path::new(&root).join("kurenai-result-detection.png"),
        )?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_title_strips_and_alpha_curtain() -> Result<()> {
    use tenchu_assets::kurenai::ui::Blend;
    use tenchu_kurenai::menu::{Menu, Tick};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut title = Menu::title(false);
    let mut save = Save::default();
    let mut art = assets.menu_art(title.screen())?;
    let tables = assets.save_tables()?;
    let mut random = Default::default();
    let mut advance = |title: &mut Menu, save: &mut Save, press: bool| -> Result<()> {
        let mut port = Port::default();
        if press {
            port.menu_repeat = tenchu_kurenai::input::START;
        }
        let mut events = Vec::new();
        title.tick(&mut Tick {
            save,
            tables: &tables,
            art: &art,
            port: &port,
            music: tenchu_kurenai::audio::Status::Playing,
            flags: &mut 0,
            random: &mut random,
            timer: &mut || 7,
            events: &mut events,
        })?;
        assert_eq!(
            events.contains(&tenchu_kurenai::menu::Event::Sound(19, 2)),
            press
        );
        Ok(())
    };
    for _ in 0..100 {
        advance(&mut title, &mut save, false)?;
    }
    let quads = title.draw(&save, &art);
    let strips: Vec<_> = quads
        .iter()
        .copied()
        .filter(|q| q.reciprocal_w.is_some())
        .collect();
    assert_eq!(strips.len(), 14);
    let mut graphics = graphics()?;
    let target = graphics.gpu.capture_target([1024, 768]);
    let fade = Fade::default();
    // Skip the opening animation and then accept Start on the lit prompt.
    // The background has already submitted the prompt on the second press.
    for field in 0..=16 {
        advance(&mut title, &mut save, matches!(field, 0 | 15))?;
        if field < 14 {
            continue;
        }
        let submitted = title.draw(&save, &art);
        if let Some(root) = std::env::var_os("TENCHU_MODEL_REVIEW") {
            graphics.menu(&art, &submitted, title.fade(), None, &target)?;
            capture::read_image(
                &graphics.gpu.device,
                &graphics.gpu.queue,
                &target,
                &Path::new(&root).join(format!("kurenai-title-start-{field}.png")),
            )?;
        }
        assert_eq!(
            submitted.iter().filter(|q| q.glyph && q.clamp).count(),
            if field == 16 { 5 } else { 2 }
        );
    }
    // Re-upload after the optional capture with the gradient below.
    graphics.scene = Scene::Empty;
    graphics.gpu.set_samples(4);
    graphics.options.samples = 4;
    // Give the real strip vertices a measurable vertical gradient.
    let strip = art.page(8);
    assert_eq!(art.pages[strip].size, [512; 2]);
    for (i, pixel) in art.pages[strip].rgba.chunks_exact_mut(4).enumerate() {
        pixel.copy_from_slice(&[0, (i / 1024) as u8, 0, 255]);
    }
    let mist = art.extra(0);
    for pixel in art.pages[mist].rgba.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[0, 0, 255, 43]);
    }
    let mut render = |quads: &[Quad]| {
        graphics.menu(&art, quads, &fade, None, &target)?;
        assert_eq!(graphics.gpu.samples(), 1);
        capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target)
    };
    let pixels = render(&strips)?;
    // The view vector is (0,-70,150). Q = 1 / projected W at
    // the two Y rows, independent of the X of each strip.
    let reciprocal = |dy: f32| (70f32 * 70. + 150. * 150.).sqrt() / (150. * 190. - 70. * dy);
    let q0 = reciprocal(-432.);
    let q1 = reciprocal(80.);
    let mut seen = 0;
    for strip in &strips {
        for y in (10..760).step_by(31) {
            let t = ((y as f32 + 0.5) * 224. / 768. - strip.xy[0][1])
                / (strip.xy[2][1] - strip.xy[0][1]);
            let center = |i: usize| strip.xy[i][0] + strip.xy[i + 1][0];
            let x = (center(0) * (1. - t) + center(2) * t) as i32;
            if !(1..1023).contains(&x) {
                continue;
            }
            let (a, b) = (q0 * (1. - t), q1 * t);
            let v = ((strip.uv[0][1] * a + strip.uv[2][1] * b) / (a + b)).rem_euclid(512.);
            if !(2.0..510.0).contains(&v) {
                continue;
            }
            let sample = f32::from(pixels[(y * 1024 + x as usize) * 4 + 1]);
            assert!(
                (sample - v * 0.5).abs() < 1.5,
                "{x} {y} sampled {sample} at {v}"
            );
            seen += 1;
        }
    }
    assert!(seen > 150);

    // ALPHA=0x4a updates only destination alpha. The mist's 0x54
    // then uses that ramp, irrespective of its own source alpha.
    let mut curtain = vec![Quad::rect(
        SOLID,
        [0., 0., 512., 224.],
        [0.; 4],
        [255, 0, 0, 128],
        Blend::Opaque,
    )];
    curtain.extend(
        quads
            .iter()
            .copied()
            .filter(|q| matches!(q.blend, Blend::Custom(0x4a | 0x54))),
    );
    assert_eq!(curtain.len(), 4);
    let mask = render(&curtain)?;
    assert!(mask.chunks_exact(4).all(|p| p[3] == 255));
    let alpha = f32::from(curtain[1].color[0][3]);
    // One titleMain music setup tick, 68 delay, ten center steps and one top step.
    assert_eq!(alpha, 120.);
    for y in 0..768 {
        let at = (y * 1024 + 400) * 4;
        let blue = ((y as f32 + 0.5) / 384. - 1.).abs() * alpha * 255. / 128.;
        assert!((f32::from(mask[at]) - (255. - blue)).abs() <= 1.);
        assert!((f32::from(mask[at + 2]) - blue).abs() <= 1.);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_selector_saved_costumes() -> Result<()> {
    use tenchu_kurenai::{
        input::RIGHT,
        menu::{Event, Menu, Tick},
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let tables = assets.save_tables()?;
    let mut graphics = graphics()?;
    let target = graphics.gpu.capture_target([1024, 768]);
    let mut capture = |outfits: [i32; 2]| -> Result<Vec<Vec<u8>>> {
        let mut save = Save::default();
        for (character, outfit) in save.game.characters.iter_mut().zip(outfits) {
            character.selected_costume = outfit;
        }
        let mut menu = Menu::players(Default::default());
        let art = assets.menu_art_with_costumes(menu.screen(), save.game.costumes())?;
        let mut random = Default::default();
        let mut frames = Vec::new();
        let extra = if outfits[1] == 3 { 32 } else { 35 };
        let mut events = Vec::new();
        for field in 1..=180 + extra {
            let mut port = Port::default();
            if field == 61 + extra {
                port.menu_repeat = RIGHT;
            }
            menu.tick(&mut Tick {
                save: &mut save,
                tables: &tables,
                art: &art,
                port: &port,
                music: tenchu_kurenai::audio::Status::Playing,
                flags: &mut 0,
                random: &mut random,
                timer: &mut || 7,
                events: &mut events,
            })?;
            assert_eq!(
                events.contains(&Event::Music {
                    id: 1,
                    repeat: true
                }),
                field == 12 + extra
            );
            assert_eq!(menu.selected_player().is_some(), field >= 21 + extra);
            if matches!(field - extra, 60 | 180) {
                let preview = menu.preview().unwrap();
                let archive = preview.actors[0].slot;
                graphics.menu(
                    &art,
                    &menu.draw(&save, &art),
                    menu.fade(),
                    Some(preview),
                    &target,
                )?;
                let gpu = &graphics.gpu;
                if let Some(root) = std::env::var_os("TENCHU_MODEL_REVIEW") {
                    capture::read_image(
                        &gpu.device,
                        &gpu.queue,
                        &target,
                        &Path::new(&root).join(format!("kurenai-selector-outfit-{archive}.png")),
                    )?;
                }
                frames.push(capture::read_pixels(&gpu.device, &gpu.queue, &target)?);
            }
        }
        Ok(frames)
    };
    // Keep the same screen and texture cache across the two costume changes.
    let original = capture([0, 0])?;
    let unlocked = capture([1, 3])?;
    assert!(capture([0, 0])? == original);
    for (before, after) in original.iter().zip(&unlocked) {
        assert!(
            before
                .chunks_exact(4)
                .zip(after.chunks_exact(4))
                .filter(|(a, b)| a != b)
                .count()
                > 200
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_mission_select_mist() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let art = assets.menu_art(Screen::Missions)?;
    let mut graphics = graphics()?;
    let target = graphics.gpu.capture_target([640, 480]);
    let mut mist = art.missions.mist;
    // At 480 fields the two drifts sample different parts of the repeating page.
    for (i, q) in mist.iter_mut().enumerate() {
        q.page = art.page(30);
        for uv in &mut q.uv {
            uv[0] += if i < 6 { 166. } else { 136. };
        }
    }
    let mut render = |quads: &[Quad]| {
        graphics.menu(&art, quads, &Fade::default(), None, &target)?;
        capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target)
    };
    let near = render(&mist[..6])?;
    let far = render(&mist[6..])?;
    let both = render(&mist)?;
    let mut overlap = 0;
    let mut gaps = 0;
    for ((a, b), c) in near
        .chunks_exact(4)
        .zip(far.chunks_exact(4))
        .zip(both.chunks_exact(4))
    {
        if a[0] > 0 {
            assert_eq!(c, a);
            overlap += usize::from(b[0] > 0);
        } else {
            assert_eq!(c, b);
            gaps += usize::from(b[0] > 0);
        }
    }
    assert!(
        overlap > 1000 && gaps > 1000,
        "{overlap} overlaps, {gaps} gaps"
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_mission_select_fade() -> Result<()> {
    use tenchu_kurenai::{
        input::{CIRCLE, L1},
        menu::{Event, Menu, Tick},
    };

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let tables = assets.save_tables()?;
    let mut graphics = graphics()?;
    let target = graphics.gpu.capture_target([640, 480]);
    let mut save = Save::default();
    let mut random = Default::default();
    let mut events = Vec::new();
    // The first visit consumes the difficulty prompt. Re-enter with the same save.
    for (name, mut menu, dark_fields, music, cue) in [
        ("first", Menu::missions(Default::default()), 40, 2, 76),
        ("map", Menu::missions(Default::default()), 40, 2, 40),
        ("practice", Menu::practice(), 43, 8, 44),
        ("survival", Menu::survival(), 35, 8, 36),
    ] {
        let art = assets.menu_art(menu.screen())?;
        // Field zero is presented by the host before the first task callback.
        for field in 0..=(dark_fields + 15).max(cue + 1) {
            if field != 0 {
                let mut port = Port::default();
                port.digital.pressed = match field {
                    3 | 41 if music == 2 => L1,
                    58 if music == 2 => CIRCLE,
                    _ => 0,
                };
                menu.tick(&mut Tick {
                    save: &mut save,
                    tables: &tables,
                    art: &art,
                    port: &port,
                    music: tenchu_kurenai::audio::Status::Playing,
                    flags: &mut 0,
                    random: &mut random,
                    timer: &mut || 7,
                    events: &mut events,
                })?;
                if music == 2 && matches!(field, 40 | 41) {
                    assert_eq!(menu.request.difficulty, i16::from(field == 40));
                }
                assert_eq!(
                    events.contains(&Event::Music {
                        id: music,
                        repeat: true
                    }),
                    field == cue
                );
            }
            // The difficulty → map handoff starts a second fade after cue 2.
            let fade: i32 = if name == "first" && field >= cue {
                field - cue
            } else {
                field - dark_fields
            };
            if !matches!(fade, 0 | 1 | 15) {
                continue;
            }
            graphics.menu(&art, &menu.draw(&save, &art), menu.fade(), None, &target)?;
            let gpu = &graphics.gpu;
            let pixels = capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
            let peak = pixels.chunks_exact(4).map(|p| p[0]).max().unwrap();
            match fade {
                0 => assert_eq!(peak, 0, "{name} field {field}"),
                1 => assert!((1..32).contains(&peak), "{name} field {field}"),
                _ => assert!(peak > 128, "{name} field {field}"),
            }
            if let Some(root) = std::env::var_os("TENCHU_MODEL_REVIEW") {
                capture::read_image(
                    &gpu.device,
                    &gpu.queue,
                    &target,
                    &Path::new(&root).join(format!("kurenai-episode-{name}-{field}.png")),
                )?;
            }
        }
    }
    Ok(())
}
