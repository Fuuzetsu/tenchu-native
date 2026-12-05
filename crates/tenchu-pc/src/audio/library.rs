pub(crate) mod editor;
mod pack;

use crate::{level_editor::custom::Asset, storage::UserFile};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex, OnceLock},
};
use tenchu_assets::Result;
use tenchu_audio::library::{Library, Rule, Selection, Shared};

const FILE_BYTES: usize = 128 * 1024 * 1024;
const DECODED_BYTES: usize = 256 * 1024 * 1024;
const STORE_BYTES: usize = FILE_BYTES.div_ceil(3) * 4 + 4 * 1024 * 1024;
fn yes() -> bool {
    true
}
fn one() -> f32 {
    1.0
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Entry {
    pub label: String,
    pub enabled: bool,
    pub muted: bool,
    pub gain: f32,
    pub selection: Selection,
    pub variants: Vec<Arc<Asset>>,
}
impl Default for Entry {
    fn default() -> Self {
        Self {
            label: String::new(),
            enabled: true,
            muted: false,
            gain: 1.0,
            selection: Selection::Random,
            variants: Vec::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub name: String,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub entries: BTreeMap<String, Entry>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    version: u32,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub entries: BTreeMap<String, Entry>,
    #[serde(default)]
    pub packs: Vec<Pack>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            version: 1,
            enabled: true,
            entries: BTreeMap::new(),
            packs: Vec::new(),
        }
    }
}

pub fn runtime() -> Shared {
    static RUNTIME: OnceLock<Shared> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            let (preferences, notice) = Preferences::load();
            let (entries, warnings) = preferences.effective();
            if !notice.is_empty() {
                eprintln!("{notice}");
            }
            if !warnings.is_empty() {
                eprintln!("{warnings}");
            }
            let mut library = Library::default();
            match rules(&entries) {
                Ok(rules) => library.install(preferences.enabled, rules),
                Err(error) => eprintln!("Sound library unavailable; using original audio: {error}"),
            }
            Arc::new(Mutex::new(library))
        })
        .clone()
}

impl Preferences {
    pub fn load() -> (Self, String) {
        let load = || -> Result<Self> {
            let path = UserFile::SoundLibrary.path()?;
            let bytes = match read(&path, STORE_BYTES) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Ok(Self::default());
                }
                Err(error) => return Err(error.to_string()),
            };
            let mut prefs: Self = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            share_assets(
                prefs
                    .entries
                    .values_mut()
                    .chain(prefs.packs.iter_mut().flat_map(|p| p.entries.values_mut())),
            );
            prefs.validate()?;
            Ok(prefs)
        };
        match load() {
            Ok(p) => {
                #[cfg(not(target_arch = "wasm32"))]
                let mut p = p;
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(path) = std::env::var_os("TENCHU_SOUND_PACK") {
                    let path = path.to_string_lossy().into_owned();
                    if !p.packs.iter().any(|p| p.directory.as_ref() == Some(&path)) {
                        p.packs.push(Pack {
                            name: "Environment sound pack".into(),
                            enabled: true,
                            directory: Some(path),
                            entries: BTreeMap::new(),
                        });
                    }
                }
                (p, String::new())
            }
            Err(error) => (
                Self::default(),
                format!("Sound preferences unavailable; using original audio: {error}"),
            ),
        }
    }

    fn validate(&self) -> Result<()> {
        if self.version != 1 || self.packs.len() > 16 {
            return Err("Unsupported sound preferences or more than 16 packs".into());
        }
        let mut all = self.entries.clone();
        for (i, pack) in self.packs.iter().enumerate() {
            if pack.name.len() > 256 || pack.directory.as_ref().is_some_and(|p| p.len() > 4096) {
                return Err("Sound pack name/path is too long".into());
            }
            validate_entries(&pack.entries)?;
            for (id, entry) in &pack.entries {
                all.insert(format!("{i}:{id}"), entry.clone());
            }
        }
        validate_entries(&self.entries)?;
        budget(all.values())
    }

    pub fn effective(&self) -> (BTreeMap<String, Entry>, String) {
        let mut entries = BTreeMap::new();
        let mut warnings = Vec::new();
        for pack in self.packs.iter().filter(|p| p.enabled) {
            let loaded: Result<BTreeMap<String, Entry>> = match &pack.directory {
                #[cfg(not(target_arch = "wasm32"))]
                Some(path) => pack::load_path(std::path::Path::new(path)).map(|p| p.entries),
                #[cfg(target_arch = "wasm32")]
                Some(_) => Err("Import the pack ZIP in this browser".into()),
                None => Ok(pack.entries.clone()),
            };
            match loaded {
                Ok(pack_entries) => {
                    let mut next = entries.clone();
                    next.extend(pack_entries);
                    match validate_entries(&next) {
                        Ok(()) => entries = next,
                        Err(error) => warnings.push(format!("{}: {error}", pack.name)),
                    }
                }
                Err(error) => warnings.push(format!("{}: {error}", pack.name)),
            }
        }
        entries.extend(self.entries.clone());
        share_assets(entries.values_mut());
        (entries, warnings.join("\n"))
    }

    pub fn install(&self) -> Result<String> {
        self.validate()?;
        let (entries, warnings) = self.effective();
        let rules = rules(&entries)?;
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if bytes.len() > STORE_BYTES {
            return Err("Sound preferences exceed their storage limit".into());
        }
        crate::storage::atomic_write(&UserFile::SoundLibrary.path()?, &bytes)?;
        runtime().lock().unwrap().install(self.enabled, rules);
        Ok(warnings)
    }
}

fn share_assets<'a>(entries: impl Iterator<Item = &'a mut Entry>) {
    let mut assets = BTreeMap::<String, Arc<Asset>>::new();
    for asset in entries.flat_map(|e| &mut e.variants) {
        if let Some(previous) = assets.get(asset.id()) {
            Arc::make_mut(asset).reuse_payload(previous);
        } else {
            assets.insert(asset.id().into(), asset.clone());
        }
    }
}

fn budget<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Result<()> {
    let mut assets = BTreeSet::new();
    let (mut bytes, mut decoded) = (0, 0);
    for asset in entries.into_iter().flat_map(|e| &e.variants) {
        if asset.kind != crate::level_editor::custom::Kind::Audio
            || asset.name.is_empty()
            || asset.name.len() > 512
        {
            return Err("Sound variants need audio files and names of 1–512 bytes".into());
        }
        if assets.insert(asset.id()) {
            super::theme::validate(asset)?;
            bytes += asset.bytes();
            decoded += asset.clip()?.frames.len() * 4;
            if bytes > FILE_BYTES || decoded > DECODED_BYTES {
                return Err("Sound library exceeds 128 MiB of files or 256 MiB decoded; shorten tracks or disable packs".into());
            }
        }
    }
    Ok(())
}

fn validate_entries(entries: &BTreeMap<String, Entry>) -> Result<()> {
    if entries.len() > 4096 {
        return Err("A sound library supports up to 4096 entries".into());
    }
    for (id, e) in entries {
        if !tenchu_audio::library::valid_id(id)
            || e.label.len() > 256
            || e.variants.len() > 32
            || !e.gain.is_finite()
            || !(0.0..=4.0).contains(&e.gain)
        {
            return Err("Invalid sound ID, label, volume or more than 32 variants".into());
        }
    }
    budget(entries.values())
}

fn rules(entries: &BTreeMap<String, Entry>) -> Result<BTreeMap<String, Rule>> {
    validate_entries(entries)?;
    entries
        .iter()
        .map(|(id, e)| {
            Ok((
                id.clone(),
                Rule {
                    clips: if e.enabled {
                        e.variants.iter().map(|a| a.clip()).collect::<Result<_>>()?
                    } else {
                        Vec::new()
                    },
                    gain: e.gain,
                    muted: e.enabled && e.muted,
                    selection: e.selection,
                },
            ))
        })
        .collect()
}

pub(crate) fn read(path: &std::path::Path, limit: usize) -> std::io::Result<Vec<u8>> {
    #[cfg(not(target_arch = "wasm32"))]
    let bytes = {
        use std::io::Read;
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take(limit as u64 + 1)
            .read_to_end(&mut bytes)?;
        bytes
    };
    #[cfg(target_arch = "wasm32")]
    let bytes = crate::storage::read(path)?;
    if bytes.len() > limit {
        return Err(std::io::Error::other("Sound file exceeds its size limit"));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests;
