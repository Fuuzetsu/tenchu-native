use super::*;
use tenchu_assets::audio::{
    adpcm::Sample,
    bank::{Program, Tone},
    voice::{CombatSound, Sourced},
};

mod voices;

fn bank() -> Arc<Bank> {
    Arc::new(Bank {
        volume: 127,
        pan: 64,
        programs: vec![Some(Program {
            volume: 127,
            pan: 64,
            tones: vec![
                Tone {
                    mode: 4,
                    volume: 127,
                    pan: 64,
                    center: 36,
                    fine: 0,
                    adsr: [0x000f, 0x1fc0],
                    sample: 0
                };
                16
            ],
        })],
        samples: vec![Sample {
            frames: vec![4000; 4410],
            loop_start: None,
        }],
    })
}

#[test]
fn combat_replacement_commands_preserve_unmarked_effects_and_original_fallback() {
    let source = bank();
    let block = Arc::new(Clip {
        rate: 8000,
        frames: vec![[8000, -2000]; 800],
    });
    let clash = Arc::new(Clip {
        rate: 96000,
        frames: vec![[-4000, 6000]; 9600],
    });
    for native in [false, true] {
        for marker in [None, Some(CombatSound::Block), Some(CombatSound::Clash)] {
            for enabled in [false, true] {
                let (sender, receiver) = mpsc::channel();
                let mut playback = Playback::new(48000, receiver);
                let mut expected = Mixer::new(48000);
                sender.send(Command::Bank(source.clone())).unwrap();
                if enabled {
                    sender
                        .send(Command::CombatSounds([
                            Some(block.clone()),
                            Some(clash.clone()),
                        ]))
                        .unwrap();
                }
                let clip = enabled
                    .then(|| match marker {
                        Some(CombatSound::Block) => Some(block.clone()),
                        Some(CombatSound::Clash) => Some(clash.clone()),
                        None => None,
                    })
                    .flatten();
                if native {
                    sender
                        .send(Command::Tenchu2Effect(Sourced {
                            sound: tenchu_core::tenchu2::audio::Sound {
                                id: 3,
                                slot: 7,
                                note: 36,
                                volume: [30, 90],
                            },
                            bank: Some(source.clone()),
                            combat: marker,
                            player_death: None,
                            campaign_sound: None,
                            context: None,
                        }))
                        .unwrap();
                    if let Some(clip) = clip {
                        expected.replace_effect_stereo(7, clip, [30, 90]);
                    } else {
                        expected.play_at_from(&source, 7, 3, [30, 90], 36);
                    }
                } else {
                    sender
                        .send(Command::Effect(Sourced {
                            sound: Sound {
                                id: 3,
                                volume: 90,
                                pan: 20,
                            },
                            bank: Some(source.clone()),
                            combat: marker,
                            player_death: None,
                            campaign_sound: None,
                            context: None,
                        }))
                        .unwrap();
                    if let Some(clip) = clip {
                        expected.replace_effect(clip, 90, 20);
                    } else {
                        expected.play_from(&source, 3, 90, 20);
                    }
                }
                playback.update();
                for _ in 0..500 {
                    assert_eq!(playback.mixer.frame(), expected.frame());
                }
                // Restoring disc sounds applies to the next event, including after a bank restore.
                sender.send(Command::CombatSounds([None, None])).unwrap();
                sender.send(Command::Bank(source.clone())).unwrap();
                sender
                    .send(Command::Effect(Sourced {
                        sound: Sound::local(3),
                        bank: None,
                        combat: marker,
                        player_death: None,
                        campaign_sound: None,
                        context: None,
                    }))
                    .unwrap();
                expected.set_bank(source.clone());
                expected.play(3, 126, 64);
                playback.update();
                for _ in 0..500 {
                    assert_eq!(playback.mixer.frame(), expected.frame());
                }
            }
        }
    }
}

fn stream(rate: u32, length: usize, base: i16) -> Arc<Clip> {
    Arc::new(Clip {
        rate,
        frames: (0..length)
            .map(|i| [base + (i % 3000) as i16, -base])
            .collect(),
    })
}

#[test]
fn native_battle_edits_and_resumes_use_current_files_without_restarting_the_cue() {
    for cue in [9, 10] {
        let source = stream(8000, 1200, 1000);
        let short = stream(8000, 31, 4000);
        let long = stream(8000, 6000, 8000);
        let (sender, receiver) = mpsc::channel();
        let mut playback = Playback::new(8000, receiver);
        playback.mixer.volume = 1.0;
        let send = |command| sender.send(command).unwrap();
        let tracks = |clip| {
            let mut tracks = [None, None];
            tracks[usize::from(cue - 9)] = clip;
            Command::BattleTracks(tracks)
        };
        send(Command::NativeMusic(cue, source.clone()));
        playback.update();
        let check = |playback: &mut Playback, clip: &Clip, start: usize, count: usize| {
            for time in start..start + count {
                let expected = if time < source.frames.len() {
                    clip.frames[time % clip.frames.len()].map(|v| f32::from(v) / 32768.0)
                } else {
                    [0.0; 2]
                };
                let actual = playback.mixer.frame();
                for channel in 0..2 {
                    assert!((actual[channel] - expected[channel]).abs() < 0.000001);
                }
            }
        };
        check(&mut playback, &source, 0, 173);
        send(tracks(Some(short.clone())));
        playback.update();
        check(&mut playback, &short, 173, 223);
        send(Command::Pause {
            paused: true,
            music_while_paused: false,
        });
        send(tracks(Some(long.clone())));
        playback.update();
        for _ in 0..500 {
            assert_eq!(playback.mixer.frame(), [0.0; 2]);
        }
        send(Command::Pause {
            paused: false,
            music_while_paused: false,
        });
        playback.update();
        check(&mut playback, &long, 396, 319);
        send(tracks(None));
        playback.update();
        check(&mut playback, &source, 715, 500);
        send(tracks(Some(short.clone())));
        playback.update();
        assert_eq!(
            playback.mixer.frame(),
            [0.0; 2],
            "an expired source cue stays stopped"
        );

        // A saved source cue seeks the currently selected local file, even when
        // it has looped many times or the old source cue is already exhausted.
        send(Command::NativeMusic(cue, source.clone()));
        send(Command::SeekMusic(0.1));
        playback.update();
        check(&mut playback, &short, 800, 420);
        send(Command::NativeMusic(cue, source.clone()));
        send(Command::SeekMusic(0.2));
        playback.update();
        assert_eq!(playback.mixer.frame(), [0.0; 2]);
        send(tracks(None));
        playback.update();
        assert_eq!(playback.mixer.frame(), [0.0; 2]);
    }
}

#[test]
fn battle_tracks_leave_other_cues_and_streamed_voice_priority_unchanged() {
    let source = stream(37_800, 1890, 1500);
    let custom = stream(8000, 20, 8000);
    for rate in [44_100, 48_000] {
        for cue in 1..=19 {
            let (sender, receiver) = mpsc::channel();
            let mut playback = Playback::new(rate, receiver);
            let mut expected = Mixer::new(rate);
            sender
                .send(Command::BattleTracks([
                    Some(custom.clone()),
                    Some(custom.clone()),
                ]))
                .unwrap();
            sender
                .send(Command::NativeMusic(9, source.clone()))
                .unwrap();
            // Another native request (death/fall included), or a generic
            // tutorial/story stream, replaces the previous battle immediately.
            if [9, 10].contains(&cue) {
                sender
                    .send(Command::Music(Some(source.clone()), false))
                    .unwrap();
            } else {
                sender
                    .send(Command::NativeMusic(cue, source.clone()))
                    .unwrap();
            }
            expected.music(Some(source.clone()), false);
            playback.update();
            for frame in 0..rate / 10 {
                if frame == 73 {
                    sender.send(Command::BattleTracks([None, None])).unwrap();
                    playback.update();
                }
                assert_eq!(playback.mixer.frame(), expected.frame());
            }
            sender.send(Command::Music(None, false)).unwrap();
            sender
                .send(Command::BattleTracks([
                    Some(custom.clone()),
                    Some(custom.clone()),
                ]))
                .unwrap();
            playback.update();
            assert_eq!(playback.mixer.frame(), [0.0; 2]);
        }
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
#[ignore = "requires TENCHU_DISC and TENCHU_RETAIL_TAPE with Mission 4"]
fn recorded_mission_four_returns_to_audible_stage_music() {
    let disc = std::env::var_os("TENCHU_DISC").unwrap();
    let assets = crate::startup::open(disc.as_ref()).unwrap();
    let tape =
        crate::retail::tape::Tape::open(std::env::var_os("TENCHU_RETAIL_TAPE").unwrap().as_ref())
            .unwrap();
    let mission = &tape.missions[3];
    let mut game = mission.initial.load(&assets).unwrap();
    assert_eq!(game.mission.stage.id, 9);
    let (mut audio, commands) = crate::audio::tests::recording(disc.as_ref(), &assets);
    let mut playback = Playback::new(48000, commands);
    playback.mixer.effects_volume = 0.;
    let mut resumed = false;
    let mut frames = [[0.; 2]; 1600];
    let mut ticks = 0;
    let mut audible = 0;
    for update in &mission.updates {
        while game.cinematic.tail > 0 {
            game.step(0).unwrap();
            audio.tick(&game, None, Default::default(), []).unwrap();
        }
        update.apply(&mut game).unwrap();
        audio.tick(&game, None, Default::default(), []).unwrap();
        if game.music.contains(&Some(126)) {
            let stage = audio.catalog.event(126).unwrap().clone();
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            while !audio.track_ready(&stage) {
                audio.poll();
                assert!(
                    std::time::Instant::now() < deadline,
                    "Stage music did not load"
                );
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            resumed = true;
        }
        playback.update();
        if resumed {
            playback.mixer.render(&mut frames);
            assert!(
                playback.mixer.music_seconds().is_some(),
                "Music stopped at field {}",
                update.field
            );
            ticks += 1;
            audible += usize::from(frames.iter().any(|sample| *sample != [0.; 2]));
            if ticks == 300 {
                break;
            }
        }
    }
    assert!(
        ticks == 300 && audible > 240,
        "{audible} audible ticks / {ticks}"
    );
}
