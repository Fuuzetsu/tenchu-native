use super::*;
use crate::tenchu2::native::{Output as EventsOutput, SoundRequest};

fn collect_requests(
    session: &mut Session,
    who: usize,
    events: &[Event],
) -> (Vec<SoundRequest>, Option<u16>) {
    let listener = session.world.listener();
    let mut output = EventsOutput {
        player: session.world.player,
        feedback: &mut session.feedback,
        bank: Some(&session.bank),
        voice: session.models.voice.as_ref(),
        death_voice_hero: session.models.death_voice_hero(),
        weapon_voice: None,
        actor_voices: &session.actor_voices,
        listener,
        requests: Vec::new(),
        wounds: Vec::new(),
        melee_hits: Default::default(),
        gunshots: Vec::new(),
        music: None,
        pending: &mut session.pending,
    };
    for &event in events {
        output
            .emit(
                EventSource {
                    listener,
                    voice: session.world.instances[who].voice,
                    index: who,
                    actor: &session.world.actors[who].actor,
                    rig: &session.world.instances[who].rig,
                    scene: &mut session.world.scene,
                },
                event,
                &mut session.world.random,
            )
            .unwrap();
    }
    (output.requests, output.music)
}

fn resolve(
    session: &mut Session,
    requests: Vec<SoundRequest>,
    death: Option<&super::super::super::DeathVoice>,
) -> Vec<tenchu_assets::audio::voice::Sourced<tenchu_core::tenchu2::audio::Sound>> {
    let mut original = session.world.audio.clone();
    let mut sounds = Vec::new();
    for request in requests {
        let Some((direction, volume)) = request
            .listener
            .parameters(request.position, &session.assets.resources.math)
            .unwrap()
        else {
            continue;
        };
        let volume = request.volume.unwrap_or(volume);
        let before = original.play(
            request.id,
            direction,
            volume,
            session.world.tick,
            &session.assets.resources.math,
        );
        let actual = session.world.audio.play(
            request.id,
            direction,
            volume,
            session.world.tick,
            &session.assets.resources.math,
        );
        assert_eq!(actual, before);
        if let Some(actual) = actual {
            sounds.push(request.resolve(actual, death));
        }
    }
    assert_eq!(
        postcard::to_allocvec(&session.world.audio).unwrap(),
        postcard::to_allocvec(&original).unwrap()
    );
    sounds
}

#[test]
#[ignore = "requires JP, EU and Gaisen discs with isolated TENCHU_T2_CONFIG; actual fatal strike, precise duplicate identity and mixer slot replacement"]
fn selected_death_voice_fatal_duplicates_preserve_source_allocation_and_slot_replacement() {
    let disc = disc();
    let (library, mut donor) = configured_library();
    let (mut session, guard) = crate::tenchu2::native::bleeding_tests::fixture();
    session.music = Music::load(&disc).unwrap();
    let original = session.capture_state().unwrap();
    for id in [
        "voice:en:disc:1",
        "tenchu2-jp:kagami",
        "tenchu2:ayame",
        "disc:168",
    ] {
        session.restore_state(&original).unwrap();
        select(&mut session, &library, &mut donor, id, false);
        session.world.actors[session.world.player].actor.health = 1;
        let events = crate::tenchu2::native::bleeding_tests::strike_with_weapon(
            &mut session,
            guard,
            0,
            None,
            true,
        )
        .0;
        assert_eq!(session.world.actors[session.world.player].actor.health, 0);
        assert!(events.contains(&Event::DeathMusic));
        assert!(events.iter().any(|e| matches!(e, Event::Voice(13..=15))));
        let player = session.world.player;
        let (requests, cue) = collect_requests(&mut session, player, &events);
        let death = session.death_voice(cue);
        let sounds = resolve(&mut session, requests, death.as_ref());
        let duplicate = sounds
            .iter()
            .filter(|s| s.sound.volume == [0; 2])
            .collect::<Vec<_>>();
        assert_eq!(
            duplicate.len(),
            usize::from(matches!(id, "voice:en:disc:1" | "tenchu2-jp:kagami")),
            "{id}"
        );
        for sound in duplicate {
            let mut mixer = tenchu_audio::Mixer::new(44_100);
            let old = Arc::new(Clip {
                rate: 44_100,
                frames: vec![[8192; 2]; 100],
            });
            mixer.replace_effect_stereo(sound.sound.slot as usize, old, [127; 2]);
            assert_ne!(mixer.frame(), [0.0; 2]);
            mixer.play_at_from(
                sound.bank.as_ref().unwrap(),
                sound.sound.slot as usize,
                i16::from(sound.sound.id),
                sound.sound.volume,
                sound.sound.note,
            );
            assert_eq!(mixer.frame(), [0.0; 2], "old slot voice must be evicted");
            let clip = death.as_ref().unwrap().clip.clone();
            let mut clean = tenchu_audio::Mixer::new(44_100);
            clean.music(Some(clip.clone()), false);
            mixer.music(Some(clip), false);
            for _ in 0..50_000 {
                assert_eq!(mixer.frame(), clean.frame());
            }
        }
        session.music.step(&session.world, cue);
        session.music.set_death_voice(cue, death);
        let actual = session.music.audio(&disc).unwrap().unwrap();
        assert_eq!(actual.frames, expected_clip(&session, &disc, false).frames);
    }

    for id in ["voice:en:disc:1", "tenchu2-jp:kagami"] {
        session.restore_state(&original).unwrap();
        select(&mut session, &library, &mut donor, id, false);
        for falling in [false, true] {
            for alive in [false, true] {
                let player = session.world.player;
                session.world.actors[player].actor.health = i16::from(alive);
                let (requests, cue) = collect_requests(
                    &mut session,
                    player,
                    &[
                        Event::Voice(13),
                        Event::Voice(14),
                        Event::Voice(15),
                        if falling {
                            Event::FallDeathMusic
                        } else {
                            Event::DeathMusic
                        },
                    ],
                );
                let death = session.death_voice(cue).unwrap();
                let selected = death.source.as_ref().unwrap().1;
                let sounds = resolve(&mut session, requests, Some(&death));
                assert_eq!(sounds.len(), 3);
                for sound in sounds {
                    assert_eq!(
                        sound.sound.volume == [0; 2],
                        !alive && sound.sound.id == selected,
                        "{id} fall={falling} alive={alive} cue={}",
                        sound.sound.id
                    );
                }
                let (requests, _) = collect_requests(&mut session, player, &[Event::Voice(15)]);
                assert!(
                    resolve(&mut session, requests, None)
                        .iter()
                        .all(|s| s.sound.volume != [0; 2])
                );
            }
        }
    }
}

#[test]
#[ignore = "requires JP, EU and Gaisen discs with isolated TENCHU_T2_CONFIG; pending/new tutorial narration retains the lower-priority fatal effect"]
fn selected_death_voice_preserves_fatal_effect_when_training_narration_wins() {
    let disc = disc();
    let (library, mut donor) = configured_library();
    let mut session = Session::load(&disc, 1, 17).unwrap();
    select(&mut session, &library, &mut donor, "voice:en:disc:1", false);
    let cue = *session
        .world
        .tutorial
        .as_ref()
        .unwrap()
        .data
        .tracks
        .keys()
        .next()
        .unwrap();
    session.world.tutorial.as_mut().unwrap().playing = Some((cue, session.world.tick));
    session.frame.tutorial.cue = Some(cue);
    session.world.actors[session.world.player].actor.health = 0;
    assert!(session.training_audio_pending());
    let player = session.world.player;
    for pending in [false, true] {
        if pending {
            session.training_step();
            session.frame.tutorial.cue = None;
        }
        let (requests, music) =
            collect_requests(&mut session, player, &[Event::Voice(15), Event::DeathMusic]);
        assert!(session.death_voice(music).is_none());
        let sounds = resolve(&mut session, requests, None);
        assert_eq!(sounds.len(), 1);
        assert_eq!(sounds[0].sound.id, 8);
        assert_eq!(sounds[0].sound.volume, [127; 2]);
        session.music.step(&session.world, music);
        session.music.set_death_voice(music, None);
    }
    assert!(session.music.audio(&disc).unwrap().is_some());
    let narration = session
        .training
        .as_mut()
        .unwrap()
        .audio(&disc, session.world.tutorial.as_ref().unwrap())
        .unwrap()
        .unwrap();
    session.music.interrupt();
    assert!(session.music.cue().is_none());
    assert_eq!(
        narration.frames,
        Clip::load(
            &disc,
            &session.world.tutorial.as_ref().unwrap().data.tracks[&cue]
        )
        .unwrap()
        .frames
    );
    assert!(!session.training_audio_pending());
    assert!(session.death_voice(Some(14)).is_some());
}

#[test]
#[ignore = "requires JP, EU and Gaisen discs with isolated TENCHU_T2_CONFIG; real campaign update/audio handoff with fatal weapon contact and queued narration"]
fn selected_death_voice_campaign_handoff_keeps_narration_and_fatal_effect() {
    use crate::tenchu2::native::bleeding_tests::{fixture, prepare_strike};
    use tenchu_core::tenchu2::collision::{DISABLED, WEAPON};
    let disc = disc();
    let (library, mut donor) = configured_library();
    let (mut session, guard) = fixture();
    session.music = Music::load(&disc).unwrap();
    select(&mut session, &library, &mut donor, "voice:en:disc:1", false);
    prepare_strike(&mut session, guard, 0, None, true);
    let player = session.world.player;
    session.world.actors[player].actor.health = 1;
    let body = session.world.instances[player].rig.joints[0];
    let weapon = session
        .world
        .collision
        .slots()
        .iter()
        .find(|s| s.owner == Some(guard) && s.flags & WEAPON != 0)
        .unwrap()
        .model;
    session.world.collision.get_mut(weapon).unwrap().flags &= !DISABLED;
    let point = session.world.scene.world(body).unwrap();
    // Isolate source contact/audio ordering; this is not an ordinary-play route.
    session
        .world
        .collision
        .compute(|model| {
            if model == weapon {
                Ok(point)
            } else {
                session.world.scene.world(model)
            }
        })
        .unwrap();
    assert!(
        session.world.collision.contacts(body).any(|c| session
            .world
            .collision
            .slot(c.index)
            .unwrap()
            .model
            == weapon)
    );

    let mut training = Session::load(&disc, 1, 17).unwrap();
    session.world.tutorial = training.world.tutorial.take();
    session.training = training.training.take();
    let cue = *session
        .world
        .tutorial
        .as_ref()
        .unwrap()
        .data
        .tracks
        .keys()
        .next()
        .unwrap();
    session.world.tutorial.as_mut().unwrap().playing = Some((cue, session.world.tick));
    session.frame.tutorial.cue = Some(cue);
    session.training_step();
    session.frame.tutorial.cue = None;
    let selected = session.models.voice.as_ref().unwrap().bank.clone();
    let narration = Clip::load(
        &disc,
        &session.world.tutorial.as_ref().unwrap().data.tracks[&cue],
    )
    .unwrap();
    let mut playback = start(9);
    playback.content = Content::Gameplay(Box::new(session));
    let update = playback.step(0).unwrap();
    let Content::Gameplay(session) = &playback.content else {
        panic!("left gameplay")
    };
    assert_eq!(session.world.actors[player].actor.health, 0);
    assert_eq!(update.music_cue, None);
    assert_eq!(update.music.as_ref().unwrap().frames, narration.frames);
    assert!(session.music.cue().is_none());
    let (output, receiver) = Output::recording();
    update.play_audio(&output, crate::settings::WeatherMode::Original);
    let commands: Vec<_> = receiver.try_iter().collect();
    assert!(commands.iter().any(
        |c| matches!(c, Command::Music(Some(clip), false) if clip.frames == narration.frames)
    ));
    assert!(
        !commands
            .iter()
            .any(|c| matches!(c, Command::NativeMusic(_, _)))
    );
    assert!(commands.iter().any(|c| matches!(c, Command::Tenchu2Effect(sound) if sound.sound.id == 8 && sound.sound.volume != [0;2] && sound.bank.as_ref().is_some_and(|bank| Arc::ptr_eq(bank, &selected)))));
}
