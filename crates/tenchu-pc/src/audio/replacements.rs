mod editor;
pub(crate) use editor::{Editor, Event};

use crate::level_editor::custom::{Asset, FILE_LIMIT, Kind};
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::Arc};
use tenchu_assets::{Result, audio::stream::Clip};

const VERSION: u32 = 1;
const STORE_LIMIT: usize = 3 * FILE_LIMIT.div_ceil(3) * 4 + 4096;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    Block,
    Clash,
    NativeMusic,
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Replacements {
    block: Option<Arc<Asset>>,
    clash: Option<Arc<Asset>>,
    #[serde(default)]
    native_music: Option<Arc<Asset>>,
}

#[derive(Serialize, Deserialize)]
struct Stored {
    version: u32,
    #[serde(flatten)]
    sounds: Replacements,
}

impl Replacements {
    fn asset(&self, sound: Slot) -> &Option<Arc<Asset>> {
        match sound {
            Slot::Block => &self.block,
            Slot::Clash => &self.clash,
            Slot::NativeMusic => &self.native_music,
        }
    }

    fn set(&mut self, sound: Slot, asset: Option<Arc<Asset>>) {
        *match sound {
            Slot::Block => &mut self.block,
            Slot::Clash => &mut self.clash,
            Slot::NativeMusic => &mut self.native_music,
        } = asset;
    }

    pub fn clips(&self) -> [Option<Arc<Clip>>; 2] {
        [&self.block, &self.clash].map(|asset| asset.as_ref().and_then(|a| a.clip().ok()))
    }

    pub fn native_music(&self) -> Option<Arc<Clip>> {
        self.native_music.as_ref().and_then(|a| a.clip().ok())
    }

    fn validate(&self) -> Result<()> {
        for asset in [&self.block, &self.clash, &self.native_music]
            .into_iter()
            .flatten()
        {
            super::theme::validate(asset)?;
        }
        Ok(())
    }

    pub fn load(path: &Path) -> (Self, Option<String>) {
        let load = || -> Result<Self> {
            let bytes = match read(path) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Ok(Self::default());
                }
                Err(error) => return Err(error.to_string()),
            };
            let stored: Stored = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            if stored.version != VERSION {
                return Err("Unsupported custom audio preferences".into());
            }
            stored.sounds.validate()?;
            Ok(stored.sounds)
        };
        match load() {
            Ok(sounds) => (sounds, None),
            Err(error) => (
                Self::default(),
                Some(format!(
                    "Custom audio unavailable; using the disc sounds: {error}"
                )),
            ),
        }
    }

    fn save(&self, path: &Path) -> Result<()> {
        self.validate()?;
        let bytes = serde_json::to_vec(&Stored {
            version: VERSION,
            sounds: self.clone(),
        })
        .map_err(|e| e.to_string())?;
        if bytes.len() > STORE_LIMIT {
            return Err("Custom audio preferences are too large".into());
        }
        crate::storage::atomic_write(path, &bytes)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(STORE_LIMIT as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > STORE_LIMIT {
        return Err(std::io::Error::other(
            "Custom audio preferences are too large",
        ));
    }
    Ok(bytes)
}

#[cfg(target_arch = "wasm32")]
fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    let bytes = crate::storage::read(path)?;
    if bytes.len() > STORE_LIMIT {
        return Err(std::io::Error::other(
            "Custom audio preferences are too large",
        ));
    }
    Ok(bytes)
}

pub(crate) fn load() -> (Replacements, Option<String>) {
    match crate::storage::UserFile::CombatSounds.path() {
        Ok(path) => Replacements::load(&path),
        Err(error) => (Replacements::default(), Some(error)),
    }
}

#[cfg(test)]
mod tests;
