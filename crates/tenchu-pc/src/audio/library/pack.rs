use super::*;
use crate::level_editor::custom::{Asset, FILE_LIMIT, Kind};
use std::io::{Cursor, Read, Write};
const MANIFEST: &str = "sound-pack.json";
pub const ARCHIVE_BYTES: usize = FILE_BYTES + 4 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u32,
    name: String,
    sounds: BTreeMap<String, Sound>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sound {
    #[serde(default)]
    label: String,
    #[serde(default = "yes")]
    enabled: bool,
    #[serde(default)]
    muted: bool,
    #[serde(default = "one")]
    gain: f32,
    #[serde(default)]
    selection: Selection,
    #[serde(default)]
    files: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    names: Vec<String>,
}

fn safe_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 512
        && !path.contains(['\\', ':', '\0'])
        && path
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != "..")
}

fn decode(manifest: &[u8], mut file: impl FnMut(&str) -> Result<Vec<u8>>) -> Result<Pack> {
    if manifest.len() > 1024 * 1024 {
        return Err("Sound pack manifest exceeds 1 MiB".into());
    }
    let manifest: Manifest = serde_json::from_slice(manifest).map_err(|e| e.to_string())?;
    if manifest.version != 1
        || manifest.name.is_empty()
        || manifest.name.len() > 256
        || manifest.sounds.len() > 4096
    {
        return Err("Invalid sound pack version, name or entry count".into());
    }
    let mut entries = BTreeMap::new();
    let mut assets = BTreeMap::new();
    let mut bytes = 0;
    let mut decoded = 0;
    for (id, sound) in manifest.sounds {
        if sound.files.len() > 32
            || (!sound.names.is_empty() && sound.names.len() != sound.files.len())
        {
            return Err("Invalid variant names or more than 32 sound variants".into());
        }
        let mut variants = Vec::new();
        for (index, path) in sound.files.into_iter().enumerate() {
            if !safe_path(&path) {
                return Err("Sound pack paths must stay inside the pack".into());
            }
            if !assets.contains_key(&path) {
                let data = file(&path)?;
                bytes += data.len();
                if bytes > FILE_BYTES {
                    return Err("Sound pack exceeds 128 MiB of audio".into());
                }
                let asset = Arc::new(Asset::import(
                    path.rsplit('/').next().unwrap().into(),
                    Kind::Audio,
                    data,
                )?);
                decoded += asset.clip()?.frames.len() * 4;
                if decoded > DECODED_BYTES {
                    return Err("Sound pack exceeds 256 MiB of decoded audio".into());
                }
                assets.insert(path.clone(), asset);
            }
            let mut asset = (*assets[&path]).clone();
            if let Some(name) = sound.names.get(index) {
                asset.name = name.clone();
            }
            super::super::theme::validate(&asset)?;
            variants.push(Arc::new(asset));
        }
        entries.insert(
            id,
            Entry {
                label: sound.label,
                enabled: sound.enabled,
                muted: sound.muted,
                gain: sound.gain,
                selection: sound.selection,
                variants,
            },
        );
        // Bound decoded memory during loading, before decoding the next entry.
        budget(entries.values())?;
    }
    validate_entries(&entries)?;
    Ok(Pack {
        name: manifest.name,
        enabled: true,
        directory: None,
        entries,
    })
}

pub fn from_zip(bytes: &[u8]) -> Result<Pack> {
    if bytes.len() > ARCHIVE_BYTES {
        return Err("Sound pack archive is too large".into());
    }
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    if zip.len() > 8192 {
        return Err("Too many files in sound pack".into());
    }
    let mut names = BTreeSet::new();
    for index in 0..zip.len() {
        let file = zip.by_index(index).map_err(|e| e.to_string())?;
        let name = file.name().map_err(|e| e.to_string())?.into_owned();
        if !names.insert(name.clone())
            || file.is_symlink()
            || !safe_path(name.trim_end_matches('/'))
        {
            return Err("Unsafe or duplicate sound pack path".into());
        }
    }
    let mut read_file = |name: &str, limit: usize| -> Result<Vec<u8>> {
        let file = zip.by_name(name).map_err(|e| format!("{name}: {e}"))?;
        if file.size() > limit as u64 {
            return Err(format!("{name} exceeds its size limit"));
        }
        let mut bytes = Vec::new();
        file.take(limit as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > limit {
            return Err("Sound pack file exceeds its size limit".into());
        }
        Ok(bytes)
    };
    let manifest = read_file(MANIFEST, 1024 * 1024)?;
    decode(&manifest, |path| read_file(path, FILE_LIMIT))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_path(path: &std::path::Path) -> Result<Pack> {
    if !path.is_dir() {
        return from_zip(&read(path, ARCHIVE_BYTES).map_err(|e| e.to_string())?);
    }
    let root = path.canonicalize().map_err(|e| e.to_string())?;
    let read_file = |name: &str, limit| {
        let path = root
            .join(name)
            .canonicalize()
            .map_err(|e| format!("{name}: {e}"))?;
        if !path.starts_with(&root) {
            return Err("Sound pack symlink escapes its directory".into());
        }
        read(&path, limit).map_err(|e| e.to_string())
    };
    let manifest = read_file(MANIFEST, 1024 * 1024)?;
    decode(&manifest, |p| read_file(p, FILE_LIMIT))
}

pub fn export(entries: &BTreeMap<String, Entry>, name: &str) -> Result<Vec<u8>> {
    validate_entries(entries)?;
    let mut files = BTreeMap::new();
    let sounds = entries
        .iter()
        .map(|(id, e)| {
            let paths = e
                .variants
                .iter()
                .map(|a| {
                    let extension = a
                        .name
                        .rsplit('.')
                        .next()
                        .unwrap_or("audio")
                        .to_ascii_lowercase();
                    let extension = match extension.as_str() {
                        "wav" | "ogg" | "mp3" | "flac" => extension.as_str(),
                        _ => "audio",
                    };
                    let path = format!("audio/{}.{}", a.id(), extension);
                    files.insert(path.clone(), a);
                    path
                })
                .collect();
            (
                id.clone(),
                Sound {
                    label: e.label.clone(),
                    enabled: e.enabled,
                    muted: e.muted,
                    gain: e.gain,
                    selection: e.selection,
                    files: paths,
                    names: e.variants.iter().map(|a| a.name.clone()).collect(),
                },
            )
        })
        .collect();
    let manifest = serde_json::to_vec_pretty(&Manifest {
        version: 1,
        name: name.into(),
        sounds,
    })
    .map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file(MANIFEST, options)
        .map_err(|e| e.to_string())?;
    zip.write_all(&manifest).map_err(|e| e.to_string())?;
    for (path, asset) in files {
        zip.start_file(path, options).map_err(|e| e.to_string())?;
        zip.write_all(asset.encoded()).map_err(|e| e.to_string())?;
    }
    let bytes = zip.finish().map_err(|e| e.to_string())?.into_inner();
    if bytes.len() > ARCHIVE_BYTES {
        return Err("Exported sound pack is too large".into());
    }
    Ok(bytes)
}
