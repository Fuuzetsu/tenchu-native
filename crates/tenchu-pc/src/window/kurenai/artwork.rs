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
    kurenai::{
        Assets,
        motion::SLOTS,
        scenery::{Environment, SceneTexture},
    },
    pixels::Image,
};

pub(super) struct Images {
    pub rules: super::pack_motion::Rules,
    pub textures: BTreeMap<String, Arc<Image>>,
    pub recipes: pack::Recipes,
}

#[cfg(test)]
impl Images {
    pub fn fixture<'a>(sources: impl IntoIterator<Item = &'a Image>, painted: Image) -> Arc<Self> {
        let painted = Arc::new(painted);
        let textures = sources
            .into_iter()
            .map(|source| {
                let id =
                    tenchu_assets::pixels::image_id(source.size.map(|n| n as u16), &source.rgba);
                (id, painted.clone())
            })
            .collect();
        Arc::new(Self {
            textures,
            rules: Default::default(),
            recipes: Default::default(),
        })
    }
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
        let (pack, recipes) =
            pack::Recipes::load(path).map_err(|e| format!("{} — {e}", path.display()))?;
        let textures = pack.textures;
        let rules = super::pack_motion::Rules::parse(pack.motion)?;
        let motion = rules.count();
        if let Some(id) = textures.keys().chain(recipes.ids()).find(|id| {
            id.len() != 32
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        }) {
            return Err(format!("Invalid Kurenai texture ID {id:?}"));
        }
        let count = textures.len() + recipes.len();
        let status = format!(
            "Loaded {count} Kurenai textures and {motion} motion rules from {}",
            path.display()
        );
        self.root = Some(path.to_owned());
        self.images = (count != 0 || motion != 0).then(|| {
            Arc::new(Images {
                textures,
                rules,
                recipes,
            })
        });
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

/// Only scene draws have a replacement binding. For example, the
/// particle pass and the HUD can read separate portions of GS page 3.
pub(super) fn scene_role(
    episode: u8,
    env: &Environment,
    image: &SceneTexture,
) -> Option<&'static str> {
    match image.slot {
        0 if env.sky.is_some() => Some("sky"),
        slot if env
            .landscape
            .as_ref()
            .is_some_and(|l| l.slots().contains(&slot)) =>
        {
            Some("landscape")
        }
        -1 if env.moons.iter().any(|m| m.page == usize::from(image.page)) => Some("moon"),
        // Particles 87–99 select a different dust slot in episode
        // 33. Particle 300 reads the slot also bound to HUD page zero.
        3 if episode == 33 => Some("effects"),
        5 if episode != 33 => Some("effects"),
        9 => Some("effects"),
        -1 if (2..=6).contains(&image.page) => Some("effects"),
        _ => None,
    }
}

// Archive slots after player costume selection and the cutscene cast remapping.
const HEROES: [(&str, RangeInclusive<u16>); 2] = [("Rin", 0..=2), ("Ayame", 5..=9)];

pub(crate) fn export(disc: Disc<impl ReadAt>, directory: &Path) -> Result<()> {
    let assets = Assets::open(disc)?;
    visuals::export_artwork("Kurenai", directory, |save| {
        let mut backgrounds = BTreeSet::new();
        let mut materials = BTreeSet::new();
        for episode in (0..=17).chain(19..=39) {
            let stage = assets.stage(episode)?;
            if backgrounds.insert(stage.background.clone()) {
                let scene = assets.scenery(&stage)?;
                let animated: BTreeSet<_> = scene
                    .chunks
                    .iter()
                    .filter_map(|chunk| chunk.animated_texture)
                    .collect();
                for (slot, (image, name)) in scene
                    .textures
                    .into_iter()
                    .zip(scene.texture_names)
                    .enumerate()
                {
                    let kind = if animated.contains(&slot) {
                        "animation/"
                    } else {
                        ""
                    };
                    save(
                        &format!("{}/{kind}slot-{slot}/{name}", stage.background),
                        image,
                    )?;
                }
            }
            let ssp = assets.stage_material_path(episode)?;
            let env = assets.environment(&stage)?;
            for texture in assets.scene_textures(episode)? {
                let Some(role) = scene_role(episode, &env, &texture) else {
                    continue;
                };
                let binding = if texture.slot < 0 {
                    format!("page-{}", texture.page)
                } else {
                    format!("slot-{}", texture.slot)
                };
                save(
                    &format!(
                        "ARC/GTEX.BIN/episode-{episode}/{role}/{binding}/id-{}",
                        texture.id
                    ),
                    texture.image,
                )?;
            }
            if materials.insert(ssp.clone()) {
                for (i, item) in env.cloth.into_iter().enumerate() {
                    save(&format!("{ssp}/cloth-{i}"), item.texture)?;
                }
                if let Some(pages) = assets.prop_textures(episode, true)? {
                    for (slot, image) in pages.into_iter().enumerate() {
                        save(&format!("{ssp}/props/slot-{slot}"), image)?;
                    }
                }
            }
            if let Some(pages) = assets.prop_textures(episode, false)? {
                for (slot, image) in pages.into_iter().enumerate() {
                    save(
                        &format!("ARC/CMDL.BIN/episode-{episode}/slot-{slot}"),
                        image,
                    )?;
                }
            }
        }
        for archive in 0..SLOTS {
            let base = format!("ARC/CHARA.BIN/{archive}");
            if (77..=79).contains(&archive) {
                let label = ["weapons", "objects", "props"][usize::from(archive - 77)];
                if let Some(pages) = assets.legacy_textures(archive)? {
                    for (slot, image) in pages.into_iter().enumerate() {
                        save(&format!("{base}/{label}/slot-{slot}"), image)?;
                    }
                }
                continue;
            }
            let Some(skin) = assets.skin(archive)? else {
                continue;
            };
            let costume = HEROES
                .iter()
                .find(|(_, range)| range.contains(&archive))
                .map(|(name, range)| format!("{name}/costume-{}", archive - range.start()));
            for (i, image) in skin.textures.into_iter().enumerate() {
                let label = costume
                    .clone()
                    .unwrap_or_else(|| format!("palette-{}", i / skin.texture_slots));
                save(
                    &format!("{base}/{label}/slot-{}", i % skin.texture_slots),
                    image,
                )?;
            }
        }
        Ok(())
    })
}

#[cfg(test)]
#[path = "artwork_tests.rs"]
mod tests;
