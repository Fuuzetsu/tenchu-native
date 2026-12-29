//! Keep the source binding for F8. Never edit decoded pages held by
//! the world or the pages used to drive the GS animation passes.
use super::{Gpu, Material};
use crate::window::kurenai::artwork::{self, Images};
use std::{collections::BTreeMap, sync::Arc};
use tenchu_assets::{
    kurenai::scenery::Scenery,
    pixels::{Image, image_id},
};

pub(super) struct Cache {
    art: Arc<Images>,
    enabled: bool,
    by_page: Vec<Option<Material>>,
    uploaded: BTreeMap<(usize, bool), Material>,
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

    pub(super) fn material(&self, id: usize) -> &Material {
        if let Some(cache) = &self.paint
            && cache.enabled
            && let Some(Some(page)) = cache.by_page.get(id)
        {
            page
        } else {
            &self.textures[id]
        }
    }

    pub fn stage_artwork(&mut self, base: usize, scene: &Scenery, rgb_only: &[bool]) {
        if self.paint.is_none() {
            return;
        }
        let skip = artwork::animated(scene);
        for (i, image) in scene.textures.iter().enumerate() {
            if !skip.contains(&i) {
                self.replace(base + i, image, !rgb_only.get(i).copied().unwrap_or(false));
            }
        }
    }

    pub fn upload_actor(&mut self, id: u16, textures: &[Image]) -> usize {
        let base = self.upload_world(textures, &[]);
        if self.paint.is_some() && artwork::hero(id) {
            for (i, image) in textures.iter().enumerate() {
                self.replace(base + i, image, true);
            }
        }
        base
    }

    fn replace(&mut self, page: usize, source: &Image, alpha_weighted: bool) {
        let cache = self.paint.as_ref().unwrap();
        let id = image_id(source.size.map(|x| x as u16), &source.rgba);
        let Some(image) = cache.art.textures.get(&id) else {
            return;
        };
        let limit = self.device.limits().max_texture_dimension_2d;
        if !image.size.iter().all(|&n| (1..=limit).contains(&n)) {
            return;
        }
        // The pack loader shares each distinct PNG in an Arc. Several
        // parts of a stage can use it under different original IDs.
        let key = (Arc::as_ptr(image).addr(), self.mipmaps && alpha_weighted);
        let material = cache
            .uploaded
            .get(&key)
            .cloned()
            .unwrap_or_else(|| self.create_material(image, self.mipmaps, alpha_weighted).0);
        let cache = self.paint.as_mut().unwrap();
        cache
            .uploaded
            .entry(key)
            .or_insert_with(|| material.clone());
        cache.by_page.resize_with(page + 1, || None);
        cache.by_page[page] = Some(material);
    }
}
