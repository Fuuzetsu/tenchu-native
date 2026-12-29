use super::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicUsize, Ordering};
use tenchu_assets::tenchu2::Edition;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let base = std::env::temp_dir().join(format!(
            "tenchu-disc-storage-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&base).unwrap();
        Self(base.canonicalize().unwrap())
    }

    fn file(&self, name: &str, data: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, data).unwrap();
        path
    }

    fn json(&self, name: &str, value: serde_json::Value) {
        self.file(name, &serde_json::to_vec(&value).unwrap());
    }

    fn library(&self) -> Library {
        Library::load(
            Some(self.0.clone()),
            self.0.join("last-disc.json"),
            self.0.join("tenchu2-disc.json"),
            self.0.join("darkness-disc.json"),
            self.0.join("kurenai-disc.json"),
            self.0.join("wrath-disc.json"),
            self.0.join("cache/discs"),
        )
        .unwrap()
    }

    fn remove(&self, path: Option<&Path>) -> u64 {
        let library = self.library();
        let entry = library
            .entries()
            .unwrap()
            .into_iter()
            .find(|item| item.path.as_deref() == path)
            .unwrap();
        library.remove(&entry).unwrap();
        entry.bytes
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn android_iso_and_folder_cleanup_preserves_originals_and_other_imports() {
    let f = Fixture::new();
    let original = f.file("Download/disc.iso", b"original");
    let iso = f.file("tenchu2-disc-1777777777777/disc.iso", b"original");
    f.json("darkness-disc.json", json!(iso));
    for alias in ["darkness-path.txt", "connected-disc-path.txt"] {
        f.file(alias, iso.to_str().unwrap().as_bytes());
    }
    let cue = f.file("disc-1777777777778/disc.cue", b"cue");
    let track = f.file("disc-1777777777778/track.bin", b"track");
    f.file("disc-path.txt", cue.to_str().unwrap().as_bytes());
    let keep = [
        "tenchu-hd.tar.zst",
        "tenchu-native/progress.sav",
        "tenchu-native/settings.json",
        "cache/packs/content/hd",
    ]
    .map(|file| f.file(file, b"keep"));
    assert_eq!(f.library().entries().unwrap().len(), 2);
    assert_eq!(f.remove(Some(&iso)), 8);
    for name in [
        "darkness-disc.json",
        "darkness-path.txt",
        "connected-disc-path.txt",
        "tenchu2-disc-1777777777777",
    ] {
        assert!(!f.0.join(name).exists(), "{name}");
    }
    assert!(cue.exists() && track.exists());
    assert_eq!(f.remove(Some(&cue)), 8);
    assert!(!track.exists() && !f.0.join("disc-path.txt").exists());
    assert!(f.library().entries().unwrap().is_empty());
    assert_eq!(fs::read(original).unwrap(), b"original");
    for file in keep {
        assert_eq!(fs::read(file).unwrap(), b"keep");
    }
}

#[test]
fn removing_selected_edition_preserves_cinematics_and_the_other_disc() {
    let f = Fixture::new();
    let japan = f.file("tenchu2-disc-1777777777777/game.cue", b"jp");
    let europe = f.file("tenchu2-disc-1777777777778/game.cue", b"eu");
    f.json(
        "tenchu2-disc.json",
        json!({
            "entries":[["Japan",japan],["Europe",europe]],"selected":japan,"english_cinematics":true
        }),
    );
    for key in [
        "tenchu2-japan-path.txt",
        "tenchu2-path.txt",
        "connected-disc-path.txt",
    ] {
        f.file(key, japan.to_str().unwrap().as_bytes());
    }
    f.file(
        "tenchu2-europe-path.txt",
        europe.to_str().unwrap().as_bytes(),
    );
    assert_eq!(f.remove(Some(&japan)), 2);
    let current = f.library();
    assert_eq!(current.t2.entries, [(Edition::Europe, europe.clone())]);
    assert_eq!(current.t2.selected.as_ref(), Some(&europe));
    assert!(current.paths.iter().all(|p| p.path == europe));
    assert!(europe.exists() && !japan.exists());
    f.remove(Some(&europe));
    let saved = serde_json::to_value(f.library().t2).unwrap();
    assert_eq!(saved["english_cinematics"], true);
    assert!(saved["selected"].is_null());
    assert!(f.library().entries().unwrap().is_empty());
}

#[test]
fn a_nested_archive_is_reclaimed_only_after_its_last_reference() {
    let f = Fixture::new();
    let archive = f.file("Download/game.zip", b"archive");
    let id = format!("{:x}", Sha256::digest(b"archive"));
    let root = format!("cache/discs/{id}");
    f.file(&format!("{root}/.tenchu-disc-ready"), b"tracks/main.cue");
    let cue = f.file(&format!("{root}/tracks/main.cue"), b"cue");
    let track = f.file(&format!("{root}/tracks/game.bin"), b"game");
    f.json("last-disc.json", json!(archive));
    f.file("tenchu2-path.txt", cue.to_str().unwrap().as_bytes());
    assert_eq!(f.remove(Some(&archive)), 0);
    assert!(track.is_file());
    assert!(f.remove(Some(&cue)) > 0);
    assert!(!f.0.join(root).exists());
    assert_eq!(fs::read(archive).unwrap(), b"archive");
}

#[test]
fn raw_and_missing_legacy_paths_can_be_forgotten_without_deleting_user_data() {
    let f = Fixture::new();
    let iso = f.file("Downloads/darkness.iso", b"user-owned");
    f.json("darkness-disc.json", json!(iso));
    let missing = f.0.join("old/absent.cue");
    f.json("tenchu2-disc.json", json!(missing));
    assert_eq!(f.remove(Some(&missing)), 0);
    assert_eq!(f.remove(Some(&iso)), 0);
    assert_eq!(fs::read(iso).unwrap(), b"user-owned");
    assert!(f.library().entries().unwrap().is_empty());
}

#[test]
fn orphan_cleanup_rechecks_ownership_and_rejects_lookalikes() {
    let f = Fixture::new();
    let orphan = f.file("disc-1777777777777/orphan.cue", b"copy");
    let unmarked = f.file(&format!("cache/discs/{}/user.iso", "a".repeat(64)), b"user");
    let custom = f.file("disc-personal/user.iso", b"user");
    let incomplete = f.file("disc-import-1777777777777/game.zip", b"failed");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(
            custom.parent().unwrap(),
            f.0.join("tenchu2-disc-1777777777777"),
        )
        .unwrap();
        std::os::unix::fs::symlink(custom.parent().unwrap(), incomplete.with_file_name("link"))
            .unwrap();
    }
    let unused = f.library().entries().unwrap().pop().unwrap();
    assert_eq!(unused.bytes, 10);
    f.file("disc-path.txt", orphan.to_str().unwrap().as_bytes());
    assert!(f.library().remove(&unused).is_err());
    assert_eq!(f.remove(None), 6);
    assert!(!incomplete.exists());
    assert!(orphan.is_file() && custom.is_file() && unmarked.is_file());
}

#[cfg(unix)]
#[test]
fn launcher_and_game_aliases_remove_one_copy() {
    let f = Fixture::new();
    let iso = f.file("tenchu2-disc-1777777777777/darkness.iso", b"one copy");
    let alias = f.0.join("alternate-app-root");
    std::os::unix::fs::symlink(&f.0, &alias).unwrap();
    let other = alias.join(iso.strip_prefix(&f.0).unwrap());
    f.file("darkness-path.txt", other.to_str().unwrap().as_bytes());
    f.json("darkness-disc.json", json!(iso));
    assert_eq!(f.library().entries().unwrap().len(), 1);
    assert_eq!(f.remove(Some(&iso)), 8);
    assert!(!iso.exists() && !f.0.join("darkness-path.txt").exists());
    assert!(f.library().entries().unwrap().is_empty());
}

#[test]
fn retired_ps2_import_can_be_removed_independently() {
    let f = Fixture::new();
    let old = f.file("tenchu2-disc-1777777777777/old.iso", b"old");
    f.json("wrath-disc.json", json!(old));
    f.file("wrath-path.txt", old.to_str().unwrap().as_bytes());
    let current = f.file("tenchu2-disc-1777777777778/game.iso", b"current");
    f.json("darkness-disc.json", json!(current));
    assert_eq!(f.remove(Some(&old)), 3);
    assert!(!old.exists());
    assert!(!f.0.join("wrath-path.txt").exists());
    assert!(!f.0.join("wrath-disc.json").exists());
    assert_eq!(fs::read(&current).unwrap(), b"current");
    assert_eq!(f.library().entries().unwrap().len(), 1);
}
