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
}

impl Textures {
    pub fn active(&self, settings: &Settings) -> Option<&Arc<Artwork>> {
        self.images
            .as_ref()
            .filter(|_| settings.graphics.asset_pack && !settings.retro)
    }

    pub fn reload(&mut self, path: Option<&Path>) -> Result<String> {
        // If auto-discovery misses a temporarily removed pack, show the
        // load error and keep the last good textures until a reload succeeds.
        let Some(path) = path.or(self.root.as_deref()) else {
            return Ok("No RFD artwork pack found. Using the disc.".into());
        };
        let pack = pack::Pack::load(path).map_err(|e| format!("{} — {e}", path.display()))?;
        let count = pack.textures.len();
        let status = format!("Loaded {count} texture overrides from {}", path.display());
        self.motion = (!pack.motion.is_empty())
            .then(|| super::motion::Rules::new(pack.motion))
            .transpose()?;
        self.root = Some(path.to_owned());
        self.images = (!pack.textures.is_empty()).then(|| Arc::new(pack.textures));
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
