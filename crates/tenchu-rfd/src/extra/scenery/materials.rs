//! Explicit RFD palette choices. Source texture identities are used only to
//! identify authored materials; all rendered pixels come from the RFD disc.
use std::collections::BTreeMap;
use tenchu_assets::{
    Result,
    model::Face,
    texture::{Region, Vram, face_region},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Soil,
    Grass,
    Wood,
    Plaster,
    Roof,
    Stone,
    Paper,
    Water,
}

impl Material {
    fn parse(name: &str) -> Result<Self> {
        Ok(match name {
            "soil" => Self::Soil,
            "grass" => Self::Grass,
            "wood" => Self::Wood,
            "plaster" => Self::Plaster,
            "roof" => Self::Roof,
            "stone" => Self::Stone,
            "paper" => Self::Paper,
            "water" => Self::Water,
            _ => return Err("Unknown RFD remake material".into()),
        })
    }
    pub fn texture(self) -> &'static str {
        match self {
            Self::Soil => "tochi13",
            Self::Grass => "tochi41",
            Self::Wood => "ita",
            Self::Plaster => "tutikabe",
            Self::Roof => "kawara",
            Self::Stone => "gake23",
            Self::Paper => "shouji",
            Self::Water => "st00suimen",
        }
    }
    pub fn uv(self, uv: [f32; 2]) -> [f32; 2] {
        let bounds = match self {
            Self::Wood => [0.02, 0.28, 0.98, 0.98],
            Self::Roof => [0.002, 0.004, 0.496, 0.996],
            Self::Paper => [0.004, 0.004, 0.23, 0.49],
            Self::Plaster => [0.004, 0.008, 0.996, 0.48],
            _ => [0., 0., 1., 1.],
        };
        std::array::from_fn(|axis| bounds[axis] + uv[axis] * (bounds[axis + 2] - bounds[axis]))
    }
}

pub struct Materials {
    regions: BTreeMap<Region, Option<Material>>,
    recipes: BTreeMap<&'static str, Material>,
}

impl Materials {
    pub fn gaisen() -> Result<Self> {
        let mut recipes = BTreeMap::new();
        for line in include_str!("gaisen_materials.tsv")
            .lines()
            .filter(|s| !s.starts_with('#'))
        {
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
