use super::*;
use tenchu_assets::pixels::image_id;

#[test]
fn loose_png_overrides_one_page_and_a_pack_is_a_snapshot() -> Result<()> {
    let root = std::env::temp_dir().join(format!("taizen-pack-{}", std::process::id()));
    let loose = root.join("overrides");
    fs::create_dir_all(&loose).unwrap();
    let original = Image {
        size: [1, 1],
        rgba: vec![20, 50, 90, 127],
    };
    let id = image_id([1, 1], &original.rgba);
    let path = root.join("painting.png");
    command::encode(fs::File::create(&path).unwrap(), [1, 1], &[44, 55, 66, 255])?;
    fs::write(root.join("pack.json"), serde_json::json!({
        "version":1, "textures":{}, "recipes":{&id: {
            "base":{"file":"painting.png"}, "steps":[{"op":"alpha","mask":{"source":"original"}}]
        }}
    }).to_string()).unwrap();
    command::encode(
        fs::File::create(loose.join(format!("{id}.PNG"))).unwrap(),
        [1, 1],
        &[8, 9, 10, 88],
    )?;
    let mixed = load_from(Some(&root), Some(&loose))?;
    assert_eq!(
        mixed.resolve(&id, &|| panic!()).unwrap().rgba,
        [8, 9, 10, 88]
    );
    assert!(mixed.resolve("missing", &|| panic!()).is_none());
    let library = load_from(None, Some(&root))?;
    fs::write(path, b"broken").unwrap();
    assert!(load_from(None, Some(&root)).is_err());
    let image = library.resolve(&id, &|| &original).unwrap();
    assert_eq!(image.rgba, [44, 55, 66, 127]);
    assert!(Arc::ptr_eq(
        &image,
        &library.resolve(&id, &|| panic!()).unwrap()
    ));
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_TAIZEN_DISC and TENCHU_TAIZEN_ASSET_PACK"]
fn taizen_pack_covers_disc_catalog() -> Result<()> {
    let disc = std::env::var_os("TENCHU_TAIZEN_DISC").unwrap();
    let mut assets = Assets::open(source::open_disc(disc.as_ref())?)?;
    let pack = load(None)?;
    let mut seen = BTreeSet::new();
    let mut labels = std::collections::BTreeMap::new();
    Game::new(assets.clone(), Language::Japanese)?.scene_textures(&mut |label, original| {
        let id = image_id(original.size.map(|n| n as u16), &original.rgba);
        assert!(labels.insert(label.to_owned(), id.clone()).is_none());
        if !seen.insert(id.clone()) {
            return Ok(());
        }
        let painted = pack
            .resolve(&id, &|| &original)
            .ok_or_else(|| format!("Missing {label} ({id})"))?;
        let factor = painted.size[0] / original.size[0];
        assert!(
            factor >= 2 && painted.size == original.size.map(|x| x * factor),
            "{label}"
        );
        let w = original.size[0] as usize;
        let scale = factor as usize;
        for (y, line) in painted.rgba.chunks_exact(w * scale * 4).enumerate() {
            let row = y / scale * w;
            assert!(
                line.chunks_exact(4)
                    .enumerate()
                    .all(|(x, p)| p[3] == original.rgba[(row + x / scale) * 4 + 3]),
                "Changed alpha at {label} row {y}"
            );
        }
        Ok(())
    })?;
    assert_eq!(seen.len(), pack.recipes.len() + pack.direct.len());
    eprintln!(
        "Verified {} textures across {} slots",
        seen.len(),
        labels.len()
    );
    if let Some(eu) = std::env::var_os("TENCHU_ASSASSINS_DISC") {
        assets.connect(Localization::open(source::open_disc(eu.as_ref())?)?);
        for language in Language::ALL {
            if language != Language::Japanese {
                Game::new(assets.clone(), language)?.scene_textures(&mut |label, original| {
                    let id = image_id(original.size.map(|n| n as u16), &original.rgba);
                    assert_eq!(labels[label], id, "{language:?} {label}");
                    Ok(())
                })?;
                eprintln!("Verified {language:?}");
            }
        }
    }
    Ok(())
}
