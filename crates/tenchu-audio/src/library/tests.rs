use super::*;
use crate::Mixer;
use tenchu_assets::audio::{
    adpcm::Sample,
    bank::{Program, Tone},
};

fn bank() -> Arc<Bank> {
    Arc::new(Bank {
        volume: 127,
        pan: 64,
        samples: vec![Sample {
            frames: vec![4000; 4410],
            loop_start: None,
        }],
        programs: vec![Some(Program {
            volume: 127,
            pan: 64,
            tones: vec![
                Tone {
                    sample: 0,
                    volume: 127,
                    pan: 64,
                    center: 36,
                    fine: 0,
                    mode: 0,
                    adsr: [0x000f, 0x1fc0]
                };
                16
            ],
        })],
    })
}
fn clip(value: i16, frames: usize) -> Arc<Clip> {
    Arc::new(Clip {
        rate: 8000,
        frames: vec![[value; 2]; frames],
    })
}
fn shared() -> Shared {
    Arc::new(Mutex::new(Library::default()))
}
fn rule(clips: Vec<Arc<Clip>>) -> Rule {
    Rule {
        clips,
        gain: 1.0,
        selection: Selection::Random,
        muted: false,
    }
}

#[test]
fn imported_weapon_sounds_keep_campaign_rules_without_changing_original_audio() {
    let library = shared();
    let campaign = bank();
    let mut imported = (*campaign).clone();
    imported.samples[0].frames.fill(-2000);
    let imported = Arc::new(imported);
    let mut mixer = Mixer::new(8000);
    mixer.set_bank(campaign.clone());
    mixer.set_library(library.clone());
    mixer.play(2, 127, 64);
    let campaign_id = library.lock().unwrap().recent[0].id.clone();
    mixer.clear_effects();
    mixer.play_from(&imported, 2, 127, 64);
    let imported_id = library.lock().unwrap().recent[0].id.clone();
    assert_ne!(campaign_id, imported_id);
    let context = Context::DrawWeapon;
    for mode in 0..6 {
        let mut rules = BTreeMap::new();
        if mode > 0 {
            rules.insert(imported_id.clone(), rule(vec![clip(2000, 800)]));
        }
        if mode > 1 {
            rules.insert(campaign_id.clone(), rule(vec![clip(8000, 800)]));
        }
        if mode > 2 {
            let mut scoped = rule(vec![clip(-8000, 800)]);
            if mode == 4 {
                scoped.muted = true;
            }
            if mode == 5 {
                scoped.clips.clear();
            }
            rules.insert(contextual_id(context, &campaign_id), scoped);
        }
        library.lock().unwrap().install(true, rules);
        mixer.clear_effects();
        mixer.effect_context(Some(context));
        mixer.play_imported(&imported, 2, 127, 64, Some((&campaign, 2)));
        let actual: Vec<_> = (0..80).map(|_| mixer.frame()).collect();
        let mut expected = Mixer::new(8000);
        match mode {
            0 | 5 => expected.play_from(&imported, 2, 127, 64),
            1 => expected.replace_effect(clip(2000, 800), 127, 64),
            2 => expected.replace_effect(clip(8000, 800), 127, 64),
            3 => expected.replace_effect(clip(-8000, 800), 127, 64),
            _ => (),
        }
        let expected: Vec<_> = (0..80).map(|_| expected.frame()).collect();
        assert_eq!(actual, expected, "rule mode {mode}");
    }
    // A separately selected voice or native T2 event has no campaign alias.
    mixer.clear_effects();
    mixer.play_from(&imported, 2, 127, 64);
    assert!((0..80).map(|_| mixer.frame()[0]).sum::<f32>() > 0.0);
}

#[test]
fn action_overrides_isolate_shared_samples_and_retain_global_and_original_fallbacks() {
    let library = shared();
    let mut mixer = Mixer::new(8000);
    mixer.set_library(library.clone());
    mixer.set_bank(bank());
    mixer.play(2, 127, 64);
    let source = library.lock().unwrap().recent[0].id.clone();
    let smoke = contextual_id(Context::SmokeBomb, &source);
    let decoy = contextual_id(Context::Decoy, &source);
    let mut muted = rule(vec![]);
    muted.muted = true;
    library.lock().unwrap().install(
        true,
        [
            (source.clone(), rule(vec![clip(-4000, 800)])),
            (smoke.clone(), rule(vec![clip(8000, 800)])),
            (decoy.clone(), muted),
            (contextual_id(Context::Grapple, &source), rule(vec![])),
        ]
        .into(),
    );
    for (context, sign) in [
        (Some(Context::SmokeBomb), 1),
        (Some(Context::Decoy), 0),
        (Some(Context::Grapple), 1),
        (Some(Context::Shuriken), -1),
        (None, -1),
    ] {
        mixer.clear_effects();
        mixer.effect_context(context);
        mixer.play(2, 127, 64);
        let sum: f32 = (0..80).map(|_| mixer.frame()[0]).sum();
        match sign {
            0 => assert_eq!(sum, 0.0),
            1 => assert!(sum > 0.0),
            _ => assert!(sum < 0.0),
        }
    }
    let recent = &library.lock().unwrap().recent;
    assert!(
        recent
            .iter()
            .any(|r| r.id == smoke && r.name.contains("Smoke bomb"))
    );
    assert!(
        recent
            .iter()
            .any(|r| r.id == decoy && r.name.contains("Decoy"))
    );
    assert!(valid_id(&smoke));
    assert!(!valid_id(&format!("action:unknown:{source}")));
    assert!(!valid_id("action:t1-grapple:sample:bad"));
}

#[test]
fn source_identity_survives_bank_remapping_and_original_preview_bypasses_replacements() {
    let library = shared();
    let bank = bank();
    let mut mixer = Mixer::new(8000);
    mixer.set_library(library.clone());
    mixer.set_bank(bank.clone());
    mixer.play(2, 127, 64);
    let recent = library.lock().unwrap().recent[0].clone();
    let mut moved = (*bank).clone();
    moved.programs.insert(0, None);
    moved.volume = 80;
    mixer.play_from(&Arc::new(moved), 18, 127, 64);
    assert_eq!(library.lock().unwrap().recent.len(), 1);
    assert_eq!(library.lock().unwrap().recent[0].count, 2);
    library.lock().unwrap().install(
        true,
        [(recent.id.clone(), rule(vec![clip(-8000, 800)]))].into(),
    );
    mixer.clear_effects();
    mixer.play_at(7, 2, [127, 0], 36);
    let frame = mixer.frame();
    assert!(frame[0] < 0.0);
    assert_eq!(frame[1], 0.0);
    assert_eq!(library.lock().unwrap().recent[0].id, recent.id);
    mixer.clear_effects();
    mixer.paused = true;
    mixer.preview_original(recent.original.clone());
    let mut audible = false;
    for _ in 0..800 {
        audible |= mixer.frame()[0] > 0.0;
    }
    assert!(audible);
    let mut muted = rule(Vec::new());
    muted.muted = true;
    library
        .lock()
        .unwrap()
        .install(true, [(recent.id, muted)].into());
    mixer.preview(None);
    mixer.play_ui(2, 127, 64);
    assert_eq!(mixer.frame(), [0.0; 2]);
}

#[test]
fn recent_sounds_are_unique_newest_first_bounded_and_previews_do_not_reorder_them() {
    let library = shared();
    let mut mixer = Mixer::new(8000);
    mixer.set_library(library.clone());
    for n in 0..300 {
        mixer.music(Some(clip(n, 1)), false);
    }
    assert_eq!(library.lock().unwrap().recent.len(), RECENT_LIMIT);
    let recent = library.lock().unwrap().recent[0].clone();
    mixer.preview_original(recent.original.clone());
    mixer.preview(Some(clip(-8, 8)));
    assert_eq!(library.lock().unwrap().recent[0].count, 1);
    if let Original::Stream(clip) = recent.original {
        mixer.music(Some(clip), false);
    }
    assert_eq!(library.lock().unwrap().recent[0].count, 2);
}

#[test]
fn variant_choices_do_not_repeat_and_cycle_order_is_stable() {
    let variants: Vec<_> = (1..=3).map(|n| clip(n, 10)).collect();
    let mut library = Library::default();
    library.install(true, [("test".into(), rule(variants.clone()))].into());
    let mut last = 0;
    let mut seen = BTreeMap::new();
    for _ in 0..100 {
        let value = library.choose("test").unwrap().clip.unwrap().frames[0][0];
        assert_ne!(value, last);
        last = value;
        seen.insert(value, ());
    }
    assert_eq!(seen.len(), 3);
    let mut cycle = rule(variants);
    cycle.selection = Selection::Cycle;
    library.install(true, [("test".into(), cycle)].into());
    for value in [1, 2, 3, 1, 2, 3] {
        assert_eq!(
            library.choose("test").unwrap().clip.unwrap().frames[0][0],
            value
        );
    }
    library.enabled = false;
    assert!(library.choose("test").is_none());
}

#[test]
fn resuming_a_variant_leaves_the_next_play_unchanged() {
    let value = |selection: Option<Replacement>| selection.unwrap().clip.unwrap().frames[0][0];
    for selection in [Selection::Cycle, Selection::Random, Selection::First] {
        let mut entry = rule((1..=4).map(|n| clip(n, 10)).collect());
        entry.selection = selection;
        let mut library = Library::default();
        library.install(true, [("test".into(), entry)].into());
        let mut continuous = library.isolated_playback();
        assert_eq!(value(library.current("test")), 1);
        for _ in 0..16 {
            let next = value(continuous.choose("test"));
            assert_eq!(value(library.choose("test")), next);
            for _ in 0..3 {
                assert_eq!(value(library.current("test")), next);
            }
        }
    }
}

#[test]
fn replacement_streams_keep_source_duration_pause_seek_and_live_restore_position() {
    let library = shared();
    let source = clip(4000, 8000);
    let mut mixer = Mixer::new(8000);
    mixer.set_library(library.clone());
    mixer.music(Some(source.clone()), false);
    let id = library.lock().unwrap().recent[0].id.clone();
    library
        .lock()
        .unwrap()
        .install(true, [(id, rule(vec![clip(-8000, 80)]))].into());
    mixer.refresh_library();
    for _ in 0..4000 {
        assert!(mixer.frame()[0] < 0.0);
    }
    mixer.paused = true;
    for _ in 0..100 {
        assert_eq!(mixer.frame(), [0.0; 2]);
    }
    assert!((mixer.music_seconds().unwrap() - 0.5).abs() < 0.0001);
    mixer.paused = false;
    library.lock().unwrap().install(false, BTreeMap::new());
    mixer.refresh_library();
    assert!((mixer.music_seconds().unwrap() - 0.5).abs() < 0.0001);
    assert!(mixer.frame()[0] > 0.0);
    mixer.seek_music(0.999);
    for _ in 0..12 {
        mixer.frame();
    }
    assert!(mixer.music_seconds().is_none());
    library.lock().unwrap().install(true, BTreeMap::new());
    mixer.refresh_library();
    assert!(mixer.music_seconds().is_none());
}

#[test]
fn preview_pause_freezes_position_and_ui_replacements_play_while_game_is_paused() {
    let mut mixer = Mixer::new(8000);
    mixer.paused = true;
    let samples = Arc::new(Clip {
        rate: 8000,
        frames: (1..=8).map(|n| [n * 1000; 2]).collect(),
    });
    mixer.preview(Some(samples));
    let first = mixer.frame()[0];
    mixer.pause_preview(true);
    for _ in 0..100 {
        assert_eq!(mixer.frame(), [0.0; 2]);
    }
    mixer.pause_preview(false);
    assert_eq!(mixer.frame()[0], first * 2.0);
    let library = shared();
    mixer.set_library(library.clone());
    mixer.set_bank(bank());
    mixer.play_ui(2, 127, 64);
    let id = library.lock().unwrap().recent[0].id.clone();
    library
        .lock()
        .unwrap()
        .install(true, [(id, rule(vec![clip(-8000, 80)]))].into());
    mixer.clear_effects();
    mixer.play_ui(2, 127, 64);
    assert!(mixer.frame()[0] < 0.0);
}

#[test]
fn weather_is_observable_individually_replaceable_and_does_not_flood_recency() {
    let library = shared();
    let mut mixer = Mixer::new(8000);
    mixer.set_library(library.clone());
    let weather = crate::Ambience {
        rain: 1.0,
        wind: 1.0,
        exposure: 1.0,
    };
    for _ in 0..30 {
        mixer.ambience(weather);
    }
    assert_eq!(library.lock().unwrap().recent.len(), 2);
    assert!(library.lock().unwrap().recent.iter().all(|s| s.count == 1));
    let mut mute = rule(Vec::new());
    mute.muted = true;
    library.lock().unwrap().install(
        true,
        [
            ("generated:rain".into(), mute.clone()),
            ("generated:wind".into(), mute),
        ]
        .into(),
    );
    mixer.ambience(weather);
    for _ in 0..8000 {
        assert_eq!(mixer.frame(), [0.0; 2]);
    }
    library.lock().unwrap().install(false, BTreeMap::new());
    mixer.ambience(weather);
    assert!((0..100).any(|_| mixer.frame()[0] != 0.0));
}

#[test]
fn browser_transcodes_keep_disc_identity_and_movie_buffering_freezes_audio() {
    let library = shared();
    let source = clip(4000, 8000);
    let transcoded = clip(3900, 8000);
    let id = stream_id(&source);
    assert!(register_stream(&library, &transcoded, &id));
    assert!(!register_stream(&library, &source, "generated:rain"));
    library
        .lock()
        .unwrap()
        .install(true, [(id.clone(), rule(vec![clip(-8000, 80)]))].into());
    let mut mixer = Mixer::new(8000);
    mixer.set_library(library.clone());
    mixer.music(Some(transcoded), false);
    assert_eq!(library.lock().unwrap().recent[0].id, id);
    mixer.sync_movie(0.0, false);
    for _ in 0..8000 {
        assert_eq!(mixer.frame(), [0.0; 2]);
    }
    assert_eq!(mixer.music_seconds(), Some(0.0));
    mixer.sync_movie(0.3, true);
    assert!(mixer.frame()[0] < 0.0);
    assert!((mixer.music_seconds().unwrap() - 0.3).abs() < 0.001);
    mixer.sync_movie(0.7, true);
    assert!((mixer.music_seconds().unwrap() - 0.7).abs() < 0.001);
    mixer.sync_movie(f64::NAN, false);
    assert!(mixer.frame()[0] < 0.0);
    let position = mixer.music_seconds();
    mixer.paused = true;
    mixer.music_while_paused = true;
    for _ in 0..100 {
        assert_eq!(mixer.frame(), [0.0; 2]);
    }
    assert_eq!(mixer.music_seconds(), position);
}

#[test]
fn export_snapshot_does_not_change_live_history_or_variant_choices() {
    let source = clip(4000, 8000);
    let id = stream_id(&source);
    let library = shared();
    library.lock().unwrap().install(
        true,
        [(id.clone(), rule(vec![clip(-1000, 80), clip(-2000, 80)]))].into(),
    );
    let isolated = Arc::new(Mutex::new(library.lock().unwrap().isolated_playback()));
    let mut export = Mixer::new(8000);
    export.set_library(isolated.clone());
    export.music(Some(source.clone()), false);
    assert!(library.lock().unwrap().recent.is_empty());
    assert!(isolated.lock().unwrap().recent.is_empty());
    let mut live = Mixer::new(8000);
    live.set_library(library.clone());
    live.music(Some(source), false);
    for _ in 0..80 {
        assert_eq!(live.frame(), export.frame());
    }
    assert_eq!(library.lock().unwrap().recent.len(), 1);
    library.lock().unwrap().install(false, BTreeMap::new());
    assert!(isolated.lock().unwrap().enabled);
}

#[test]
fn editing_background_replacements_preserves_playhead_and_recent_order() {
    let library = shared();
    let source = clip(4000, 8000);
    let id = stream_id(&source);
    let mut mixer = Mixer::new(8000);
    mixer.set_library(library.clone());
    mixer.background_music(Some(source));
    mixer.background_active(true, Some(0.4));
    mixer.music(Some(clip(2000, 8000)), false);
    let before: Vec<_> = library
        .lock()
        .unwrap()
        .recent
        .iter()
        .map(|s| (s.id.clone(), s.count))
        .collect();
    library
        .lock()
        .unwrap()
        .install(true, [(id, rule(vec![clip(-1000, 8000)]))].into());
    mixer.refresh_library();
    assert_eq!(mixer.background_music.as_ref().unwrap().position, 3200.0);
    let after: Vec<_> = library
        .lock()
        .unwrap()
        .recent
        .iter()
        .map(|s| (s.id.clone(), s.count))
        .collect();
    assert_eq!(before, after);
}

#[test]
fn rfd_pack_keys_require_canonical_retail_cues() {
    assert!(valid_id("rfd:music:00") && valid_id("rfd:music:65"));
    for id in [
        "rfd:music:66",
        "rfd:music:6",
        "rfd:music:+1",
        "rfd:music:001",
        "rfd:music:STM10.wma",
    ] {
        assert!(!valid_id(id));
    }
}
