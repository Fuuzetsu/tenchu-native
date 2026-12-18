use super::*;
use crate::level_editor::custom::{Asset, Kind};
use std::io::{Cursor, Write};
mod owned;

#[test]
fn contextual_effect_metadata_preserves_existing_checkpoint_pairs() {
    use tenchu_core::{
        audio::{EffectSound, SoundContext},
        math::Position,
    };
    let pair = (Position::new(10, -20, 30), 0x23i16);
    let event = EffectSound::contextual(pair.0, pair.1, SoundContext::SmokeBomb);
    let bytes = postcard::to_allocvec(&pair).unwrap();
    assert_eq!(bytes, postcard::to_allocvec(&event).unwrap());
    let restored: EffectSound = postcard::from_bytes(&bytes).unwrap();
    assert_eq!((restored.0, restored.1, restored.2), (pair.0, pair.1, None));
}

pub(super) fn asset(value: i16) -> Arc<Asset> {
    let mut bytes = Vec::from(*b"RIFF");
    bytes.extend(52u32.to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(16000u32.to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(16u32.to_le_bytes());
    for _ in 0..8 {
        bytes.extend(value.to_le_bytes());
    }
    Arc::new(Asset::import(format!("variant-{value}.wav"), Kind::Audio, bytes).unwrap())
}
pub(super) fn entries() -> BTreeMap<String, Entry> {
    [(
        "generated:rain".into(),
        Entry {
            label: "Rain under the roof".into(),
            variants: vec![asset(1000), asset(-1000)],
            selection: Selection::Cycle,
            gain: 0.7,
            ..Entry::default()
        },
    )]
    .into()
}

#[test]
fn packs_roundtrip_labels_variants_and_settings_without_original_audio() {
    let mut entries = entries();
    let source = format!("sample:{}", "a".repeat(64));
    entries.insert(
        tenchu_audio::library::contextual_id(
            tenchu_assets::audio::context::Context::SmokeBomb,
            &source,
        ),
        entries["generated:rain"].clone(),
    );
    entries.insert("rfd:music:65".into(), entries["generated:rain"].clone());
    let bytes = pack::export(&entries, "Example pack").unwrap();
    let restored = pack::from_zip(&bytes).unwrap();
    assert_eq!(restored.name, "Example pack");
    assert_eq!(
        serde_json::to_value(&restored.entries).unwrap(),
        serde_json::to_value(&entries).unwrap()
    );
    let zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    assert_eq!(zip.len(), 3); // Manifest and only the two user-provided files.
    let prefs = Preferences {
        entries: entries.clone(),
        packs: vec![restored],
        ..Default::default()
    };
    prefs.validate().unwrap();
    let encoded = serde_json::to_vec(&prefs).unwrap();
    let decoded: Preferences = serde_json::from_slice(&encoded).unwrap();
    decoded.validate().unwrap();
    assert_eq!(
        rules(&decoded.effective().0).unwrap()["generated:rain"]
            .clips
            .len(),
        2
    );
}

#[test]
fn local_edits_override_packs_and_disabled_entries_restore_original() {
    let mut prefs = Preferences {
        packs: vec![Pack {
            name: "Pack".into(),
            enabled: true,
            directory: None,
            entries: entries(),
        }],
        ..Default::default()
    };
    let id = "generated:rain";
    assert_eq!(prefs.effective().0[id].label, "Rain under the roof");
    prefs.entries.insert(
        id.into(),
        Entry {
            enabled: false,
            label: "Mine".into(),
            ..Default::default()
        },
    );
    assert!(rules(&prefs.effective().0).unwrap()[id].clips.is_empty());
    prefs.entries.clear();
    prefs.packs[0].enabled = false;
    assert!(prefs.effective().0.is_empty());
}

#[test]
fn restored_duplicate_files_share_decoded_memory_and_retain_their_names() {
    let first = asset(1000);
    let mut second: Asset = serde_json::from_value(serde_json::to_value(&first).unwrap()).unwrap();
    second.name = "Another name.wav".into();
    let prefs = Preferences {
        entries: [(
            "generated:rain".into(),
            Entry {
                variants: vec![first, Arc::new(second)],
                ..Default::default()
            },
        )]
        .into(),
        ..Default::default()
    };
    let effective = prefs.effective().0;
    let variants = &effective["generated:rain"].variants;
    assert_ne!(variants[0].name, variants[1].name);
    assert!(Arc::ptr_eq(
        &variants[0].clip().unwrap(),
        &variants[1].clip().unwrap()
    ));
    let rules = rules(&effective).unwrap();
    let clips = &rules["generated:rain"].clips;
    assert!(Arc::ptr_eq(&clips[0], &clips[1]));
}

fn zip_with(manifest: serde_json::Value, file: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("sound-pack.json", options).unwrap();
    zip.write_all(&serde_json::to_vec(&manifest).unwrap())
        .unwrap();
    zip.start_file(file, options).unwrap();
    zip.write_all(asset(1000).encoded()).unwrap();
    zip.finish().unwrap().into_inner()
}

#[test]
fn packs_reject_traversal_unknown_versions_missing_audio_and_invalid_controls() {
    for path in [
        "../escape.wav",
        "/absolute.wav",
        "C:/sound.wav",
        "a\\b.wav",
        "a/./b.wav",
    ] {
        let manifest = serde_json::json!({"version":1,"name":"Unsafe","sounds":{"generated:rain":{"files":[path]}}});
        assert!(
            pack::from_zip(&zip_with(manifest, "safe.wav")).is_err(),
            "{path}"
        );
    }
    for manifest in [
        serde_json::json!({"version":2,"name":"Unknown","sounds":{}}),
        serde_json::json!({"version":1,"name":"Missing","sounds":{"generated:rain":{"files":["missing.wav"]}}}),
        serde_json::json!({"version":1,"name":"Gain","sounds":{"generated:rain":{"gain":20}}}),
        serde_json::json!({"version":1,"name":"ID","sounds":{"random-id":{}}}),
        serde_json::json!({"version":1,"name":"Typo","sounds":{"generated:rain":{"filse":["safe.wav"]}}}),
    ] {
        assert!(pack::from_zip(&zip_with(manifest, "safe.wav")).is_err());
    }
    assert!(pack::from_zip(b"not a zip").is_err());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn directory_packs_use_relative_files_and_reject_symlinks_outside_root() {
    let root = std::env::temp_dir().join(format!("tenchu-sound-pack-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let manifest = serde_json::json!({"version":1,"name":"Editable","sounds":{"generated:rain":{"files":["rain.wav"]}}});
    std::fs::write(
        root.join("sound-pack.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    std::fs::write(root.join("rain.wav"), asset(500).encoded()).unwrap();
    assert_eq!(
        pack::load_path(&root).unwrap().entries["generated:rain"]
            .variants
            .len(),
        1
    );
    #[cfg(unix)]
    {
        std::fs::remove_file(root.join("rain.wav")).unwrap();
        std::os::unix::fs::symlink("../outside.wav", root.join("rain.wav")).unwrap();
        assert!(pack::load_path(&root).is_err());
    }
    std::fs::remove_dir_all(root).unwrap();
}
