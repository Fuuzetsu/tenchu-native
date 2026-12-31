use super::*;
use crate::{
    capture,
    settings::{
        menu::{Item, Page, rows_for},
        presets,
        runtime::Runtime,
    },
    window::kurenai::graphics::Graphics,
};
use std::fs;
use tenchu_assets::{kurenai::player::Hero, pixels::image_id};
use tenchu_kurenai::{mission::Mission, player::Control, save::Save};

fn original_id(image: &Image) -> String {
    image_id(image.size.map(|n| n as u16), &image.rgba)
}

fn swatch(c: [u8; 3]) -> Image {
    Image {
        size: [8, 8],
        rgba: [c[0], c[1], c[2], 255].repeat(64),
    }
}

fn folder(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("tenchu-krn-art-{name}-{}", std::process::id()))
}

fn save_pack(root: &Path, textures: &BTreeMap<String, String>) {
    let pack = serde_json::json!({"version":1,"textures":textures});
    fs::write(root.join("pack.json"), pack.to_string()).unwrap();
}

#[test]
fn kurenai_local_artwork_controls_and_failed_reload() -> Result<()> {
    let mut settings = Settings::default();
    assert!(Runtime::Kurenai.pages().contains(&Page::Assets));
    let items = rows_for(
        Runtime::Kurenai,
        Page::Assets,
        &settings,
        &Default::default(),
        false,
    )
    .into_iter()
    .map(|row| row.item)
    .collect::<Vec<_>>();
    assert!(
        items
            == [
                Item::AssetPack,
                Item::ReloadAssets,
                Item::Upscale,
                Item::SmoothModels,
                Item::ModelDetail,
            ]
    );
    let root = folder("pack");
    let red = swatch([255, 0, 0]);
    let path = format!("textures/{}.png", original_id(&red));
    let id = original_id(&swatch([15, 35, 40]));
    visuals::export_artwork("fixture", &root, |save| save("example", red))?;
    let mut pack = Library::default();
    pack.load(Some(&root))?;
    assert!(pack.active(&settings).is_none());
    save_pack(&root, &BTreeMap::from([(id.clone(), path.clone())]));
    pack.load(Some(&root))?;
    let images = pack.active(&settings).unwrap();
    assert_eq!(images.textures[&id].rgba, swatch([255, 0, 0]).rgba);
    assert!(Item::AssetPack.change_setting(&mut settings, 1));
    settings.set_visual_preset(presets::MODERN_HIGH);
    assert!(pack.active(&settings).is_none());
    assert!(Item::AssetPack.change_setting(&mut settings, 1));
    settings.retro = true;
    assert!(pack.active(&settings).is_none());
    settings.retro = false;
    fs::write(root.join(&path), b"not a PNG").unwrap();
    assert!(pack.load(Some(&root)).is_err());
    assert!(Arc::ptr_eq(&images, &pack.active(&settings).unwrap()));
    fs::remove_file(root.join("pack.json")).unwrap();
    assert!(pack.load(None).is_err());
    fs::remove_dir_all(&root).unwrap();
    assert!(pack.load(None).is_err());
    assert!(Arc::ptr_eq(&images, &pack.active(&settings).unwrap()));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_artwork_catalog() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let root = folder("export");
    export(crate::source::open_disc(path.as_ref())?, &root)?;
    assert!(export(crate::source::open_disc(path.as_ref())?, &root).is_err());
    let manifest = fs::read(root.join("catalog.json")).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&manifest).unwrap();
    let textures = json["textures"].as_object().unwrap();
    assert_eq!(textures.len(), 1981);
    let mut counts = BTreeMap::new();
    for (id, names) in textures {
        let file = fs::read(root.join("textures").join(format!("{id}.png"))).unwrap();
        let image = pack::decode_png(&file)?;
        assert_eq!(original_id(&image), *id);
        for name in names.as_array().unwrap() {
            let name = name.as_str().unwrap();
            let kind = if name.contains(".SMP/animation/") {
                "animated"
            } else if name.contains(".SMP/slot-") {
                "static"
            } else if name.contains(".SSP/cloth-") {
                "cloth"
            } else if name.contains(".SSP/props/") {
                "props"
            } else if name.starts_with("ARC/GTEX.BIN/") {
                name.split('/').nth(3).unwrap()
            } else if name.starts_with("ARC/CMDL.BIN/") {
                "cutscene"
            } else if name.contains("/costume-") {
                "costumes"
            } else if name.contains("/palette-") {
                "cast"
            } else {
                assert!(name.starts_with("ARC/CHARA.BIN/"));
                "legacy"
            };
            *counts.entry(kind).or_insert(0) += 1;
        }
    }
    assert_eq!(
        counts,
        BTreeMap::from([
            ("static", 3390),
            ("sky", 33),
            ("moon", 29),
            ("landscape", 20),
            ("effects", 246),
            ("animated", 66),
            ("cloth", 16),
            ("props", 24),
            ("cutscene", 14),
            ("costumes", 32),
            ("cast", 188),
            ("legacy", 8),
        ])
    );
    assert!(pack::Pack::load(&root)?.textures.is_empty());
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
fn kurenai_recipes_keep_disc_alpha_and_reload_snapshot() -> Result<()> {
    let root = folder("recipes");
    let original = Image {
        size: [2, 1],
        rgba: vec![10, 20, 30, 0, 40, 50, 60, 127],
    };
    let id = original_id(&original);
    let painting = swatch([160, 70, 200]);
    let file = format!("textures/{}.png", original_id(&painting));
    visuals::export_artwork("fixture", &root, |save| save("painting", painting))?;
    let recipe = serde_json::json!({
        "version": 1,
        "recipes": {&id: {
            "base": {"file": &file},
            "steps": [{"op": "alpha", "mask": {"source": "original"}}]
        }}
    });
    fs::write(root.join("pack.json"), recipe.to_string()).unwrap();
    let settings = Settings::default();
    let mut library = Library::default();
    library.load(Some(&root))?;
    let images = library.active(&settings).unwrap();
    let painted = images.recipes.apply(&id, &original)?;
    assert_eq!(painted.size, [8, 8]);
    for (i, pixel) in painted.rgba.chunks_exact(4).enumerate() {
        assert_eq!(&pixel[..3], [160, 70, 200]);
        assert_eq!(pixel[3], if i % 8 < 4 { 0 } else { 127 });
    }
    fs::write(root.join(&file), b"broken PNG").unwrap();
    assert!(library.load(Some(&root)).is_err());
    assert!(Arc::ptr_eq(&images, &library.active(&settings).unwrap()));
    assert_eq!(images.recipes.apply(&id, &original)?.rgba, painted.rgba);
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_CATALOG and TENCHU_KURENAI_ASSET_PACK"]
fn kurenai_pack_covers_disc_catalog() -> Result<()> {
    let root = PathBuf::from(std::env::var_os("TENCHU_KURENAI_CATALOG").unwrap());
    let path = pack::configured_kurenai_root().unwrap();
    let mut library = Library::default();
    library.load(Some(&path))?;
    let images = library.active(&Settings::default()).unwrap();
    let catalog: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("catalog.json")).unwrap()).unwrap();
    let textures = catalog["textures"].as_object().unwrap();
    assert_eq!(textures.len(), images.textures.len() + images.recipes.len());
    for (id, uses) in textures {
        let source =
            pack::decode_png(&fs::read(root.join("textures").join(format!("{id}.png"))).unwrap())?;
        assert_eq!(original_id(&source), *id);
        let painted = if let Some(image) = images.textures.get(id) {
            image.as_ref().clone()
        } else {
            images
                .recipes
                .apply(id, &source)
                .map_err(|e| format!("{uses}: {e}"))?
        };
        assert!(painted.size[0] >= source.size[0] * 2, "{uses}");
        assert!(painted.size[1] >= source.size[1] * 2, "{uses}");
        assert_eq!(
            painted.size[0] * source.size[1],
            painted.size[1] * source.size[0]
        );
        let alpha = visuals::texture_recipe::resize(
            &source,
            painted.size,
            visuals::texture_recipe::Filter::Nearest,
        );
        assert!(
            painted
                .rgba
                .chunks_exact(4)
                .zip(alpha.rgba.chunks_exact(4))
                .all(|(a, b)| a[3] == b[3]),
            "Changed disc alpha for {uses}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_artwork_both_views() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut world = save
        .loadout(Hero::Ayame)
        .load_world(&assets, 0, Mission::new(0, 1), &save)?;
    world.enable_coop(&assets, 0)?;
    world.story = None;
    world.mission.game.cutscene_status = 0;
    world.mission.game.cutscene_mode = 0;
    world.mission.game.hidden = false;
    for _ in 0..12 {
        world.tick_coop(
            [&Default::default(), &Default::default()],
            [Control::default(); 2],
            &mut || 7,
        )?;
    }
    world.mission.game.fade.alpha = 0.;
    world.mission.game.paused = true;
    // This room adds a tinted framebuffer pass. Isolate exact material RGB.
    world.display.fog.current.effects = 0;
    world.partner.as_mut().unwrap().fog.current.effects = 0;
    let root = folder("paint");
    let colors = [[220, 25, 190], [45, 170, 230], [0, 254, 0]];
    let files = colors.map(|color| format!("textures/{}.png", original_id(&swatch(color))));
    visuals::export_artwork("fixture", &root, |save| {
        for color in colors {
            save("swatch", swatch(color))?;
        }
        Ok(())
    })?;
    let mut overrides = BTreeMap::new();
    for (hero, archive) in [0, 5].into_iter().enumerate() {
        for page in assets.skin(archive)?.unwrap().textures {
            overrides.insert(original_id(&page), files[hero].clone());
        }
    }
    let mut graphics = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    graphics.options.shadows = false;
    graphics.options.shading = false;
    graphics.options.fog = None;
    graphics.options.filtering = 6;
    let target = graphics.gpu.capture_target([1024, 384]);
    let mut render = |artwork, scale, tag: &str| -> Result<Vec<u8>> {
        graphics.options.upscale = scale;
        graphics.artwork = artwork;
        graphics.draw(&assets, &world, &target)?;
        if !tag.is_empty()
            && let Some(path) = std::env::var_os("TENCHU_MODEL_REVIEW")
        {
            capture::read_image(
                &graphics.gpu.device,
                &graphics.gpu.queue,
                &target,
                &Path::new(&path).join(format!("kurenai-artwork-{tag}.png")),
            )?;
        }
        capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target)
    };
    let count = |frame: &[u8], color: [u8; 3], view: usize| {
        frame
            .chunks_exact(4)
            .enumerate()
            .filter(|(i, p)| i / 512 % 2 == view && p[..3] == color)
            .count()
    };
    let original = render(None, 1, "disc")?;
    if let Some(path) = std::env::var_os("TENCHU_KURENAI_ASSET_PACK").filter(|p| !p.is_empty()) {
        let mut release = Library::default();
        release.load(Some(Path::new(&path)))?;
        let mut settings = Settings::default();
        let painted = render(release.active(&settings), 1, "release")?;
        for view in 0..2 {
            let changes = original
                .chunks_exact(4)
                .zip(painted.chunks_exact(4))
                .enumerate()
                .filter(|(i, (a, b))| i / 512 % 2 == view && a[..3] != b[..3])
                .count();
            assert!(changes > 100, "Release pack did not change view {view}");
        }
        settings.retro = true;
        assert_eq!(
            render(release.active(&settings), 1, "release-retro")?,
            original
        );
        settings.retro = false;
        assert_eq!(render(release.active(&settings), 1, "")?, painted);
        settings.graphics.asset_pack = false;
        assert_eq!(render(release.active(&settings), 1, "")?, original);
    }
    let twice = render(None, 2, "2x")?;
    let four = render(None, 4, "4x")?;
    for view in 0..2 {
        let changes = |a: &[u8], b: &[u8]| {
            a.chunks_exact(4)
                .zip(b.chunks_exact(4))
                .enumerate()
                .filter(|(i, (a, b))| i / 512 % 2 == view && a[..3] != b[..3])
                .count()
        };
        assert!(changes(&original, &twice) > 100);
        assert!(changes(&twice, &four) > 100);
    }
    assert!(render(None, 1, "")? == original);
    assert!(render(None, 4, "")? == four);
    let mut library = Library::default();
    let mut settings = Settings::default();
    save_pack(&root, &overrides);
    library.load(Some(&root))?;
    let painted = render(library.active(&settings), 1, "heroes")?;
    assert!(count(&painted, colors[1], 0) > 100);
    assert!(count(&painted, colors[0], 1) > 100);
    let mixed = render(library.active(&settings), 2, "mixed")?;
    assert!(mixed != painted && mixed != twice);
    assert!(count(&mixed, colors[1], 0) > 100);
    assert!(count(&mixed, colors[0], 1) > 100);
    assert!(render(None, 2, "")? == twice);
    settings.retro = true;
    assert!(render(library.active(&settings), 1, "")? == original);
    settings.retro = false;
    assert!(render(library.active(&settings), 1, "")? == painted);
    let scene = assets.scenery(&world.stage)?;
    for page in &scene.textures {
        overrides.insert(original_id(page), files[2].clone());
    }
    save_pack(&root, &overrides);
    library.load(Some(&root))?;
    let stage = render(library.active(&settings), 1, "stage")?;
    for view in 0..2 {
        assert!(count(&stage, colors[2], view) > 1000);
    }
    fs::write(root.join(&files[2]), b"bad image").unwrap();
    assert!(library.load(Some(&root)).is_err());
    assert!(render(library.active(&settings), 1, "")? == stage);
    settings.graphics.asset_pack = false;
    assert!(render(library.active(&settings), 1, "")? == original);
    fs::remove_dir_all(root).unwrap();
    Ok(())
}
