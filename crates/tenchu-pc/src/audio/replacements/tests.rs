use super::*;
use crate::level_editor::custom::tests::wav;
use tenchu_assets::audio::voice::CombatSound;

#[test]
fn combat_presentation_metadata_preserves_the_legacy_voice_checkpoint_layout() {
    use tenchu_core::{
        audio::{Listener, Voice},
        math::Position,
    };
    #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
    struct LegacyVoice {
        actor: usize,
        id: i16,
        position: Position,
        listener: Listener,
    }
    let legacy = LegacyVoice {
        actor: 4,
        id: 3,
        position: Position::new(123, -90, 456),
        listener: Listener {
            position: Position::ZERO,
            yaw: 700,
            direction: Some(6),
        },
    };
    let bytes = postcard::to_allocvec(&legacy).unwrap();
    let mut current: Voice = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(current.combat, None);
    current.combat = Some(CombatSound::Block);
    assert_eq!(postcard::to_allocvec(&current).unwrap(), bytes);
    assert_eq!(
        postcard::from_bytes::<Voice>(&postcard::to_allocvec(&current).unwrap())
            .unwrap()
            .combat,
        None
    );
    assert_eq!(
        serde_json::to_value(current).unwrap(),
        serde_json::to_value(&legacy).unwrap()
    );
    assert_eq!(
        postcard::from_bytes::<LegacyVoice>(&postcard::to_allocvec(&current).unwrap()).unwrap(),
        legacy
    );
}

fn path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "tenchu-combat-sounds-{}-{name}.json",
        std::process::id()
    ))
}

fn sound(name: &str) -> Arc<Asset> {
    Arc::new(Asset::import(name.into(), Kind::Audio, wav()).unwrap())
}

#[test]
fn combat_sound_store_retains_owned_files_and_disc_fallbacks() {
    let path = path("roundtrip");
    let _ = std::fs::remove_file(&path);
    assert_eq!(Replacements::load(&path), (Replacements::default(), None));
    let mut sounds = Replacements {
        block: Some(sound("Block.wav")),
        clash: Some(sound("Clash.wav")),
        native_music: Some(sound("Theme.wav")),
        native_boss: Some(sound("Boss.wav")),
        native_final: Some(sound("Final.wav")),
    };
    sounds.save(&path).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(json["version"], 1);
    assert!(json["block"]["data"].is_string());
    assert_eq!(Replacements::load(&path), (sounds.clone(), None));
    for clip in sounds.clips().into_iter().flatten() {
        assert_eq!((clip.rate, clip.frames.len()), (8000, 800));
    }
    assert_eq!(sounds.native_music().unwrap().frames.len(), 800);
    assert!(sounds.battle_music().iter().all(Option::is_some));
    let mut legacy = json.clone();
    for field in ["native_music", "native_boss", "native_final"] {
        legacy.as_object_mut().unwrap().remove(field);
    }
    std::fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
    let (loaded, notice) = Replacements::load(&path);
    assert!(notice.is_none());
    assert!(loaded.native_music().is_none());
    assert!(loaded.battle_music().iter().all(Option::is_none));
    assert_eq!(loaded.block, sounds.block);
    assert_eq!(loaded.clash, sounds.clash);
    legacy["native_music"] = json["native_music"].clone();
    std::fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
    let (loaded, notice) = Replacements::load(&path);
    assert!(notice.is_none());
    assert!(loaded.native_music().is_some());
    assert!(loaded.battle_music().iter().all(Option::is_none));
    sounds.set(Slot::Block, None);
    sounds.save(&path).unwrap();
    assert_eq!(Replacements::load(&path), (sounds.clone(), None));
    assert!(sounds.clips()[0].is_none());
    assert!(sounds.clips()[1].is_some());
    Replacements::default().save(&path).unwrap();
    assert_eq!(Replacements::load(&path), (Replacements::default(), None));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn corrupt_or_unavailable_combat_sound_store_uses_the_disc() {
    let path = path("invalid");
    let sounds = Replacements {
        block: Some(sound("Block.wav")),
        ..Default::default()
    };
    sounds.save(&path).unwrap();
    let valid: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    for slot in ["native_boss", "native_final"] {
        let mut invalid = valid.clone();
        invalid[slot] = valid["block"].clone();
        invalid[slot]["data"] = serde_json::json!("aW52YWxpZA==");
        std::fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
        let (loaded, notice) = Replacements::load(&path);
        assert_eq!(loaded, Replacements::default());
        assert!(notice.is_some());
    }
    for (field, value) in [
        ("name", serde_json::json!("")),
        ("kind", serde_json::json!("Texture")),
        ("data", serde_json::json!("aW52YWxpZA==")),
    ] {
        let mut invalid = valid.clone();
        invalid["block"][field] = value;
        std::fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
        let (loaded, notice) = Replacements::load(&path);
        assert_eq!(loaded, Replacements::default());
        assert!(notice.unwrap().contains("using the disc sounds"));
    }
    let mut invalid = valid;
    invalid["version"] = serde_json::json!(VERSION + 1);
    std::fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
    assert_eq!(Replacements::load(&path).0, Replacements::default());
    std::fs::write(&path, b"broken").unwrap();
    assert!(Replacements::load(&path).1.is_some());
    std::fs::remove_file(path).unwrap();
}
