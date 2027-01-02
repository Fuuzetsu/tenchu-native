//! Native disc registrations and the on-disk copies owned by the port.
use crate::{
    source::archive,
    storage::{self, UserFile},
    tenchu2::discs::Discs,
};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use tenchu_assets::Result;

const GAISEN: &str = "Shinobi Gaisen";
const DARKNESS: &str = "Return from Darkness";
const KURENAI: &str = "Tenchu Kurenai (Japan)";
const TAIZEN: &str = "Tenchu Shinobi Taizen (Japan)";
const ASSASSINS: &str = "Time of the Assassins (Europe)";
const ANDROID_PATHS: [(&str, &str); 14] = [
    ("disc-path.txt", GAISEN),
    ("demo-path.txt", "Rittai Ninja Katsugeki demo (PAPX-90029)"),
    ("rnk-path.txt", "Rittai Ninja Katsugeki (Japan)"),
    ("sa-us-path.txt", "Stealth Assassins (USA)"),
    ("sa-eu-path.txt", "Stealth Assassins (Europe)"),
    ("tenchu2-japan-path.txt", "Tenchu 2 (Japan)"),
    ("tenchu2-europe-path.txt", "Tenchu 2 (Europe)"),
    ("darkness-path.txt", DARKNESS),
    ("kurenai-path.txt", KURENAI),
    ("taizen-path.txt", TAIZEN),
    ("assassins-path.txt", ASSASSINS),
    ("wrath-path.txt", "Wrath of Heaven"),
    ("tenchu2-path.txt", "Tenchu 2"),
    ("connected-disc-path.txt", "Additional disc"),
];

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(crate) struct Entry {
    pub name: &'static str,
    pub path: Option<PathBuf>,
    pub bytes: u64,
    #[serde(skip)]
    folders: Vec<PathBuf>,
}

impl Entry {
    pub fn gaisen(&self) -> bool {
        self.name == GAISEN
    }

    pub fn remove(&self) -> Result<()> {
        Library::current()?.remove(self)
    }
}

struct Preference {
    file: PathBuf,
    name: &'static str,
    path: PathBuf,
}

struct Library {
    paths: Vec<Preference>,
    t2: Discs,
    t2_file: PathBuf,
    android: Option<PathBuf>,
    cache: PathBuf,
}

fn read(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(data) => Ok(Some(data)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn folders(parent: &Path, allowed: fn(&Path) -> bool) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    match parent.symlink_metadata() {
        Ok(meta) if !meta.is_dir() => return Ok(paths),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(paths),
        Err(e) => return Err(e.to_string()),
        Ok(_) => {}
    }
    let root = parent.canonicalize().map_err(|e| e.to_string())?;
    for file in fs::read_dir(root).map_err(|e| e.to_string())? {
        let file = file.map_err(|e| e.to_string())?;
        if file.file_type().map_err(|e| e.to_string())?.is_dir() && allowed(&file.path()) {
            paths.push(file.path());
        }
    }
    paths.sort();
    Ok(paths)
}

fn android_copy(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    ["disc-", "tenchu2-disc-", "disc-import-"]
        .iter()
        .any(|prefix| {
            name.strip_prefix(prefix)
                .is_some_and(|stamp| stamp.len() == 13 && stamp.bytes().all(|b| b.is_ascii_digit()))
        })
}

fn size(root: &Path) -> io::Result<u64> {
    let mut sum = 0;
    for child in fs::read_dir(root)? {
        let child = child?;
        let kind = child.file_type()?;
        if kind.is_dir() {
            sum += size(&child.path())?;
        } else if kind.is_file() {
            sum += child.metadata()?.len();
        }
    }
    Ok(sum)
}

impl Library {
    fn current() -> Result<Self> {
        #[cfg(target_os = "android")]
        let android = Some(crate::android::data_dir()?.to_owned());
        #[cfg(not(target_os = "android"))]
        let android = None;
        let mut library = Self::load(
            android,
            UserFile::LastDisc.path()?,
            UserFile::Tenchu2.path()?,
            UserFile::Darkness.path()?,
            UserFile::Kurenai.path()?,
            UserFile::Wrath.path()?,
            archive::cache_directory()?,
        )?;
        for (kind, name) in tenchu_assets::tenchu1::Edition::ALL
            .into_iter()
            .map(|edition| (UserFile::Tenchu1(edition), edition.name()))
            .chain([(UserFile::Taizen, TAIZEN), (UserFile::Assassins, ASSASSINS)])
        {
            let file = kind.path()?;
            if let Some(data) = read(&file)? {
                let path = serde_json::from_slice(&data)
                    .map_err(|e| format!("{}: {e}", file.display()))?;
                library.paths.push(Preference { file, name, path });
            }
        }
        Ok(library)
    }

    fn load(
        android: Option<PathBuf>,
        gaisen: PathBuf,
        t2_file: PathBuf,
        darkness: PathBuf,
        kurenai: PathBuf,
        wrath: PathBuf,
        cache: PathBuf,
    ) -> Result<Self> {
        let mut paths = Vec::new();
        for (file, name) in [
            (gaisen, GAISEN),
            (wrath, "Wrath of Heaven"),
            (darkness, DARKNESS),
            (kurenai, KURENAI),
        ] {
            if let Some(data) = read(&file)? {
                let path: PathBuf = serde_json::from_slice(&data)
                    .map_err(|e| format!("{}: {e}", file.display()))?;
                paths.push(Preference { file, name, path });
            }
        }
        if let Some(root) = &android {
            for (key, name) in ANDROID_PATHS {
                let file = root.join(key);
                if let Some(data) = read(&file)? {
                    let value = std::str::from_utf8(&data)
                        .map_err(|e| e.to_string())?
                        .trim();
                    if !value.is_empty() {
                        paths.push(Preference {
                            file,
                            name,
                            path: value.into(),
                        });
                    }
                }
            }
        }
        let mut t2 = read(&t2_file)?
            .map(|data| Discs::decode(&data))
            .transpose()?
            .unwrap_or_default();
        // Android can return both /data/user/0 and /data/data for one app.
        if android.is_some() {
            for path in paths
                .iter_mut()
                .map(|pref| &mut pref.path)
                .chain(t2.entries.iter_mut().map(|(_, path)| path))
                .chain(&mut t2.selected)
            {
                if let Ok(resolved) = path.canonicalize() {
                    *path = resolved;
                }
            }
        }
        Ok(Self {
            paths,
            t2,
            t2_file,
            android,
            cache,
        })
    }

    fn entries(&self) -> Result<Vec<Entry>> {
        let mut entries = Vec::<Entry>::new();
        let mut register = |name, path: &Path| {
            if !entries.iter().any(|e| e.path.as_deref() == Some(path)) {
                entries.push(Entry {
                    name,
                    path: Some(path.into()),
                    bytes: 0,
                    folders: Vec::new(),
                });
            }
        };
        for (edition, path) in &self.t2.entries {
            register(edition.name(), path);
        }
        for pref in &self.paths {
            register(pref.name, &pref.path);
        }
        if let Some(path) = &self.t2.selected {
            register("Tenchu 2", path);
        }

        let mut dirs = folders(&self.cache, archive::installed)?;
        let mut owners = Vec::new();
        for entry in &entries {
            let path = entry.path.as_deref().unwrap();
            owners.push(locations(path, &dirs)?);
        }
        let mut external = Vec::new();
        for path in ["TENCHU_RFD_DISC", "TENCHU_WOH_DISC"]
            .into_iter()
            .filter_map(std::env::var_os)
        {
            external.extend(locations(Path::new(&path), &dirs)?);
        }
        if let Some(root) = &self.android {
            dirs.extend(folders(root, android_copy)?);
        }
        let mut unused = Entry {
            name: "Unused disc files",
            path: None,
            bytes: 0,
            folders: Vec::new(),
        };
        for dir in dirs {
            let uses = |paths: &[PathBuf]| paths.iter().any(|path| path.starts_with(&dir));
            if uses(&external) {
                continue;
            }
            let mut indices = owners.iter().enumerate().filter(|(_, paths)| uses(paths));
            let target = match (indices.next(), indices.next()) {
                (Some((index, _)), None) => &mut entries[index],
                (None, None) => &mut unused,
                _ => continue, // Shared by multiple registrations.
            };
            target.bytes += size(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            target.folders.push(dir);
        }
        if !unused.folders.is_empty() {
            entries.push(unused);
        }
        Ok(entries)
    }

    fn remove(mut self, confirmed: &Entry) -> Result<()> {
        let entry = self
            .entries()?
            .into_iter()
            .find(|item| item == confirmed)
            .ok_or("Disc storage changed. Refresh and try again.")?;
        if let Some(path) = &entry.path {
            // Clear the fallback aliases too, or a deleted disc reappears at launch.
            for pref in self.paths.iter().filter(|p| p.path == *path) {
                fs::remove_file(&pref.file).map_err(|e| format!("{}: {e}", pref.file.display()))?;
            }
            if self.t2.selected.as_ref() == Some(path)
                || self.t2.entries.iter().any(|(_, p)| p == path)
            {
                self.t2.forget(path);
                storage::atomic_write(
                    &self.t2_file,
                    &serde_json::to_vec(&self.t2).map_err(|e| e.to_string())?,
                )?;
            }
        }
        delete(entry.folders)
    }
}

fn locations(path: &Path, caches: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut paths = vec![path.to_owned()];
    if let Ok(resolved) = path.canonicalize() {
        paths.push(resolved);
    }
    paths.extend(archive::cached(path, caches)?);
    Ok(paths)
}

fn delete(dirs: Vec<PathBuf>) -> Result<()> {
    for dir in dirs {
        fs::remove_dir_all(&dir).map_err(|e| {
            format!(
                "Could not remove {}: {e}. Retry under Unused disc files.",
                dir.display()
            )
        })?;
    }
    Ok(())
}

pub(crate) fn list() -> Result<Vec<Entry>> {
    Library::current()?.entries()
}

// A replacement has already been saved. Only consider its predecessor's
// folders, and only if the current registry no longer uses them.
pub(crate) fn discard_previous(previous: &Path) {
    if !cfg!(target_os = "android") && !archive::is_archive(previous) {
        return;
    }
    let clean = || -> Result<()> {
        let Some(unused) = list()?.into_iter().find(|item| item.path.is_none()) else {
            return Ok(());
        };
        let paths = locations(previous, &unused.folders)?;
        delete(
            unused
                .folders
                .into_iter()
                .filter(|dir| paths.iter().any(|p| p.starts_with(dir)))
                .collect(),
        )
    };
    if let Err(error) = clean() {
        eprintln!("Previous disc cleanup: {error}");
    }
}

#[cfg(test)]
mod tests;
