//! Explicit RFD palette choices. Source texture identities are used only to
//! identify authored materials; all rendered pixels come from the RFD disc.
use std::collections::BTreeMap;
use tenchu_assets::{
    Result,
    model::Face,
    texture::{Region, Vram, face_region},
};

use super::palette::Material;

pub struct Materials {
    regions: BTreeMap<Region, Option<Material>>,
    recipes: BTreeMap<&'static str, Material>,
}

impl Materials {
    pub fn gaisen() -> Result<Self> {
        Self::read(include_str!("gaisen_materials.tsv"))
    }

    pub fn tenchu2() -> Result<Self> {
        Self::read(include_str!("tenchu2_materials.tsv"))
    }

    fn read(source: &'static str) -> Result<Self> {
        let mut recipes = BTreeMap::new();
        for line in source.lines().filter(|s| !s.starts_with('#')) {
            let (id, name) = line.split_once('\t').ok_or("Invalid RFD material recipe")?;
            if recipes.insert(id, Material::parse(name)?).is_some() {
                return Err("Duplicate RFD material recipe".into());
            }
        }
        Ok(Self {
            regions: BTreeMap::new(),
            recipes,
        })
    }
    pub fn resolve(
        &mut self,
        vram: &Vram,
        face: &Face,
    ) -> Result<Option<(Material, Option<Region>)>> {
        let Some(region) = face_region(vram, face) else {
            return Ok(Some((Material::Wood, None)));
        };
        if let Some(&material) = self.regions.get(&region) {
            return Ok(material.map(|m| (m, Some(region))));
        }
        let pixels = region.original_pixels(vram);
        if pixels.chunks_exact(4).all(|p| p[3] == 0) {
            self.regions.insert(region, None);
            return Ok(None);
        }
        let id = tenchu_assets::pixels::image_id([region.rect[2], region.rect[3]], &pixels);
        let material = *self
            .recipes
            .get(id.as_str())
            .ok_or_else(|| format!("Unassigned RFD scenery material {id}"))?;
        self.regions.insert(region, Some(material));
        Ok(Some((material, Some(region))))
    }
}
