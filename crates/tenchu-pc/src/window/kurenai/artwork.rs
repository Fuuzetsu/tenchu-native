//! Local overrides use the same original RGBA IDs and version-one PNG
//! manifests as the Xbox port. No artwork is part of game state.
use crate::{
    settings::Settings,
    visuals::{self, pack},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::RangeInclusive,
    path::{Path, PathBuf},
    sync::Arc,
};
use tenchu_assets::{
    ReadAt, Result,
    disc::Disc,
    kurenai::{Assets, scenery::Scenery},
    pixels::Image,
};

pub(super) struct Images {
    pub textures: BTreeMap<String, Arc<Image>>,
}

#[derive(Default)]
pub(super) struct Library {
    root: Option<PathBuf>,
    images: Option<Arc<Images>>,
}

impl Library {
    pub fn active(&self, settings: &Settings) -> Option<Arc<Images>> {
        self.images
            .as_ref()
            .filter(|_| settings.graphics.asset_pack && !settings.retro)
            .cloned()
    }

    pub fn reload(&mut self) -> Result<String> {
        self.load(pack::configured_kurenai_root().as_deref())
    }

    pub fn load(&mut self, path: Option<&Path>) -> Result<String> {
        // A temporarily missing folder during an edit must not evict
        // the last working pack on reload.
        let Some(path) = path.or_else(|| {
            self.root
                .as_deref()
                .filter(|p| !p.is_file() && !p.join("pack.json").is_file())
        }) else {
            *self = Self::default();
            return Ok("No local Kurenai artwork pack found. Using the disc.".into());
        };
        let textures = pack::Pack::load(path)
            .map_err(|e| format!("{} — {e}", path.display()))?
            .textures;
        if let Some(id) = textures.keys().find(|id| {
            id.len() != 32
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        }) {
            return Err(format!("Invalid Kurenai texture ID {id:?}"));
        }
        let count = textures.len();
        let status = format!(
            "Loaded {count} local Kurenai replacements from {}",
            path.display()
        );
        self.root = Some(path.to_owned());
        self.images = (count != 0).then(|| Arc::new(Images { textures }));
        Ok(status)
    }

    pub fn configured(settings: &Settings) -> Option<Arc<Images>> {
        let mut library = Self::default();
        if let Err(e) = library.reload() {
            eprintln!("Kurenai artwork unavailable. Using the disc. {e}");
        }
        library.active(settings)
    }
}

// Archive slots after Display::costume and the cutscene cast remapping.
const HEROES: [(&str, RangeInclusive<u16>); 2] = [("Rin", 0..=2), ("Ayame", 5..=9)];

pub(super) fn hero(id: u16) -> bool {
    HEROES.iter().any(|(_, range)| range.contains(&id))
}

pub(super) fn animated(scene: &Scenery) -> BTreeSet<usize> {
    scene
        .chunks
        .iter()
        .filter_map(|c| c.animated_texture)
        .collect()
}

pub(crate) fn export(disc: Disc<impl ReadAt>, directory: &Path) -> Result<()> {
    let assets = Assets::open(disc)?;
    visuals::export_artwork("Kurenai", directory, |save| {
        let mut backgrounds = BTreeSet::new();
        for episode in (0..=17).chain(19..=39) {
            let stage = assets.stage(episode)?;
            if !backgrounds.insert(stage.background.clone()) {
                continue;
            }
            let scene = assets.scenery(&stage)?;
            let skip = animated(&scene);
            for (slot, (image, name)) in scene
                .textures
                .into_iter()
                .zip(scene.texture_names)
                .enumerate()
            {
                if !skip.contains(&slot) {
                    save(&format!("{}/slot-{slot}/{name}", stage.background), image)?;
                }
            }
        }
        for (hero, archives) in HEROES {
            for (costume, archive) in archives.enumerate() {
                let skin = assets
                    .skin(archive)?
                    .ok_or_else(|| format!("Missing {hero} archive {archive}"))?;
                for (slot, image) in skin.textures.into_iter().enumerate() {
                    save(
                        &format!("ARC/CHARA.BIN/{archive}/{hero}/costume-{costume}/slot-{slot}"),
                        image,
                    )?;
                }
            }
        }
        Ok(())
    })
}

#[cfg(test)]
#[path = "artwork_tests.rs"]
mod tests;
