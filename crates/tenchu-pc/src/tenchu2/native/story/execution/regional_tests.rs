use super::*;
use crate::tenchu2::native::campaign::{Content, Playback};

#[test]
#[ignore = "requires TENCHU2_EU_DISC and TENCHU2_EU_STORY_OVERLAYS_ORACLE; retail EU command/draw/step instruction records"]
fn european_story_presentation_matches_retail_instructions() {
    #[derive(serde::Deserialize)]
    struct Case {
        event: u16,
        states: Vec<serde_json::Value>,
    }
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_EU_DISC").unwrap().as_ref()).unwrap();
    let path = std::env::var_os("TENCHU2_EU_STORY_OVERLAYS_ORACLE").unwrap();
    use std::io::BufRead;
    let file = std::io::BufReader::new(std::fs::File::open(path).unwrap());
    let mut count = 0;
    let mut events = std::collections::BTreeSet::new();
    for line in file.lines() {
        let case: Case = serde_json::from_str(&line.unwrap()).unwrap();
        events.insert(case.event);
        let script = tenchu_assets::tenchu2::story::Script::load(&disc, case.event).unwrap();
        let mut presentation = tenchu_core::tenchu2::story::Presentation::default();
        for expected in case.states {
            let mut expected = expected.as_object().unwrap().clone();
            let frame = expected.remove("frame").unwrap().as_i64().unwrap() as i16;
            let draw = expected.remove("draw").unwrap().as_bool().unwrap();
            let output = presentation.update(&script, frame, draw, Edition::Europe);
            let portraits: Vec<_> = output
                .portraits
                .iter()
                .map(|(i, portrait, intensity)| (*i, portrait.position, *intensity))
                .collect();
            let actual = serde_json::json!({
                "fade": presentation.fade,
                "tint": presentation.tint,
                "warp": presentation.warp,
                "portraits": presentation.portraits,
                "picture": presentation.picture,
                "remaining": presentation.caption.map_or(0, |c| c.remaining),
                "caption_shown": output.caption.is_some(),
                "picture_shown": output.picture,
                "portrait_shown": portraits,
                "camera_roll": presentation.camera_roll,
                "weather": presentation.weather,
                "overlays": output.overlays,
            });
            assert_eq!(
                actual,
                serde_json::Value::Object(expected),
                "E{} frame {frame}",
                case.event
            );
            if frame % 37 == 0 {
                presentation =
                    postcard::from_bytes(&postcard::to_allocvec(&presentation).unwrap()).unwrap();
            }
            count += 1;
        }
    }
    assert_eq!(events.len(), 141);
    assert!(count > 139_000);
    eprintln!(
        "{count} European retail command/draw/step records across {} scenes, including 75-tick portraits, position, PAL picture timers and draw skips",
        events.len()
    );
}

#[test]
#[ignore = "requires TENCHU2_DISC, TENCHU2_EU_DISC and isolated TENCHU_T2_CONFIG; preference, next-scene selection, fallback, checkpoint and audio seek"]
fn english_cinematics_preference_preserves_active_and_saved_scenes() {
    let path: std::path::PathBuf = std::env::var_os("TENCHU2_DISC").unwrap().into();
    let european_path: std::path::PathBuf = std::env::var_os("TENCHU2_EU_DISC").unwrap().into();
    std::env::var_os("TENCHU_T2_CONFIG").expect("Use isolated disc preferences");
    let config = crate::storage::UserFile::Tenchu2.path().unwrap();
    // The pre-option JSON shape still remembers both discs, with Original selected.
    crate::storage::atomic_write(
        &config,
        &serde_json::to_vec(&serde_json::json!({
            "selected": path, "entries": [["Japan", path], ["Europe", european_path]],
        }))
        .unwrap(),
    )
    .unwrap();
    assert!(!crate::tenchu2::discs::english_cinematics());
    let disc = crate::source::open_disc(path.as_ref()).unwrap();
    let campaign = tenchu_assets::tenchu2::campaign::Campaign::load(&disc).unwrap();
    let sequence = campaign
        .sequences
        .iter()
        .position(|row| {
            row.kind == tenchu_assets::tenchu2::campaign::Kind::Event && row.resource == 7
        })
        .unwrap();
    let mut playback = Playback::load(disc, sequence, 2, 17, Some([0; 21]), None).unwrap();
    let original = playback.capture_state().unwrap();
    playback.set_english_cinematics(true).unwrap();
    assert_eq!(playback.capture_state().unwrap(), original);
    assert!(playback.english_cinematics());
    assert!(crate::tenchu2::discs::english_cinematics());
    assert_eq!(crate::tenchu2::discs::known_discs().len(), 2);
    assert_eq!(crate::tenchu2::discs::disc_path(), Some(path.clone()));
    crate::tenchu2::menu::remember(european_path.as_ref()).unwrap();
    assert!(crate::tenchu2::discs::english_cinematics());
    assert_eq!(crate::tenchu2::discs::known_discs().len(), 2);
    // Scene selection occurs on the next load, not in the currently running event.
    let mut english = Playback::load(
        crate::source::open_disc(path.as_ref()).unwrap(),
        sequence,
        2,
        17,
        Some([0; 21]),
        None,
    )
    .unwrap();
    let Content::Story { story, audio } = &english.content else {
        panic!()
    };
    assert_eq!(story.resources.edition, Edition::Europe);
    assert!(audio.is_some());
    english.content.interpolate(true).unwrap();
    for _ in 0..122 {
        english.step(0).unwrap();
    }
    let saved = english.capture_state().unwrap();
    english.set_english_cinematics(false).unwrap();
    assert_eq!(english.capture_state().unwrap(), saved);
    playback.restore_state(&saved).unwrap();
    assert_eq!(playback.capture_state().unwrap(), saved);
    assert!(
        playback.english_cinematics(),
        "restore does not change the current preference"
    );
    let (output, receiver) = crate::audio::output::Output::recording();
    playback.content.resume_audio(&output);
    let Content::Story { story, .. } = &playback.content else {
        panic!()
    };
    let seconds = story.seconds();
    assert!(receiver.try_iter().any(|command| matches!(command, crate::audio::output::Command::SeekMusic(value) if value == seconds)));
    for tick in 0..30 {
        playback.step(if tick == 0 { 0x2000 } else { 0 }).unwrap();
        english.step(if tick == 0 { 0x2000 } else { 0 }).unwrap();
        if playback.run.sequence != sequence {
            break;
        }
        assert_eq!(
            playback.capture_state().unwrap(),
            english.capture_state().unwrap()
        );
    }
    let next = campaign.sequences[sequence].next.unwrap();
    assert_eq!(playback.run.sequence, next);
    assert_eq!(english.run.sequence, next);
    assert_eq!(playback.run.difficulty, english.run.difficulty);
    let Content::Story { story, .. } = &playback.content else {
        panic!()
    };
    assert_eq!(story.resources.edition, Edition::Europe);
    let Content::Story { story, .. } = &english.content else {
        panic!()
    };
    assert_eq!(story.resources.edition, Edition::Japan);
    // A saved regional scene needs its original disc; a new unavailable scene falls back.
    crate::storage::atomic_write(&config, b"{}").unwrap();
    let mut fresh = Playback::load(
        crate::source::open_disc(path.as_ref()).unwrap(),
        sequence,
        2,
        17,
        Some([0; 21]),
        None,
    )
    .unwrap();
    fresh.set_english_cinematics(true).unwrap();
    let before = fresh.capture_state().unwrap();
    assert!(
        fresh
            .restore_state(&saved)
            .unwrap_err()
            .contains("Reconnect")
    );
    assert_eq!(fresh.capture_state().unwrap(), before);
    assert_eq!(
        Story::load_preferred(&fresh.disc, sequence, 7, 17, false, true)
            .unwrap()
            .resources
            .edition,
        Edition::Japan
    );
    crate::tenchu2::menu::remember(european_path.as_ref()).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(fresh.capture_state().unwrap(), saved);
    // A failed durable write must not silently change the live preference.
    std::fs::remove_file(&config).unwrap();
    std::fs::create_dir(&config).unwrap();
    assert!(fresh.set_english_cinematics(false).is_err());
    assert!(fresh.english_cinematics());
    std::fs::remove_dir(&config).unwrap();
    crate::storage::atomic_write(&config, b"{}").unwrap();
}

#[test]
#[ignore = "requires TENCHU2_DISC and TENCHU2_STORY_PORTRAITS_ORACLE; JP/EU retail byte-age edge records"]
fn regional_story_portrait_age_edges_match_retail() {
    #[derive(serde::Deserialize)]
    struct Case {
        edition: Edition,
        before: u8,
        after: u8,
    }
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let script = tenchu_assets::tenchu2::story::Script::load(&disc, 7).unwrap();
    let records =
        std::fs::read(std::env::var_os("TENCHU2_STORY_PORTRAITS_ORACLE").unwrap()).unwrap();
    let cases: Vec<Case> = serde_json::from_slice(&records).unwrap();
    assert_eq!(cases.len(), 512);
    for case in cases {
        for draw in [false, true] {
            let mut presentation = tenchu_core::tenchu2::story::Presentation::default();
            for portrait in &mut presentation.portraits {
                portrait.age = case.before;
            }
            presentation.update(&script, script.duration as i16, draw, case.edition);
            assert!(
                presentation.portraits.iter().all(|p| p.age == case.after),
                "{:?} age{} draw{draw}",
                case.edition,
                case.before
            );
        }
    }
}
