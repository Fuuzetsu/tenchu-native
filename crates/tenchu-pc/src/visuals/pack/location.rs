use std::path::{Path, PathBuf};

use crate::online::artwork::Artwork;

const GAISEN: (&str, &str) = ("hd", "tenchu-hd.tar.zst");
const TENCHU2: (&str, &str) = ("hd-tenchu2", "tenchu2-hd.tar.zst");
const KURENAI: (&str, &str) = ("hd-kurenai", "tenchu-kurenai-hd.tar.zst");
const TAIZEN: (&str, &str) = ("hd-taizen", "tenchu-taizen-hd.tar.zst");
const RFD: (&str, &str) = ("hd-rfd", "tenchu-rfd-hd.tar.zst");

pub fn configured_root() -> Option<PathBuf> {
    configured("TENCHU_ASSET_PACK", GAISEN, Some(Artwork::Gaisen))
}
pub fn configured_tenchu2_root() -> Option<PathBuf> {
    configured("TENCHU2_ASSET_PACK", TENCHU2, Some(Artwork::Tenchu2))
}
pub fn configured_rfd_root() -> Option<PathBuf> {
    configured("TENCHU_RFD_ASSET_PACK", RFD, Some(Artwork::Darkness))
}

pub fn configured_kurenai_root() -> Option<PathBuf> {
    configured("TENCHU_KURENAI_ASSET_PACK", KURENAI, Some(Artwork::Kurenai))
}

pub fn configured_taizen_root() -> Option<PathBuf> {
    configured("TENCHU_TAIZEN_ASSET_PACK", TAIZEN, Some(Artwork::Taizen))
}

fn configured(variable: &str, names: (&str, &str), artwork: Option<Artwork>) -> Option<PathBuf> {
    if let Some(path) = std::env::var_os(variable) {
        return (!path.is_empty()).then(|| PathBuf::from(path));
    }
    if let Some(path) = artwork.and_then(|pack| pack.installed()) {
        return Some(path);
    }
    if let Some(root) = crate::storage::launcher_data()
        && let Some(pack) = discover(None, Some(&root.join("mods")), names)
    {
        return Some(pack);
    }
    let executable = std::env::current_exe().ok();
    #[cfg(not(target_os = "android"))]
    let directory = std::env::current_dir().ok();
    #[cfg(target_os = "android")]
    let directory = crate::android::data_dir().ok().map(Path::to_owned);
    discover(executable.as_deref(), directory.as_deref(), names)
}

fn discover(
    executable: Option<&Path>,
    directory: Option<&Path>,
    (folder, archive): (&str, &str),
) -> Option<PathBuf> {
    executable
        .and_then(Path::parent)
        .into_iter()
        .flat_map(|path| path.ancestors().take(4))
        .chain(directory)
        .flat_map(|root| {
            [
                root.join("assets").join(folder),
                root.join(archive),
                root.join("share/tenchu-native").join(folder),
                root.join("share/tenchu-shinobi-gaisen-pc").join(folder),
            ]
        })
        .find(|path| path.join("pack.json").is_file() || path.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn relocated_bundles_and_source_builds_find_their_own_pack_first() {
        let root =
            std::env::temp_dir().join(format!("tenchu-pack-location-{}", std::process::id()));
        let cwd = root.join("working");
        fs::create_dir_all(cwd.join("assets/hd")).unwrap();
        fs::write(cwd.join("assets/hd/pack.json"), "{}").unwrap();
        for (executable, pack) in [
            (
                "native-windows/tenchu-native.exe",
                "native-windows/assets/hd",
            ),
            (
                "native-linux/libexec/tenchu-native",
                "native-linux/share/tenchu-native/hd",
            ),
            (
                "native-nix/bin/.tenchu-native-wrapped",
                "native-nix/share/tenchu-native/hd",
            ),
            (
                "native-source/target/release/tenchu-native",
                "native-source/assets/hd",
            ),
            ("windows/tenchu-pc.exe", "windows/assets/hd"),
            (
                "linux/libexec/tenchu-pc",
                "linux/share/tenchu-shinobi-gaisen-pc/hd",
            ),
            (
                "nix/bin/.tenchu-pc-wrapped",
                "nix/share/tenchu-shinobi-gaisen-pc/hd",
            ),
            ("source/target/release/tenchu-pc", "source/assets/hd"),
            ("source/target/release/deps/test-binary", "source/assets/hd"),
        ] {
            let path = root.join(pack);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("pack.json"), "{}").unwrap();
            assert_eq!(
                discover(Some(&root.join(executable)), Some(&cwd), GAISEN),
                Some(path)
            );
        }
        assert_eq!(
            discover(None, Some(&cwd), GAISEN),
            Some(cwd.join("assets/hd"))
        );
        assert_eq!(discover(None, Some(&cwd), TENCHU2), None);
        assert_eq!(discover(None, Some(&root), GAISEN), None);
        let archive = root.join("download/tenchu-hd.tar.zst");
        fs::create_dir(archive.parent().unwrap()).unwrap();
        fs::write(&archive, []).unwrap();
        assert_eq!(
            discover(
                Some(&root.join("download/libexec/tenchu-pc")),
                Some(&cwd),
                GAISEN
            ),
            Some(archive.clone())
        );
        assert_eq!(
            discover(None, archive.parent(), GAISEN),
            Some(archive.clone())
        );
        let t2 = root.join("download/tenchu2-hd.tar.zst");
        fs::write(&t2, []).unwrap();
        assert_eq!(discover(None, archive.parent(), TENCHU2), Some(t2));
        assert_eq!(discover(None, archive.parent(), RFD), None);
        let rfd = root.join("download/tenchu-rfd-hd.tar.zst");
        fs::write(&rfd, []).unwrap();
        assert_eq!(discover(None, archive.parent(), RFD), Some(rfd.clone()));
        let folder = cwd.join("assets/hd-rfd");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("pack.json"), "{}").unwrap();
        assert_eq!(discover(None, Some(&cwd), RFD), Some(folder));
        assert_eq!(
            discover(
                Some(&root.join("download/libexec/tenchu-native")),
                Some(&cwd),
                RFD
            ),
            Some(rfd)
        );
        assert!(discover(None, Some(&cwd), KURENAI).is_none());
        let folder = cwd.join("assets/hd-kurenai");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("pack.json"), "{}").unwrap();
        assert_eq!(discover(None, Some(&cwd), KURENAI), Some(folder));
        let archive = root.join("download/tenchu-kurenai-hd.tar.zst");
        fs::write(&archive, []).unwrap();
        assert_eq!(
            discover(None, archive.parent(), KURENAI),
            Some(archive.clone())
        );
        fs::remove_dir_all(root).unwrap();
    }
}
