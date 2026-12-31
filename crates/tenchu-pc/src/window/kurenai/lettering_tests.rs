use super::*;
use crate::settings::{
    Settings,
    menu::{Item, Page as MenuPage, rows_for},
    presets,
    runtime::Runtime,
};
use tenchu_kurenai::{
    menu::{Menu, Tick},
    messages,
    pause::Pause,
};

#[test]
fn kurenai_lettering_presets_and_retro() {
    let mut settings = Settings::default();
    let rows = rows_for(
        Runtime::Kurenai,
        MenuPage::Graphics,
        &settings,
        &Default::default(),
        false,
    );
    assert!(rows.iter().any(|r| r.item == Item::SharpText));
    assert!(!settings.sharp_text);
    assert!(Item::SharpText.change_setting(&mut settings, 1));
    assert!(settings.sharp_text);
    for index in [presets::MODERN_HIGH, presets::MODERN_ULTRA] {
        settings.set_visual_preset(index);
        assert!(settings.sharp_text);
        settings.retro = true;
        assert!(!settings.rendering().sharp_text);
        assert!(settings.sharp_text);
    }
    settings.set_visual_preset(0);
    assert!(!settings.sharp_text);
}

fn compare(
    g: &mut Graphics,
    tag: &str,
    quads: &[Quad],
    draw: impl Fn(&mut Graphics, &wgpu::Texture) -> Result<()>,
) -> Result<std::collections::BTreeMap<usize, usize>> {
    let target = g.gpu.capture_target([1024, 768]);
    let mut render = |sharp, name: &str| {
        g.options.sharp_text = sharp;
        draw(g, &target)?;
        if !name.is_empty()
            && let Some(path) = std::env::var_os("TENCHU_MODEL_REVIEW")
        {
            crate::capture::read_image(
                &g.gpu.device,
                &g.gpu.queue,
                &target,
                &Path::new(&path).join(format!("kurenai-{tag}-{name}.png")),
            )?;
        }
        crate::capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
    };
    let original = render(false, "original")?;
    let sharp = render(true, "sharp")?;
    assert!(original == render(false, "")?);

    let mut changes = std::collections::BTreeMap::new();
    for (i, (a, b)) in original
        .chunks_exact(4)
        .zip(sharp.chunks_exact(4))
        .enumerate()
    {
        if a == b {
            continue;
        }
        let x = (i % 1024) as f32 * 0.5;
        let y = (i / 1024) as f32 * (224. / 768.);
        let q = quads
            .iter()
            .find(|q| {
                q.glyph
                    && (q.xy[0][0] - 0.5..=q.xy[3][0]).contains(&x)
                    && (q.xy[0][1] - 0.5..=q.xy[3][1]).contains(&y)
            })
            .unwrap_or_else(|| panic!("{tag} non-text pixel at {x}, {y}"));
        *changes.entry(q.page).or_default() += 1;
    }
    Ok(changes)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_lettering() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let mut save = Save::default();
    let mut title = Menu::title(true);
    let art = assets.menu_art(title.screen())?;
    let tables = assets.save_tables()?;
    let mut random = Default::default();
    for _ in 0..240 {
        title.tick(&mut Tick {
            save: &mut save,
            music: tenchu_kurenai::audio::Status::Playing,
            tables: &tables,
            art: &art,
            port: &Default::default(),
            flags: &mut 0,
            random: &mut random,
            timer: &mut || 7,
            events: &mut Vec::new(),
        })?;
    }
    let quads = title.draw(&save, &art);
    let changes = compare(&mut g, "title", &quads, |g, target| {
        g.menu(&art, &quads, title.fade(), None, target)
    })?;
    assert!(
        changes.get(&art.page(28)).copied().unwrap_or_default() > 100,
        "{changes:?}"
    );

    let mut world = save
        .loadout(Hero::Ayame)
        .load_world(&assets, 0, Mission::new(3, 1), &save)?;
    for _ in 0..120 {
        world.tick(&Default::default(), Default::default(), &mut || 7)?;
    }
    world.mission.game.paused = true;
    let mut pause = Pause::default();
    for _ in 0..20 {
        pause.tick(&mut world, &Default::default(), true);
    }
    let mut quads = world.display.hud.quads(&world.mission, &world.player);
    let messages = assets.messages(world.stage.episode)?;
    quads.extend(messages::quads(&world, &messages, &pause, true));
    let changes = compare(&mut g, "pause", &quads, |g, target| {
        g.play(
            &assets,
            &world,
            Interface {
                tracks: None,
                pause: &pause,
                subtitles: true,
                result: None,
            },
            target,
        )
    })?;
    for page in [0, 34, 200] {
        assert!(
            changes.get(&page).copied().unwrap_or_default() > 30,
            "{changes:?}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_english_screens() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = super::screen_tests::graphics()?;
    let target = g.gpu.capture_target([960, 720]);
    let save_image = |g: &Graphics, name: &str| -> Result<Vec<u8>> {
        if !name.is_empty()
            && let Some(path) = std::env::var_os("TENCHU_MODEL_REVIEW")
        {
            crate::capture::read_image(
                &g.gpu.device,
                &g.gpu.queue,
                &target,
                &Path::new(&path).join(format!("kurenai-{name}.png")),
            )?;
        }
        crate::capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
    };
    let mut save = Save::default();
    let tables = assets.save_tables()?;
    let mut random = Default::default();
    for (name, mut menu) in [
        ("title", Menu::title(true)),
        ("players", Menu::players(Default::default())),
        ("first", Menu::missions(Default::default())),
        ("map", Menu::missions(Default::default())),
        ("practice", Menu::practice()),
        ("survival", Menu::survival()),
        ("gallery", Menu::gallery(false)),
        ("bag", Menu::items(Default::default(), &save)),
    ] {
        let art = assets.menu_art(menu.screen())?;
        for _ in 0..220 {
            menu.tick(&mut Tick {
                save: &mut save,
                tables: &tables,
                art: &art,
                port: &Default::default(),
                music: tenchu_kurenai::audio::Status::Playing,
                flags: &mut 0,
                random: &mut random,
                timer: &mut || 7,
                events: &mut Vec::new(),
            })?;
        }
        let jp = menu.draw(&save, &art);
        g.menu(&art, &jp, menu.fade(), menu.preview(), &target)?;
        let before = save_image(&g, &format!("{name}-jp"))?;
        let (quads, labels) = menu.draw_english(&save, &art, false);
        g.menu_text(&art, &quads, &labels, menu.fade(), menu.preview(), &target)?;
        let after = save_image(&g, &format!("{name}-en"))?;
        assert!(!labels.is_empty() && before != after, "{name}");
        assert_eq!(jp, menu.draw(&save, &art));
    }
    let mut menu = Menu::title(true);
    let mut art = assets.menu_art(menu.screen())?;
    for field in 0..350 {
        use tenchu_kurenai::input::{CIRCLE, Port, START};
        let mut port = Port::default();
        if menu.screen() == tenchu_assets::kurenai::menu::Screen::Title {
            port.menu_repeat = START;
            port.digital.pressed = CIRCLE;
        } else if field == 299 {
            port.digital.pressed = CIRCLE;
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
            events: &mut Vec::new(),
        })?;
        if art.screen != menu.screen() {
            art = assets.menu_art(menu.screen())?;
        }
        if matches!(field, 290 | 349) {
            let (quads, labels) = menu.draw_english(&save, &art, false);
            g.menu_text(&art, &quads, &labels, menu.fade(), menu.preview(), &target)?;
            save_image(&g, &format!("setup-{field}"))?;
            assert!(labels.iter().any(|l| l.text.contains(if field == 290 {
                "Auto-save"
            } else {
                "Music volume"
            })));
        }
    }
    let mut theater =
        tenchu_kurenai::world::Playhouse::load(&assets, &save, 0, 0, Default::default())?;
    for _ in 0..800 {
        assert!(!theater.tick(&assets, &Default::default(), &mut || 7)?);
        let d = &theater.world.story.as_ref().unwrap().director;
        if (d.playback.cut, d.playback.frame) == (2, 118) {
            break;
        }
    }
    let w = &theater.world;
    g.draw(&assets, w, &target)?;
    let jp = save_image(&g, "caption-jp")?;
    g.options.english_subtitles = true;
    g.draw(&assets, w, &target)?;
    let en = save_image(&g, "caption-en")?;
    let lower = 720 * 184 / 224 * 960 * 4;
    assert_eq!(&jp[..lower], &en[..lower]);
    assert!(jp[lower..] != en[lower..]);
    let muted = super::screen_tests::draw(&mut g, &assets, w, &target, "")?;
    assert!(muted != en);
    g.options.english_subtitles = false;
    assert!(muted == super::screen_tests::draw(&mut g, &assets, w, &target, "")?);
    g.draw(&assets, w, &target)?;
    assert!(jp == save_image(&g, "")?);
    g.options.english_subtitles = true;
    if let Some(us) = std::env::var_os("TENCHU_FATAL_SHADOWS_DISC") {
        g.fatal_shadows = Some(crate::kurenai::fatal_shadows::read(us.as_ref())?);
        g.draw(&assets, w, &target)?;
        let imported = save_image(&g, "caption-us")?;
        assert_eq!(&jp[..lower], &imported[..lower]);
        assert!(jp[lower..] != imported[lower..]);
        assert!(muted == super::screen_tests::draw(&mut g, &assets, w, &target, "")?);
        g.options.english_subtitles = false;
        g.draw(&assets, w, &target)?;
        assert!(jp == save_image(&g, "")?);
        g.options.english_subtitles = true;
        for _ in 0..10000 {
            assert!(!theater.tick(&assets, &Default::default(), &mut || 7)?);
            let p = &theater.world.story.as_ref().unwrap().director.playback;
            if (p.cut, p.frame) == (24, 32) {
                break;
            }
        }
        let lines = language::subtitles(&theater.world, true, g.fatal_shadows.as_ref()).unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(
            language::subtitles(&theater.world, true, None)
                .unwrap()
                .len(),
            1
        );
        g.draw(&assets, &theater.world, &target)?;
        save_image(&g, "caption-us-two")?;
        g.fatal_shadows = None;
    }
    // Gallery unlock 11 plays the introduction with a two-line caption.
    let mut two =
        tenchu_kurenai::world::Playhouse::load(&assets, &save, 11, 0, Default::default())?;
    for _ in 0..1800 {
        assert!(!two.tick(&assets, &Default::default(), &mut || 7)?);
        if language::subtitles(&two.world, true, None)
            .unwrap_or_default()
            .len()
            == 2
        {
            break;
        }
    }
    let lines = language::subtitles(&two.world, true, None).unwrap_or_default();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].center[1] < lines[1].center[1]);
    g.options.curtains = false;
    g.draw(&assets, &two.world, &target)?;
    save_image(&g, "caption-two")?;
    g.options.curtains = true;
    g.options.english_menus = true;
    let mut w = save
        .loadout(Hero::Ayame)
        .load_world(&assets, 0, Mission::new(3, 1), &save)?;
    for _ in 0..120 {
        w.tick(&Default::default(), Default::default(), &mut || 7)?;
    }
    w.mission.game.paused = true;
    let mut pause = Pause::default();
    for _ in 0..20 {
        pause.tick(&mut w, &Default::default(), true);
    }
    g.play(
        &assets,
        &w,
        Interface {
            pause: &pause,
            subtitles: true,
            result: None,
            tracks: None,
        },
        &target,
    )?;
    save_image(&g, "pause-en")?;
    let mut mission = Mission::new(32, 1);
    mission.mode = tenchu_kurenai::mission::GameMode::Tutorial;
    let mut training = save
        .loadout(Hero::Rin)
        .load_world(&assets, 0, mission, &save)?;
    for _ in 0..48 {
        training.tick(&Default::default(), Default::default(), &mut || 7)?;
    }
    g.draw(&assets, &training, &target)?;
    let lesson = save_image(&g, "training-en")?;
    g.options.english_menus = false;
    g.draw(&assets, &training, &target)?;
    assert!(lesson != save_image(&g, "training-jp")?);
    Ok(())
}
