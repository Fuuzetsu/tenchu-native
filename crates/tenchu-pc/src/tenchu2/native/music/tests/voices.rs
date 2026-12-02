use super::*;
use crate::visuals::appearance::library::Library;
use tenchu_assets::audio::voice::Dialect;
use tenchu_core::tenchu2::{
    actor::Velocity,
    world::controls::{Event, EventSource, Events},
};

mod playback;
mod routing;

fn configured_library() -> (Library, tenchu_core::game::Game) {
    std::env::var_os("TENCHU_T2_CONFIG").expect("Use isolated disc preferences");
    crate::tenchu2::discs::remember(std::env::var_os("TENCHU2_EU_DISC").unwrap().as_ref()).unwrap();
    crate::tenchu2::discs::remember(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    (
        Library::load(&gaisen).unwrap(),
        crate::session::Options::default().load(&gaisen).unwrap(),
    )
}

fn select(
    session: &mut Session,
    library: &Library,
    donor: &mut tenchu_core::game::Game,
    id: &str,
    follow: bool,
) {
    let settings = crate::settings::Settings {
        voice_model: if follow { String::new() } else { id.into() },
        model_moveset: follow,
        moveset_model: if follow { id.into() } else { String::new() },
        ..Default::default()
    };
    apply_selection(session, library, donor, &settings);
}

fn apply_selection(
    session: &mut Session,
    library: &Library,
    donor: &mut tenchu_core::game::Game,
    settings: &crate::settings::Settings,
) {
    session
        .models
        .sync(
            &mut session.world,
            &mut session.assets,
            donor,
            library,
            &Arc::default(),
            settings,
        )
        .unwrap();
}

fn arm_death(session: &mut Session, falling: bool) {
    let world = &mut session.world;
    for (index, agent) in world.actors.iter_mut().enumerate() {
        if index != world.player {
            agent.actor.flags |= 8;
        }
    }
    world.controls.death_music = true;
    let actor = &mut world.actors[world.player].actor;
    actor.health = 5;
    actor.invulnerable = false;
    actor.inventory.resurrections = 0;
    actor
        .change_motion(
            if falling { 0x702 } else { 0 },
            Velocity::Stop,
            &session.assets.resources,
        )
        .unwrap();
    actor.motion.frame = 1;
    actor.motion.loops = 1;
    if falling {
        actor.flags &= !tenchu_core::tenchu2::actor::flags::POISONED;
        actor.position.y = actor.terrain.floor.unwrap() - 25_500 - 380 + i32::from(actor.height);
        actor.previous = actor.position;
        actor.velocity.y = 380;
    } else {
        actor.flags |= tenchu_core::tenchu2::actor::flags::POISONED;
    }
    world.publish(world.player, &session.assets);
}

fn expected_clip(session: &Session, disc: &Disc<impl ReadAt>, falling: bool) -> Clip {
    use tenchu_assets::tenchu2::Edition;
    if let Some((Edition::Europe, hero)) = session.models.death_voice_source() {
        let europe = crate::tenchu2::discs::open(Edition::Europe).unwrap();
        let tracks = tenchu_assets::tenchu2::music::cues(&europe).unwrap();
        return Clip::load(
            &europe,
            &tracks[&(14 + u16::from(hero) * 2 + u16::from(falling))],
        )
        .unwrap();
    }
    if session.models.death_voice_hero().is_none()
        && let Some(voice) = &session.models.voice
    {
        let id = if falling && voice.gaisen_player_cue(0x49) {
            0x49
        } else {
            voice.cue(Dialect::Tenchu2, 15, true)
        };
        if let Some(clip) = tenchu_audio::voice_clip(&voice.bank, id, 44_100 * 3) {
            return clip;
        }
    }
    Clip::load(disc, &session.music.tracks[&session.music.cue().unwrap()]).unwrap()
}

fn saved_music(session: &mut Session, clip: &Clip) {
    let saved = session.capture_state().unwrap();
    let bytes = postcard::to_allocvec(&session.music).unwrap();
    let mut recorder = crate::rewind::Recorder::default();
    recorder.begin();
    session.music.capture(&mut recorder).unwrap();
    let cached = recorder.finish().unwrap().bytes().unwrap();
    assert_eq!(cached, bytes);
    for restored in [
        postcard::from_bytes::<Music>(&bytes).unwrap(),
        postcard::from_bytes::<Music>(&cached).unwrap(),
    ] {
        restored.validate().unwrap();
        let (output, receiver) = Output::recording();
        restored.resume(session.world.tick + 3, &output);
        let Command::NativeMusic(cue, actual) = receiver.recv().unwrap() else {
            panic!("missing resumed voice")
        };
        assert_eq!(Some(cue), session.music.cue());
        assert_eq!(actual.frames, clip.frames);
        assert!(matches!(receiver.recv().unwrap(), Command::SeekMusic(seconds) if seconds == 0.1));
        let mut original = tenchu_audio::Mixer::new(44_100);
        original.music(Some(Arc::new(clip.clone())), false);
        for _ in 0..4410 {
            original.frame();
        }
        let mut resumed = tenchu_audio::Mixer::new(44_100);
        resumed.music(Some(actual), false);
        resumed.seek_music(0.1);
        for _ in 0..10_000 {
            for (a, b) in original.frame().into_iter().zip(resumed.frame()) {
                assert!((a - b).abs() <= 0.5 / 32768.0);
            }
        }
    }
    session.restore_state(&saved).unwrap();
    assert_eq!(session.capture_state().unwrap(), saved);
}

fn capture(id: &str, body: Option<&str>, falling: bool, before: &Clip, after: &Clip) {
    let Some(directory) = std::env::var_os("TENCHU_DEATH_VOICE_CAPTURES") else {
        return;
    };
    let directory = std::path::PathBuf::from(directory);
    std::fs::create_dir_all(&directory).unwrap();
    let name = format!(
        "{}-{}",
        id.replace(':', "-"),
        if falling { "fall" } else { "ordinary" }
    );
    for (suffix, clip) in [("before", before), ("after", after)] {
        let length = clip.frames.len() as u32 * 4;
        let mut bytes = b"RIFF".to_vec();
        bytes.extend((36 + length).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16u32.to_le_bytes());
        bytes.extend(1u16.to_le_bytes());
        bytes.extend(2u16.to_le_bytes());
        bytes.extend(clip.rate.to_le_bytes());
        bytes.extend((clip.rate * 4).to_le_bytes());
        bytes.extend(4u16.to_le_bytes());
        bytes.extend(16u16.to_le_bytes());
        bytes.extend(b"data");
        bytes.extend(length.to_le_bytes());
        bytes.extend(clip.frames.iter().flatten().flat_map(|s| s.to_le_bytes()));
        std::fs::write(directory.join(format!("{name}-{suffix}.wav")), bytes).unwrap();
    }
    std::fs::write(directory.join(format!("{name}.json")), serde_json::to_vec_pretty(&serde_json::json!({
        "voice_model": id, "follow_moveset": false, "falling": falling, "campaign_hero": "Rikimaru",
        "player_model": body.unwrap_or_default(), "model_moveset": body.is_some(), "moveset_model": body.unwrap_or_default(),
        "fixture": "isolated source poison status or long-fall update; not ordinary play",
        "before": "campaign XA returned by the unselected control, matching the prior selected-voice fallback",
        "after": "selected source playback from the same source state", "audio": "raw stereo PCM, no output gain",
    })).unwrap()).unwrap();
}

#[test]
#[ignore = "requires JP, EU, Gaisen discs and isolated TENCHU_T2_CONFIG; real source poison/fall, world equality, saved PCM/seek and selected/follow voices"]
fn selected_death_voices_follow_source_status_and_fall() {
    let disc = disc();
    let (library, mut donor) = configured_library();
    let (mut session, _) = super::super::super::bleeding_tests::fixture();
    session.music = Music::load(&disc).unwrap();
    let original = session.capture_state().unwrap();
    for (id, follow) in [
        ("", false),
        ("voice:en:disc:1", false),
        ("voice:ja:disc:0", false),
        ("voice:fr:disc:129", false),
        ("tenchu2-jp:kagami", false),
        ("tenchu2:ayame", false),
        ("tenchu2:ayame", true),
        ("tenchu2:ayamea", true),
        ("disc:1", true),
        ("tenchu2-jp:kagami", true),
        ("tenchu2-jp:ayame", false),
        ("tenchu2-jp:ayame", true),
    ] {
        for falling in [false, true] {
            session.restore_state(&original).unwrap();
            let ayame = match id {
                "voice:en:disc:1" | "disc:1" => Some("disc:1"),
                "tenchu2:ayame" | "tenchu2-jp:ayame" => Some(id),
                _ => None,
            };
            if let Some(body) = ayame {
                let settings = crate::settings::Settings {
                    player_model: body.into(),
                    model_moveset: true,
                    moveset_model: body.into(),
                    voice_model: if follow { String::new() } else { id.into() },
                    ..Default::default()
                };
                apply_selection(&mut session, &library, &mut donor, &settings);
                assert!(session.models.current(&settings));
                assert_eq!(session.assets.hero, 0);
                assert_eq!(session.world.actors[session.world.player].actor.kind, 0);
            } else {
                select(&mut session, &library, &mut donor, id, follow);
            }
            arm_death(&mut session, falling);
            let mut control = Session::from_parts(
                session.world.clone(),
                postcard::from_bytes(&postcard::to_allocvec(&session.assets).unwrap()).unwrap(),
                session.bank.clone(),
            );
            control.music = Music::load(&disc).unwrap();
            control.step(0).unwrap();
            let sounds = session.step(0).unwrap();
            assert_eq!(
                session.world.actors[session.world.player].actor.health, 0,
                "{id} fall={falling}"
            );
            assert_eq!(
                postcard::to_allocvec(&session.world).unwrap(),
                postcard::to_allocvec(&control.world).unwrap(),
                "{id} fall={falling}"
            );
            let actual = session
                .music
                .audio(&disc)
                .unwrap()
                .expect("source death event");
            let expected = expected_clip(&session, &disc, falling);
            assert_eq!(actual.rate, expected.rate, "{id} fall={falling}");
            assert_eq!(actual.frames, expected.frames, "{id} fall={falling}");
            assert!(
                !sounds
                    .iter()
                    .any(|s| s.sound.volume == [0; 2] && s.bank.is_some()),
                "status/fall has no duplicate fatal cry"
            );
            if !follow && ["voice:en:disc:1", "tenchu2-jp:kagami", "tenchu2:ayame"].contains(&id) {
                let before = control.music.audio(&disc).unwrap().unwrap();
                assert_ne!(actual.frames, before.frames);
                capture(id, ayame, falling, &before, &actual);
                saved_music(&mut session, &actual);
            }
            eprintln!(
                "source death {id:?} follow={follow} fall={falling}: {}Hz {}frames",
                actual.rate,
                actual.frames.len()
            );
        }
    }
}

#[test]
#[ignore = "requires both discs; selected death sample pitch, envelope, duration and looping audit"]
fn selected_death_voice_source_samples() {
    let disc = disc();
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&gaisen).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let mut rows = Vec::new();
    for (id, _) in library.voice_choices() {
        let Some(voice) = library.voice(&id).unwrap() else {
            continue;
        };
        for falling in [false, true] {
            let cue = if falling && voice.gaisen_player_cue(0x49) {
                0x49
            } else {
                voice.cue(Dialect::Tenchu2, 15, true)
            };
            let Some(program) = voice
                .bank
                .programs
                .get((cue >> 4) as usize)
                .and_then(Option::as_ref)
            else {
                rows.push(
                    serde_json::json!({"id": id, "falling": falling, "cue": cue, "missing": true}),
                );
                continue;
            };
            let tone = &program.tones[(cue & 15) as usize];
            let sample = &voice.bank.samples[tone.sample];
            let clip = tenchu_audio::voice_clip(&voice.bank, cue, 44_100 * 3);
            rows.push(serde_json::json!({
                "id": id, "falling": falling, "cue": cue,
                "volumes": [voice.bank.volume, program.volume, tone.volume],
                "center": tone.center, "fine": tone.fine, "adsr": tone.adsr,
                "frames": sample.frames.len(), "loop_start": sample.loop_start,
                "rendered_frames": clip.as_ref().map(|clip| clip.frames.len()),
            }));
        }
    }
    let music = Music::load(&disc).unwrap();
    let tracks: Vec<_> = (14..20)
        .map(|cue| {
            let track = &music.tracks[&cue];
            serde_json::json!({"cue": cue, "ticks": (track.end - track.start) / 5})
        })
        .collect();
    eprintln!("audited {} selected voice/death cases", rows.len());
    if let Some(path) = std::env::var_os("TENCHU_DEATH_VOICE_AUDIT") {
        std::fs::write(
            path,
            serde_json::to_vec_pretty(&serde_json::json!({
                "voices": rows, "tracks": tracks,
            }))
            .unwrap(),
        )
        .unwrap();
    }
}
