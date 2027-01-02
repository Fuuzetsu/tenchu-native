use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    fs,
    io::Write,
    sync::atomic::{AtomicU64, Ordering},
};
use tenchu_assets::Result;
use tenchu_core::progress::save::Save;

pub(crate) fn launcher_data() -> Option<PathBuf> {
    std::env::var_os("RECOMPLAUNCHER_DATA")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn cache_path(variable: &str, folder: &str) -> Result<PathBuf> {
    if let Some(root) = launcher_data() {
        return Ok(root.join("cache").join(folder));
    }
    if let Some(path) = std::env::var_os(variable) {
        return Ok(path.into());
    }
    Ok(cache_directory()?.join(folder))
}

#[cfg(not(target_arch = "wasm32"))]
fn cache_directory() -> Result<PathBuf> {
    #[cfg(target_os = "android")]
    let root = crate::android::data_dir()?.join("cache");
    #[cfg(not(target_os = "android"))]
    let root = if cfg!(target_os = "windows") {
        std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("APPDATA"))
            .map(PathBuf::from)
    } else if let Some(root) = std::env::var_os("XDG_CACHE_HOME") {
        Some(root.into())
    } else {
        std::env::var_os("HOME").map(|root| {
            PathBuf::from(root).join(if cfg!(target_os = "macos") {
                "Library/Caches"
            } else {
                ".cache"
            })
        })
    }
    .ok_or("Cannot find the cache directory; use an unpacked disc/artwork folder")?;
    application_directory(&root)
}

#[cfg(not(target_arch = "wasm32"))]
fn application_directory(root: &Path) -> Result<PathBuf> {
    let current = root.join("tenchu-native");
    let legacy = root.join("tenchu-shinobi-gaisen-pc");
    for path in [&current, &legacy] {
        if path
            .try_exists()
            .map_err(|error| format!("{}: {error}", path.display()))?
        {
            return Ok(path.to_owned());
        }
    }
    Ok(current)
}

pub struct Storage {
    path: PathBuf,
}

pub enum UserFile {
    #[cfg(not(target_arch = "wasm32"))]
    CrashReports,
    #[cfg(not(target_arch = "wasm32"))]
    Artwork,
    Progress,
    Settings,
    Presets,
    Controls,
    ControllerBackend,
    Randomizer,
    #[cfg(not(target_arch = "wasm32"))]
    Tenchu2Randomizer,
    #[cfg(not(target_arch = "wasm32"))]
    DarknessRandomizer,
    #[cfg(not(target_arch = "wasm32"))]
    KurenaiRandomizer,
    #[cfg(not(target_arch = "wasm32"))]
    DarknessWaves,
    #[cfg(not(target_arch = "wasm32"))]
    DarknessMusic,
    #[cfg(not(target_arch = "wasm32"))]
    KurenaiMusic,
    #[cfg(not(target_arch = "wasm32"))]
    KurenaiSounds,
    Trials,
    Studio,
    SandboxMusic,
    CombatSounds,
    SoundLibrary,
    Tatsumaru,
    WangXiaohai,
    #[cfg(not(target_arch = "wasm32"))]
    States,
    #[cfg(not(target_arch = "wasm32"))]
    LastDisc,
    #[cfg(not(target_arch = "wasm32"))]
    Tenchu2,
    #[cfg(not(target_arch = "wasm32"))]
    Tenchu1(tenchu_assets::tenchu1::Edition),
    #[cfg(not(target_arch = "wasm32"))]
    Darkness,
    #[cfg(not(target_arch = "wasm32"))]
    Kurenai,
    #[cfg(not(target_arch = "wasm32"))]
    Taizen,
    #[cfg(not(target_arch = "wasm32"))]
    Assassins,
    #[cfg(not(target_arch = "wasm32"))]
    TaizenProgress,
    #[cfg(not(target_arch = "wasm32"))]
    TaizenSettings,

    #[cfg(not(target_arch = "wasm32"))]
    Wrath,
    #[cfg(not(target_arch = "wasm32"))]
    Tenchu2Progress,
    #[cfg(not(target_arch = "wasm32"))]
    DarknessProgress,
    #[cfg(not(target_arch = "wasm32"))]
    KurenaiProgress,
    #[cfg(not(target_arch = "wasm32"))]
    FatalShadowsSubtitles,
    #[cfg(not(target_arch = "wasm32"))]
    LaunchTitle,
}

impl UserFile {
    pub fn path(self) -> Result<PathBuf> {
        #[cfg(target_arch = "wasm32")]
        return Ok(match self {
            Self::Progress => "progress.sav",
            Self::Settings => "settings.json",
            Self::Presets => "presets.json",
            Self::Controls => "controls.json",
            Self::ControllerBackend => "controller-backend.json",
            Self::Randomizer => "randomizer.json",
            Self::Trials => "trials.json",
            Self::Studio => "level-studio.json",
            Self::SandboxMusic => "sandbox-music.json",
            Self::CombatSounds => "combat-sounds.json",
            Self::SoundLibrary => "sound-library.json",
            Self::Tatsumaru => "tatsumaru.t2moves",
            Self::WangXiaohai => "wang-xiaohai.t2moves",
        }
        .into());
        #[cfg(not(target_arch = "wasm32"))]
        self.native_path()
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn native_path(self) -> Result<PathBuf> {
        let (name, override_env, xdg, fallback) = match self {
            Self::CrashReports => (
                "crash-reports",
                "TENCHU_CRASH_DIR",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::Artwork => (
                "artwork",
                "TENCHU_ARTWORK_DOWNLOADS",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::Progress => (
                "progress.sav",
                "TENCHU_SAVE",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::Settings => (
                "settings.json",
                "TENCHU_SETTINGS",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Presets => (
                "presets.json",
                "TENCHU_PRESETS",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::ControllerBackend => (
                "controller-backend.json",
                "TENCHU_CONTROLLER_BACKEND",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Controls => (
                "controls.json",
                "TENCHU_CONTROLS",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Randomizer => (
                "randomizer.json",
                "TENCHU_RANDOMIZER",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::DarknessWaves => (
                "rfd-waves.json",
                "TENCHU_RFD_WAVES",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::KurenaiMusic => (
                "kurenai-music.json",
                "TENCHU_KURENAI_MUSIC",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::KurenaiSounds => (
                "kurenai-sounds.json",
                "TENCHU_KURENAI_SOUNDS",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::DarknessMusic => (
                "rfd-music.json",
                "TENCHU_RFD_MUSIC",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::KurenaiRandomizer => (
                "kurenai-randomizer.json",
                "TENCHU_KURENAI_RANDOMIZER",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::DarknessRandomizer => (
                "rfd-randomizer.json",
                "TENCHU_RFD_RANDOMIZER",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Tenchu2Randomizer => (
                "tenchu2-randomizer.json",
                "TENCHU_T2_RANDOMIZER",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Trials => (
                "trials.json",
                "TENCHU_TRIALS",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::Studio => (
                "level-studio.json",
                "TENCHU_STUDIO",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::SandboxMusic => (
                "sandbox-music.json",
                "TENCHU_SANDBOX_MUSIC",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::CombatSounds => (
                "combat-sounds.json",
                "TENCHU_COMBAT_SOUNDS",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::SoundLibrary => (
                "sound-library.json",
                "TENCHU_SOUND_LIBRARY",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::Tatsumaru => (
                "tatsumaru.t2moves",
                "TENCHU_T2_MOVES",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::WangXiaohai => (
                "wang-xiaohai.t2moves",
                "TENCHU_WANG_MOVES",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::States => ("states", "TENCHU_STATES", "XDG_DATA_HOME", ".local/share"),
            Self::LastDisc => (
                "last-disc.json",
                "TENCHU_LAST_DISC",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Tenchu1(tenchu_assets::tenchu1::Edition::Demo) => (
                "demo-disc.json",
                "TENCHU_DEMO_CONFIG",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Tenchu1(tenchu_assets::tenchu1::Edition::Rittai) => (
                "rittai-disc.json",
                "TENCHU_RNK_CONFIG",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Tenchu1(tenchu_assets::tenchu1::Edition::StealthAssassinsUs) => (
                "stealth-assassins-us-disc.json",
                "TENCHU_SA_US_CONFIG",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Tenchu1(tenchu_assets::tenchu1::Edition::StealthAssassinsEurope) => (
                "stealth-assassins-eu-disc.json",
                "TENCHU_SA_EU_CONFIG",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Tenchu2 => (
                "tenchu2-disc.json",
                "TENCHU_T2_CONFIG",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Wrath => (
                "wrath-disc.json",
                "TENCHU_WOH_CONFIG",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Darkness => (
                "darkness-disc.json",
                "TENCHU_RFD_CONFIG",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Taizen => (
                "taizen-disc.json",
                "TENCHU_TAIZEN_CONFIG",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Assassins => (
                "assassins-disc.json",
                "TENCHU_ASSASSINS_CONFIG",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::TaizenProgress => (
                "taizen.sav",
                "TENCHU_TAIZEN_SAVE",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::TaizenSettings => (
                "taizen.json",
                "TENCHU_TAIZEN_SETTINGS",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Kurenai => (
                "kurenai-disc.json",
                "TENCHU_KURENAI_CONFIG",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::FatalShadowsSubtitles => (
                "fatal-shadows-subtitles.bin",
                "TENCHU_FATAL_SHADOWS_SUBTITLES",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            #[cfg(not(target_arch = "wasm32"))]
            Self::KurenaiProgress => (
                "tenchu-kurenai.sav",
                "TENCHU_KURENAI_SAVE",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::DarknessProgress => (
                "return-from-darkness.sav",
                "TENCHU_RFD_SAVE",
                "XDG_DATA_HOME",
                ".local/share",
            ),
            Self::LaunchTitle => (
                "launch-title",
                "TENCHU_LAUNCH_TITLE",
                "XDG_CONFIG_HOME",
                ".config",
            ),
            Self::Tenchu2Progress => (
                "tenchu2-jp-progress.json",
                "TENCHU_T2_SAVE",
                "XDG_DATA_HOME",
                ".local/share",
            ),
        };
        if let Some(root) = launcher_data() {
            // Keep campaign catalogs and their sidecars with the game the
            // launcher backs up. Settings and disc registrations are shared.
            let directory = match self {
                Self::Progress | Self::Randomizer | Self::Trials => "saves/gaisen",
                Self::Tenchu2Progress | Self::Tenchu2Randomizer => "saves/tenchu2",
                Self::DarknessProgress | Self::DarknessRandomizer => "saves/rfd",
                Self::TaizenProgress => "saves/taizen",
                Self::KurenaiProgress | Self::KurenaiRandomizer => "saves/kurenai",
                _ => "",
            };
            return Ok(root.join(directory).join(name));
        }
        if let Some(path) = std::env::var_os(override_env) {
            return Ok(path.into());
        }
        #[cfg(target_os = "android")]
        let root = {
            let _ = (xdg, fallback);
            crate::android::data_dir()?.to_owned()
        };
        #[cfg(not(target_os = "android"))]
        let root = if let Some(path) = std::env::var_os(xdg) {
            PathBuf::from(path)
        } else if cfg!(target_os = "windows") {
            PathBuf::from(
                std::env::var_os("APPDATA")
                    .ok_or_else(|| format!("Set APPDATA or {override_env}"))?,
            )
        } else {
            PathBuf::from(
                std::env::var_os("HOME").ok_or_else(|| format!("Set HOME or {override_env}"))?,
            )
            .join(if cfg!(target_os = "macos") {
                "Library/Application Support"
            } else {
                fallback
            })
        };
        Ok(application_directory(&root)?.join(name))
    }
}

impl Storage {
    #[cfg(test)]
    pub(crate) fn temporary() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static SERIAL: AtomicUsize = AtomicUsize::new(0);
        Self {
            path: std::env::temp_dir().join(format!(
                "tenchu-test-progress-{}-{}.sav",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            )),
        }
    }

    pub fn new() -> Result<Self> {
        Ok(Self {
            path: crate::campaign_saves::Catalog::active_path(UserFile::Progress.path()?)?,
        })
    }

    pub fn at(path: PathBuf) -> Self {
        Self { path }
    }

    pub(crate) fn patrol_scores(&self, edition: tenchu_assets::tenchu1::Edition) -> Result<Self> {
        use tenchu_assets::tenchu1::Edition;
        let suffix = match edition {
            Edition::StealthAssassinsUs | Edition::StealthAssassinsEurope => "sa-scores",
            Edition::Rittai => "rittai-scores",
            Edition::Demo => return Err("The demo has no campaign patrols".into()),
        };
        Ok(Self::at(self.path.with_added_extension(suffix)))
    }

    pub(crate) fn load_patrols(
        &self,
        edition: tenchu_assets::tenchu1::Edition,
    ) -> Result<crate::campaign::Patrols> {
        let save = self.patrol_scores(edition)?.load()?.unwrap_or_default();
        Ok(crate::campaign::Patrols {
            edition,
            progress: save.progress,
            pending: false,
        })
    }

    pub fn load(&self) -> Result<Option<Save>> {
        match read(&self.path) {
            Ok(bytes) => Save::decode(&bytes)
                .map(Some)
                .map_err(|e| format!("{}: {e}", self.path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", self.path.display())),
        }
    }

    pub fn write(&self, save: &Save) -> Result<()> {
        atomic_write(&self.path, &save.encode())?;
        println!("Saved {}", self.path.display());
        Ok(())
    }
}

pub fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    #[cfg(target_arch = "wasm32")]
    return crate::web::read_saved(path);
    #[cfg(not(target_arch = "wasm32"))]
    fs::read(path)
}

#[cfg(target_arch = "wasm32")]
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    crate::web::write_saved(path, bytes)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let directory = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(std::path::Path::new("."));
    fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    let (temporary, mut file) = loop {
        let sequence = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
        let temporary = directory.join(format!(".tenchu-{}-{sequence}.tmp", std::process::id()));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => break (temporary, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("Save {}: {error}", path.display())),
        }
    };
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = result.and_then(|()| replace_file(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result.map_err(|e| format!("Save {}: {e}", path.display()))
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn replace_file(source: &Path, destination: &Path) -> std::io::Result<()> {
    // Windows can briefly deny replacement while another writer finishes renaming.
    #[cfg(target_os = "windows")]
    for delay in [1, 2, 4, 8, 16] {
        match fs::rename(source, destination) {
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
                std::thread::sleep(std::time::Duration::from_millis(delay));
            }
            result => return result,
        }
    }
    fs::rename(source, destination)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renamed_app_keeps_legacy_campaigns_together_and_prefers_new_data() {
        let root = Storage::temporary().path.with_extension("rename");
        let current = root.join("tenchu-native");
        let legacy = root.join("tenchu-shinobi-gaisen-pc");
        assert_eq!(application_directory(&root).unwrap(), current);

        let base = legacy.join("progress.sav");
        let mut save = Save::default();
        save.progress.stock[0][1] = 42;
        Storage::at(base.clone()).write(&save).unwrap();
        let mut catalog = crate::campaign_saves::Catalog::load(base.clone()).unwrap();
        let id = catalog.create("Existing campaign", Some(0)).unwrap();
        catalog.select(id).unwrap();
        fs::remove_file(&base).unwrap();
        atomic_write(&legacy.join("settings.json"), b"existing settings").unwrap();

        let directory = application_directory(&root).unwrap();
        let selected =
            crate::campaign_saves::Catalog::active_path(directory.join("progress.sav")).unwrap();
        let storage = Storage::at(selected);
        assert_eq!(storage.load().unwrap(), Some(save.clone()));
        assert_eq!(
            read(&directory.join("settings.json")).unwrap(),
            b"existing settings"
        );
        save.progress.stock[0][1] = 43;
        storage.write(&save).unwrap();
        assert_eq!(
            Storage::at(catalog.path(id).unwrap()).load().unwrap(),
            Some(save.clone())
        );
        assert!(!current.exists());

        Storage::at(current.join("progress.sav"))
            .write(&Save::default())
            .unwrap();
        let directory = application_directory(&root).unwrap();
        assert_eq!(
            Storage::at(directory.join("progress.sav")).load().unwrap(),
            Some(Save::default())
        );
        assert_eq!(storage.load().unwrap(), Some(save));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn replaces_a_complete_save_and_reports_corruption() {
        let directory = std::env::temp_dir().join(format!(
            "tenchu-save-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let storage = Storage {
            path: directory.join("nested/progress.sav"),
        };
        assert!(storage.load().unwrap().is_none());
        let mut save = Save::default();
        storage.write(&save).unwrap();
        let sibling = storage.path.with_extension("tmp");
        fs::write(&sibling, b"unrelated file").unwrap();
        save.progress.stock[0][1] = 42;
        storage.write(&save).unwrap();
        assert_eq!(storage.load().unwrap().unwrap(), save);
        assert_eq!(fs::read(&sibling).unwrap(), b"unrelated file");

        let barrier = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            for count in 0..8 {
                let barrier = &barrier;
                let path = &storage.path;
                let mut candidate = save.clone();
                candidate.progress.stock[0][1] = count;
                scope.spawn(move || {
                    barrier.wait();
                    atomic_write(path, &candidate.encode()).unwrap();
                });
            }
        });
        let loaded = storage.load().unwrap().unwrap();
        assert!(loaded.progress.stock[0][1] < 8);
        save.progress.stock[0][1] = loaded.progress.stock[0][1];
        assert_eq!(loaded, save);
        assert_eq!(fs::read(&sibling).unwrap(), b"unrelated file");

        let parent = storage.path.parent().unwrap();
        assert!(atomic_write(parent, b"cannot replace a directory").is_err());
        assert_eq!(
            fs::read_dir(parent).unwrap().count(),
            2,
            "successful writes must consume their temporary files"
        );
        assert_eq!(
            fs::read_dir(&directory).unwrap().count(),
            1,
            "failed writes must remove their temporary file"
        );
        fs::write(&storage.path, b"truncated").unwrap();
        assert!(storage.load().unwrap_err().contains("Truncated"));
        fs::remove_dir_all(directory).unwrap();
    }
}
