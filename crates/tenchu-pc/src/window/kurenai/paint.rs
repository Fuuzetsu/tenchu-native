//! Keep the source binding for F8. Never edit decoded pages held by
//! the world. Animated pages select the replacement at the GS copy.
use super::{Gpu, Material};
use crate::window::kurenai::artwork::Images;
use std::{collections::BTreeMap, sync::Arc};
use tenchu_assets::pixels::{Image, image_id};

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Source {
    Local(usize),
    Recipe(String),
    Disc(String),
}

pub(super) struct Cache {
    art: Option<Arc<Images>>,
    scale: u16,
    pub(super) enabled: bool,
    by_page: Vec<Option<Material>>,
    uploaded: BTreeMap<(Source, bool, bool), Material>,
}

impl Gpu {
    // F8 only switches bindings. Changing the requested reconstruction
    // or the active pack requires another pass through the original pages.
    pub fn select_artwork(&mut self, requested: Option<&Arc<Images>>, scale: u16) -> bool {
        let enabled = requested.is_some() || scale > 1;
        let Some(cache) = &mut self.paint else {
            return enabled;
        };
        cache.enabled = enabled;
        enabled
            && (cache.scale != scale
                || match (requested, cache.art.as_ref()) {
                    (Some(a), Some(b)) => !Arc::ptr_eq(a, b),
                    (None, None) => false,
                    _ => true,
                })
    }

    pub fn set_artwork(&mut self, pack: Option<Arc<Images>>, scale: u16) {
        self.paint = (pack.is_some() || scale > 1).then(|| Cache {
            art: pack,
            scale,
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
        let limit = self.device.limits().max_texture_dimension_2d;
        if source.size.contains(&0) {
            return false;
        }
        let id = image_id(source.size.map(|x| x as u16), &source.rgba);
        let local = cache
            .art
            .as_ref()
            .and_then(|pack| pack.textures.get(&id))
            .filter(|image| image.size.iter().all(|&n| (1..=limit).contains(&n)));
        let recipe = cache
            .art
            .as_ref()
            .map(|pack| &pack.recipes)
            .filter(|recipes| recipes.contains(&id));
        // The pack shares PNGs between IDs. Repeated disc textures
        // across geometry banks also share their reconstructed binding.
        let dim = source.size[0].max(source.size[1]);
        let scale = match cache.scale {
            4 if dim <= limit / 4 => 4,
            2 | 4 if dim <= limit / 2 => 2,
            _ => 1,
        };
        let key = if let Some(image) = local {
            Source::Local(Arc::as_ptr(image).addr())
        } else if recipe.is_some() {
            Source::Recipe(id.clone())
        } else if scale > 1 {
            Source::Disc(id.clone())
        } else {
            return false;
        };
        let relief = self.textures.get(page).is_some_and(|m| m.height.is_some());
        let key = (key, self.mipmaps && alpha_weighted, relief);
        let material = if let Some(material) = cache.uploaded.get(&key) {
            material.clone()
        } else {
            let painted = match recipe.map(|recipe| recipe.apply(&id, source)).transpose() {
                Ok(image) => image,
                Err(error) => {
                    eprintln!("Kurenai artwork {id}: {error}");
                    return false;
                }
            };
            if painted
                .as_ref()
                .is_some_and(|image| image.size.iter().any(|&n| n > limit))
            {
                return false;
            }
            let scaled;
            let image = match local.map(AsRef::as_ref).or(painted.as_ref()) {
                Some(image) => image,
                None => {
                    scaled = source.upscale(scale);
                    &scaled
                }
            };
            self.create_material(image, self.mipmaps, alpha_weighted, relief)
                .0
        };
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
