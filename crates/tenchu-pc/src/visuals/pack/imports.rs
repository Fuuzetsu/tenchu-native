//! Resolve only the equipped body's original images. Their content IDs
//! survive skeleton fitting, unlike the host's temporary resource numbers.
use super::*;
use tenchu_assets::darkness::{artwork::Layers, paintings::Paintings};

pub(crate) type Textures = BTreeMap<String, Arc<Image>>;

pub(crate) fn key(page: &Image) -> String {
    catalog::image_id(page.size.map(|n| n as u16), &page.rgba)
}

pub(crate) fn connected<'a>(id: &str, pages: impl Iterator<Item = &'a Image>) -> Textures {
    let Some(path) = (match id.trim_start_matches("pack:").split_once('/') {
        Some(("kurenai", _)) => configured_kurenai_root(),
        Some(("taizen", _)) => configured_taizen_root(),
        Some(("rfd" | "woh", _)) => configured_rfd_root(),
        _ => None,
    }) else {
        return Textures::new();
    };
    load(&path, pages).unwrap_or_else(|error| {
        eprintln!("Artwork for {id} unavailable. Using the disc. {error}");
        Textures::new()
    })
}

fn load<'a>(path: &Path, pages: impl Iterator<Item = &'a Image>) -> Result<Textures> {
    let root = archive::directory(path)?;
    let mut manifest: Manifest =
        serde_json::from_slice(&read(&root, "pack.json", 4 * 1024 * 1024)?)
            .map_err(|e| e.to_string())?;
    let originals: BTreeMap<_, _> = pages.map(|p| (key(p), p)).collect();
    let mut layers = std::mem::take(&mut manifest.rfd_layers);
    let mut sheets = std::mem::take(&mut manifest.rfd_paintings);
    let filters = std::mem::take(&mut manifest.rfd_reconstruction);
    let selected = Selection::interface(
        originals
            .iter()
            .filter(|(id, _)| {
                manifest.textures.contains_key(*id) || manifest.recipes.contains_key(*id)
            })
            .map(|(k, p)| (k.clone(), (**p).clone()))
            .collect(),
    );
    let mut images = Pack::decode(manifest, Some(selected), |name, limit| {
        read(&root, name, limit)
    })?
    .textures;
    layers.retain(|_, layer| layer.textures.iter().any(|k| originals.contains_key(k)));
    sheets.retain(|_, sheet| {
        sheet
            .textures
            .iter()
            .flatten()
            .any(|k| originals.contains_key(k))
    });
    let layers = Layers::build(
        layers,
        |file| decode_png(&read(&root, file, 32 * 1024 * 1024)?).map(Arc::new),
        |k| images.contains_key(k) || filters.contains_key(k),
    )?;
    let paintings = Paintings::build(
        sheets,
        |file| painting_source(&root, file, path.is_file()),
        |k| images.contains_key(k) || filters.contains_key(k) || layers.tile(k).is_some(),
    )?;
    for (id, page) in originals {
        if images.contains_key(&id) {
            continue;
        }
        let image = if let Some(filter) = filters.get(&id) {
            filter.upscale(page.size, &page.rgba).map(|rgba| Image {
                size: page.size.map(|v| v * 2),
                rgba,
            })
        } else if let Some((index, _)) = layers.tile(&id) {
            Some(apply_detail(page, &layers.tiles()[index]))
        } else {
            paintings
                .detail(&id, page.size, &page.rgba)
                .map(|detail| apply_detail(page, &detail))
        };
        if let Some(image) = image {
            images.insert(id, Arc::new(image));
        }
    }
    Ok(images)
}

// Other engines sample a single texture per body material. Bake the
// close-up term from tenchu-rfd/gpu/draw.wgsl, preserving cutout alpha.
fn apply_detail(original: &Image, detail: &Image) -> Image {
    let size = std::array::from_fn(|i| detail.size[i].max(original.size[i]));
    let [w, h] = size.map(|v| v as usize);
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let offset = |image: &Image| {
                let [u, v] = image.size.map(|n| n as usize);
                ((2 * y + 1) * v / (2 * h) * u + (2 * x + 1) * u / (2 * w)) * 4
            };
            let base = offset(original);
            let grain = offset(detail);
            for c in 0..3 {
                let t = f32::from(original.rgba[base + c]) / 255.;
                let delta = f32::from(detail.rgba[grain + c]) - 128.;
                rgba.push((t * 255. + t * (1. - t) * 3. * delta).round() as u8);
            }
            rgba.push(original.rgba[base + 3]);
        }
    }
    Image { size, rgba }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_resolves_matching_character_pages_and_preserves_alpha() -> Result<()> {
        let body = Image {
            size: [1, 2],
            rgba: vec![128, 64, 32, 0, 128, 64, 32, 255],
        };
        let id = key(&body);
        let folder = std::env::temp_dir().join(format!("tenchu-body-art-{}", std::process::id()));
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let manifest = serde_json::json!({
            "version":1,
            "textures":{"not_in_this_model":"missing.png"},
            "rfd_reconstruction":{&id:"smooth"},
        });
        std::fs::write(folder.join("pack.json"), manifest.to_string())
            .map_err(|e| e.to_string())?;
        let different = Image {
            size: [2, 1],
            rgba: body.rgba.clone(),
        };
        let pages = load(&folder, [&body, &different].into_iter())?;
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[&id].size, [2, 4]);
        let detail = Image {
            size: [2, 2],
            rgba: [180, 128, 90, 255].repeat(4),
        };
        let painted = apply_detail(&body, &detail);
        assert!(painted.rgba[0] > 128 && painted.rgba[2] < 32);
        assert_eq!(painted.rgba[3], 0);
        assert_eq!(painted.rgba[15], 255);
        std::fs::remove_dir_all(folder).map_err(|e| e.to_string())
    }
}
