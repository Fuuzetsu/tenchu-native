use super::{Session, Settings};
use crate::visuals::pack;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use tenchu_assets::Result;
use tenchu_rfd::gpu::Artwork;

#[derive(Default)]
pub(super) struct Textures {
    root: Option<PathBuf>,
    pub motion: Option<super::motion::Rules>,
    images: Option<Arc<Artwork>>,
    imported: Option<([String; 2], Arc<pack::imports::Textures>)>,
}

impl Textures {
    #[cfg(test)]
    pub(super) fn only_paintings(&mut self) {
        let images = Arc::get_mut(self.images.as_mut().unwrap()).unwrap();
        assert!(!images.paintings.is_empty());
        images.layers = Default::default();
        images.reconstruction.clear();
        images.textures.clear();
    }

    pub fn active(&self, settings: &Settings) -> Option<&Arc<Artwork>> {
        self.images
            .as_ref()
            .filter(|_| settings.graphics.asset_pack && !settings.retro)
    }

    pub(super) fn bodies(
        &mut self,
        settings: &Settings,
        cast: &super::cast::Cast,
    ) -> Option<&Arc<pack::imports::Textures>> {
        let ids = &settings.rfd_bodies;
        if !settings.graphics.asset_pack || settings.retro || !ids.iter().any(|id| id.contains(':'))
        {
            self.imported = None;
            return None;
        }
        let discs = cast.roster.discs.as_ref()?;
        if self.imported.as_ref().is_none_or(|(old, _)| old != ids) {
            let mut pages = discs.artwork(&ids[0]);
            if ids[1] != ids[0] {
                pages.extend(discs.artwork(&ids[1]));
            }
            self.imported = Some((ids.clone(), Arc::new(pages)));
        }
        self.imported
            .as_ref()
            .map(|(_, pages)| pages)
            .filter(|pages| !pages.is_empty())
    }

    pub fn reload(&mut self, path: Option<&Path>) -> Result<String> {
        // If auto-discovery misses a temporarily removed pack, show the
        // load error and keep the last good textures until a reload succeeds.
        let Some(path) = path.or_else(|| self.root.as_deref().filter(|p| !p.exists())) else {
            *self = Self::default();
            return Ok("No RFD artwork pack found. Using the disc.".into());
        };
        let pack = pack::Pack::load(path).map_err(|e| format!("{} — {e}", path.display()))?;
        let count = pack.textures.len() + pack.rfd_paintings.len();
        let materials = pack.rfd_layers.len();
        let reconstructed = pack.rfd_reconstruction.len();
        let status = format!(
            "Loaded {count} replacements, {materials} material textures and {reconstructed} disc reconstructions from {}",
            path.display()
        );
        self.motion = (!pack.motion.is_empty())
            .then(|| super::motion::Rules::new(pack.motion))
            .transpose()?;
        self.imported = None;
        self.root = Some(path.to_owned());
        self.images = (count + materials + reconstructed > 0).then(|| {
            Arc::new(Artwork {
                textures: pack.textures,
                layers: pack.rfd_layers,
                paintings: pack.rfd_paintings,
                reconstruction: pack.rfd_reconstruction,
            })
        });
        Ok(status)
    }
}

impl Session {
    pub(super) fn reload_artwork(&mut self) {
        self.panel.artwork_status =
            match self.artwork.reload(pack::configured_rfd_root().as_deref()) {
                Ok(status) => {
                    self.environment.motion = Default::default();
                    status
                }
                Err(error) => {
                    self.notice(error.clone());
                    error
                }
            };
    }
}
