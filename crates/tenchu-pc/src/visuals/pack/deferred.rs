//! Keep an editable pack's compressed inputs together until its next reload.
//! Disc-dependent recipes are evaluated only when a page is uploaded.
use super::{Manifest, Pack, archive, decode_png, read};
use crate::visuals::{pixels::Image, texture_recipe::Recipe};
use std::{collections::BTreeMap, path::Path};
use tenchu_assets::Result;

#[derive(Default)]
pub(crate) struct Recipes {
    rules: BTreeMap<String, Recipe>,
    files: BTreeMap<String, Vec<u8>>,
}

impl Recipes {
    pub fn load(path: &Path) -> Result<(Pack, Self)> {
        let root = archive::directory(path)?;
        let mut manifest: Manifest =
            serde_json::from_slice(&read(&root, "pack.json", 4 * 1024 * 1024)?)
                .map_err(|e| e.to_string())?;
        let rules = std::mem::take(&mut manifest.recipes);
        if rules.len() > 4096 {
            return Err("Artwork pack exceeds 4096 deferred recipes".into());
        }
        let mut files = BTreeMap::new();
        let mut remaining = 512 * 1024 * 1024usize;
        for (id, recipe) in &rules {
            if manifest.textures.contains_key(id) {
                return Err(format!("Texture {id} declares both a PNG and a recipe"));
            }
            recipe
                .validate()
                .map_err(|e| format!("Texture {id}: {e}"))?;
            for name in recipe.files() {
                if files.contains_key(name) {
                    continue;
                }
                let bytes = read(&root, name, 32 * 1024 * 1024)?;
                remaining = remaining
                    .checked_sub(bytes.len())
                    .ok_or("Artwork recipe inputs exceed 512 MiB")?;
                // Validate full PNG data before replacing a working pack.
                decode_png(&bytes).map_err(|e| format!("{name}: {e}"))?;
                files.insert(name.to_owned(), bytes);
            }
        }
        let pack = Pack::decode(manifest, None, |name, limit| read(&root, name, limit))?;
        Ok((pack, Self { rules, files }))
    }

    pub fn ids(&self) -> impl Iterator<Item = &String> {
        self.rules.keys()
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn contains(&self, id: &str) -> bool {
        self.rules.contains_key(id)
    }

    pub fn apply(&self, id: &str, original: &Image) -> Result<Image> {
        self.rules
            .get(id)
            .ok_or_else(|| format!("Missing artwork recipe {id}"))?
            .apply(original, |name| decode_png(&self.files[name]))
    }
}
