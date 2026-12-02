use super::*;
use tenchu_assets::tenchu2::Edition;

#[test]
#[ignore = "requires JP, EU and Gaisen discs with isolated TENCHU_T2_CONFIG; every campaign hero, European base/alternate voices, source cue and exact XA PCM"]
fn selected_death_voices_european_heroes_keep_source_cues_and_owned_xa() {
    let disc = disc();
    let (library, mut donor) = configured_library();
    let europe = crate::tenchu2::discs::open(Edition::Europe).unwrap();
    let tracks = tenchu_assets::tenchu2::music::cues(&europe).unwrap();
    for hero in 0..3 {
        let mut session = Session::with_options(
            &disc,
            9,
            tenchu_core::tenchu2::world::Options {
                hero,
                difficulty: 2,
                seed: 17,
                inventory: Default::default(),
            },
            false,
        )
        .unwrap();
        for (name, selected) in [
            ("rikimaru", 0),
            ("rikia", 0),
            ("ayame", 1),
            ("ayamea", 1),
            ("tatumaru", 2),
            ("tatua", 2),
        ] {
            for follow in [false, true] {
                let id = format!("tenchu2:{name}");
                select(&mut session, &library, &mut donor, &id, follow);
                let original = postcard::to_allocvec(&session.world).unwrap();
                for falling in [false, true] {
                    let cue = death_event(&mut session, falling);
                    assert_eq!(cue, Some(14 + hero as u16 * 2 + u16::from(falling)));
                    let replacement = session.death_voice(cue).unwrap();
                    assert!(replacement.source.is_none());
                    session.music.step(&session.world, cue);
                    session.music.set_death_voice(cue, Some(replacement));
                    let clip = session.music.audio(&disc).unwrap().unwrap();
                    let expected =
                        Clip::load(&europe, &tracks[&(14 + selected * 2 + u16::from(falling))])
                            .unwrap();
                    assert_eq!(clip.rate, expected.rate);
                    assert_eq!(
                        clip.frames, expected.frames,
                        "campaign{hero} voice{name} follow={follow} fall={falling}"
                    );
                    assert_eq!(postcard::to_allocvec(&session.world).unwrap(), original);
                    assert_eq!(session.assets.hero, hero);
                }
            }
        }
    }
}

#[test]
#[ignore = "requires JP, EU and Gaisen discs with isolated TENCHU_T2_CONFIG; same-cue retry, live preference changes, missing-disc fallback and saved owned XA"]
fn selected_death_voices_latch_until_next_request_and_restore_without_the_import_disc() {
    let disc = disc();
    let (library, mut donor) = configured_library();
    let mut session = Session::load(&disc, 9, 17).unwrap();
    let config = crate::storage::UserFile::Tenchu2.path().unwrap();
    let known = std::fs::read(&config).unwrap();
    let mut previous: Option<Arc<Clip>> = None;
    for id in [
        "voice:en:disc:1",
        "tenchu2:ayame",
        "",
        "tenchu2-jp:kagami",
        "tenchu2:ayame",
    ] {
        select(&mut session, &library, &mut donor, id, false);
        session.world.actors[session.world.player].actor.health = 0;
        if let Some(previous) = &previous {
            assert!(Arc::ptr_eq(session.music.clip.as_ref().unwrap(), previous));
            session.music.step(&session.world, None);
            session.music.set_death_voice(None, None);
            assert!(session.music.audio(&disc).unwrap().is_none());
            assert!(Arc::ptr_eq(session.music.clip.as_ref().unwrap(), previous));
        }
        session.world.tick += 3;
        let cue = death_event(&mut session, false);
        assert_eq!(cue, Some(14));
        let replacement = session.death_voice(cue);
        session.music.step(&session.world, cue);
        session.music.set_death_voice(cue, replacement);
        let actual = session.music.audio(&disc).unwrap().unwrap();
        assert_eq!(actual.frames, expected_clip(&session, &disc, false).frames);
        if let Some(previous) = &previous {
            assert_ne!(actual.frames, previous.frames, "{id}");
        }
        previous = Some(actual);
    }
    let saved = postcard::to_allocvec(&session.music).unwrap();
    crate::storage::atomic_write(&config, b"{}").unwrap();
    let restored: Music = postcard::from_bytes(&saved).unwrap();
    let (output, receiver) = Output::recording();
    restored.resume(session.world.tick + 15, &output);
    assert!(
        matches!(receiver.recv().unwrap(), Command::NativeMusic(14, clip) if clip.frames == previous.unwrap().frames)
    );
    assert!(matches!(receiver.recv().unwrap(), Command::SeekMusic(seconds) if seconds == 0.5));
    let cue = death_event(&mut session, false);
    assert!(session.death_voice(cue).is_none());
    session.music.step(&session.world, cue);
    session.music.set_death_voice(cue, None);
    let fallback = session.music.audio(&disc).unwrap().unwrap();
    assert_eq!(
        fallback.frames,
        Clip::load(&disc, &session.music.tracks[&14])
            .unwrap()
            .frames
    );
    crate::storage::atomic_write(&config, &known).unwrap();
    let replacement = session.death_voice(cue).unwrap();
    session.music.step(&session.world, cue);
    session.music.set_death_voice(cue, Some(replacement));
    assert_eq!(
        session.music.audio(&disc).unwrap().unwrap().frames,
        restored.clip.unwrap().frames
    );
}
