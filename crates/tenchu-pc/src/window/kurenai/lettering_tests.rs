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
