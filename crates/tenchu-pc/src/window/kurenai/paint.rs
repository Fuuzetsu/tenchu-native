//! Keep the source binding for F8. Never edit decoded pages held by
//! the world. Animated pages select the replacement at the GS copy.
use super::{Gpu, Material};
use crate::window::kurenai::artwork::Images;
use std::{collections::BTreeMap, sync::Arc};
use tenchu_assets::pixels::{Image, image_id};

pub(super) struct Cache {
    art: Arc<Images>,
    enabled: bool,
    by_page: Vec<Option<Material>>,
    uploaded: BTreeMap<(usize, bool, bool), Material>,
}

impl Gpu {
    // Disable in place on F8 or a pack toggle. A new pack or successful
    // reload needs one pass through the decoded material sources.
    pub fn select_artwork(&mut self, requested: Option<&Arc<Images>>) -> bool {
        if let Some(cache) = &mut self.paint {
            cache.enabled = requested.is_some();
            requested.is_some_and(|pack| !Arc::ptr_eq(pack, &cache.art))
        } else {
            requested.is_some()
        }
    }

    pub fn set_artwork(&mut self, pack: Option<Arc<Images>>) {
        self.paint = pack.map(|art| Cache {
            art,
            enabled: true,
            by_page: Vec::new(),
            uploaded: BTreeMap::new(),
        });
    }

    fn replacement(&self, id: usize) -> Option<&Material> {
        let cache = self.paint.as_ref().filter(|cache| cache.enabled)?;
        cache.by_page.get(id)?.as_ref()
    }

    pub fn painted(&self, id: usize) -> bool {
        self.replacement(id).is_some()
    }

    pub(super) fn material(&self, id: usize) -> &Material {
        self.replacement(id).unwrap_or(&self.textures[id])
    }

    pub(super) fn paint_world(&mut self, base: usize, images: &[Image], rgb_only: &[bool]) {
        if self.paint.is_none() {
            return;
        }
        for (i, image) in images.iter().enumerate() {
            self.replace(base + i, image, !rgb_only.get(i).copied().unwrap_or(false));
        }
    }

    /// Some GTEX pages double as HUD atlases. Alias the original GPU
    /// material so F8 still has the disc binding for the scene pass.
    pub fn scene_binding(&mut self, page: usize, source: &Image) -> usize {
        if self.paint.is_none() {
            return page;
        }
        let alias = self.textures.len();
        if self.replace(alias, source, true) {
            self.textures.push(self.textures[page].clone());
            alias
        } else {
            page
        }
    }

    fn replace(&mut self, page: usize, source: &Image, alpha_weighted: bool) -> bool {
        let cache = self.paint.as_ref().unwrap();
        let id = image_id(source.size.map(|x| x as u16), &source.rgba);
        let Some(image) = cache.art.textures.get(&id) else {
            return false;
        };
        let limit = self.device.limits().max_texture_dimension_2d;
        if !image.size.iter().all(|&n| (1..=limit).contains(&n)) {
            return false;
        }
        // The pack loader shares each distinct PNG in an Arc. Several
        // parts of a stage can use it under different original IDs.
        let relief = self.textures.get(page).is_some_and(|m| m.height.is_some());
        let key = (
            Arc::as_ptr(image).addr(),
            self.mipmaps && alpha_weighted,
            relief,
        );
        let material = cache.uploaded.get(&key).cloned().unwrap_or_else(|| {
            self.create_material(image, self.mipmaps, alpha_weighted, relief)
                .0
        });
        let cache = self.paint.as_mut().unwrap();
        cache
            .uploaded
            .entry(key)
            .or_insert_with(|| material.clone());
        cache.by_page.resize_with(page + 1, || None);
        cache.by_page[page] = Some(material);
        true
    }
}
