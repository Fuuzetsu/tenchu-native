#[path = "audio_tests/stage.rs"]
mod stage;
use super::Assets;
use tenchu_assets::kurenai::audio::{Bank, HALF_FRAMES};

pub(super) fn actor_sounds(m: &tenchu_kurenai::mission::Mission, actor: usize) -> Vec<u16> {
    m.hit_events
        .iter()
        .filter_map(|event| match *event {
            tenchu_kurenai::mission::HitEvent::Sound(id, sound, _) if id == actor => Some(sound),
            _ => None,
        })
        .collect()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_sound_banks_and_stream_archive() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut banks = vec![Bank::Common, Bank::Player(0), Bank::Player(1)];
    let mut seen = [false; 75];
    for episode in 0..40 {
        for offset in 0..3 {
            let index = assets.stage_sound_index(episode, offset).unwrap() as usize;
            if !seen[index] {
                banks.push(Bank::Stage { episode, offset });
                seen[index] = true;
            }
        }
    }
    assert_eq!(seen, [true; 75]);
    for block in 0..19 {
        for number in 0..assets.cut_sound_count(block).unwrap() {
            banks.push(Bank::Cutscene { block, number });
        }
    }
    assert_eq!(banks.len(), 174);
    let mut counts = [[0; 3]; 4];
    for bank in banks {
        let sounds = assets.sound_bank(bank).unwrap();
        let category = match bank {
            Bank::Common => 0,
            Bank::Player(_) => 1,
            Bank::Stage { .. } => {
                let mut ids = sounds
                    .exchange
                    .into_iter()
                    .filter(|&id| id != 0)
                    .collect::<Vec<_>>();
                ids.sort_unstable();
                assert!(ids.into_iter().eq(3001..3001 + sounds.samples.len() as u16));
                2
            }
            Bank::Cutscene { .. } => 3,
        };
        for sample in sounds.samples {
            counts[category][0] += 1;
            counts[category][1] += usize::from(sample.loop_start.is_some());
            counts[category][2] += sample.frames.len();
        }
    }
    assert_eq!(
        counts,
        [
            [87, 5, 799960],
            [22, 0, 147532],
            [7314, 253, 82233648],
            [1171, 0, 88453680],
        ]
    );
    let parameters = assets.sound_parameters().unwrap();
    assert_eq!(parameters.len(), 1536);
    assert_eq!(
        parameters.iter().filter(|p| p.pitch_variation != 0).count(),
        108
    );
    let mut frames = 0;
    let mut beginnings = Vec::new();
    for i in 0..75 {
        let track = assets.music_track(i).unwrap();
        let first = assets.music_read(&track, 0, 2).unwrap();
        let final_half = 2 + (track.halves() - 3) / 4 * 4;
        let last = assets.music_read(&track, final_half, 4).unwrap();
        assert_eq!(first.len(), 2 * HALF_FRAMES);
        beginnings.push(first);
        assert_eq!(last.len(), 4 * HALF_FRAMES);
        let used = track.frames() as usize - HALF_FRAMES * final_half as usize;
        assert!(last[used..].iter().all(|&frame| frame == [0; 2]));
        frames += track.frames();
    }
    assert_eq!(frames, 320010496);
    let (disc, cues) = assets.into_music_catalog().unwrap();
    assert_eq!(cues.len(), 75);
    for (cue, first) in cues.iter().zip(beginnings) {
        let mut stream = tenchu_assets::audio::stream::Stream::open(&disc, cue).unwrap();
        let clip = stream.next(&disc).unwrap().unwrap();
        assert_eq!(clip.rate, 48000);
        assert!(clip.frames.starts_with(&first));
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_voice_queue_and_bank_switches() {
    use tenchu_kurenai::{
        audio::{Audio, Event},
        random::Random,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut mixer = Audio::load(&assets).unwrap();
    let mut random = Random::default();
    let mut timer = || 4887;
    for (bank, id) in [
        (Event::None, 22),
        (Event::Player(1), 1001),
        (
            Event::Stage {
                episode: 0,
                offset: 0,
            },
            3098,
        ),
        (
            Event::Cutscene {
                block: 0,
                number: 0,
            },
            4001,
        ),
    ] {
        mixer
            .events(
                &assets,
                [bank, Event::Voice(id, 2)],
                &mut random,
                &mut timer,
            )
            .unwrap();
        let mut heard = false;
        for _ in 0..20 {
            let output = mixer.tick(&assets, false).unwrap();
            heard |= output.iter().any(|&frame| frame != [0; 2]);
        }
        assert!(heard, "{id}");
        mixer
            .event(&assets, Event::Off(id), &mut random, &mut timer)
            .unwrap();
        for _ in 0..2 {
            mixer.tick(&assets, false).unwrap();
        }
        assert!(!mixer.voice_in_use(2));
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stream_interrupts_loop_drain_pause_and_fade() {
    use tenchu_kurenai::audio::{Audio, FRAMES, Music, Status};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut mixer = Audio::load(&assets).unwrap();
    let mut frames = vec![[0; 2]; HALF_FRAMES * 94];
    mixer.music(Music::Loop(55));
    mixer.tick(&assets, false).unwrap();
    mixer.tick(&assets, false).unwrap();
    assert_eq!(mixer.music_status(), Status::Ready);
    let first = mixer.tick(&assets, false).unwrap();
    mixer.mix(&assets, &mut frames[FRAMES..]).unwrap();
    assert!(frames.iter().any(|f| f[0] != f[1]));
    assert!(frames[370432..].iter().all(|&f| f == [0; 2]));
    assert_eq!(mixer.tick(&assets, false).unwrap(), first);
    for _ in 0..6 {
        mixer.tick(&assets, true).unwrap();
    }
    assert_eq!(mixer.music_status(), Status::Paused);
    mixer.tick(&assets, false).unwrap();
    assert_eq!(mixer.music_status(), Status::Playing);
    mixer.music(Music::Once(55));
    for _ in 0..2 {
        mixer.tick(&assets, false).unwrap();
    }
    assert_eq!(mixer.music_status(), Status::Fading);
    for _ in 0..180 {
        mixer.tick(&assets, false).unwrap();
        if mixer.music_status() == Status::Ready {
            break;
        }
    }
    assert_eq!(mixer.music_status(), Status::Ready);
    mixer.tick(&assets, false).unwrap();
    // After the ring first runs dry, the callback requests termination
    // before the second buffered half can play.
    mixer
        .mix(&assets, &mut frames[FRAMES..93 * HALF_FRAMES - 1])
        .unwrap();
    assert_eq!(mixer.music_status(), Status::Playing);
    mixer.mix(&assets, &mut frames[..1]).unwrap();
    assert_eq!(mixer.music_status(), Status::Ended);
    mixer.music(Music::Stop);
    for _ in 0..3 {
        mixer.tick(&assets, false).unwrap();
    }
    assert_eq!(mixer.music_status(), Status::Idle);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stream_queue_during_controller_pause() {
    use tenchu_kurenai::audio::{Audio, Music, Status};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    // The first release cancels a pending pause. The second follows the
    // transfer interrupt that acknowledged it. Neither may lose the track
    // used by main2 to decide whether to send SCP_BGMRestart.
    for fields in [1, 8] {
        let mut mixer = Audio::load(&assets).unwrap();
        mixer.music(Music::Loop(55));
        for _ in 0..3 {
            mixer.tick(&assets, false).unwrap();
        }
        mixer.music(Music::Once(54));
        for _ in 0..fields {
            mixer.tick(&assets, true).unwrap();
        }
        assert_eq!(mixer.track(), Some(55));
        assert!(mixer.music_busy());
        assert_eq!(
            mixer.music_status(),
            if fields == 1 {
                Status::Playing
            } else {
                Status::Paused
            }
        );
        for _ in 0..180 {
            mixer.tick(&assets, false).unwrap();
            if !mixer.music_busy() {
                break;
            }
        }
        assert_eq!(mixer.track(), Some(54));
        assert_eq!(mixer.music_status(), Status::Playing);
        assert!(!mixer.music_busy());
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_ambient_channels_and_story_voice_ids() {
    use tenchu_assets::kurenai::cutscene::Payload;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut totals = Vec::new();
    for stage in (0..=7).chain(19..=26).chain([50]) {
        let events = assets.ambient_sounds(stage).unwrap();
        assert!(events.iter().all(|row| row.len() <= 12));
        totals.push(events.iter().map(Vec::len).sum::<usize>());
    }
    // Stage zero leaves emitter 42 behind a -1 terminator on the fourth row.
    assert_eq!(
        totals,
        [44, 10, 19, 40, 5, 24, 45, 32, 0, 0, 3, 0, 0, 6, 0, 5, 2]
    );

    let mut count = 0;
    let mut reused = Vec::new();
    for episode in 0..18 {
        let program = assets.cutscenes(episode).unwrap();
        for scene in &program.scenes {
            // CUTMAN opcode 72 keeps the preceding bank for the chained scene.
            let number = program
                .scenes
                .iter()
                .find(|parent| {
                    parent.definition.next == scene.definition.id
                        && parent
                            .cuts
                            .iter()
                            .any(|cut| cut.tracks[0].iter().any(|cmd| cmd.opcode() == 0x72))
                })
                .map_or(scene.definition.cut_sound, |parent| {
                    reused.push((episode, parent.definition.id, scene.definition.id));
                    parent.definition.cut_sound
                });
            let samples = assets
                .sound_bank(Bank::Cutscene {
                    block: episode,
                    number: number as u8,
                })
                .unwrap()
                .samples
                .len();
            for cut in &scene.cuts {
                for track in &cut.tracks[1..] {
                    for command in track {
                        let sample = match (command.opcode(), &command.payload) {
                            (0x30 | 0x34, _) => command.argument() as u16,
                            (0x79, Payload::Words(words)) => words[0] as u16,
                            _ => continue,
                        };
                        assert!(
                            usize::from(sample) < samples,
                            "{episode} {sample} >= {samples}"
                        );
                        count += 1;
                    }
                }
            }
        }
    }
    assert_eq!(count, 807);
    assert_eq!(reused, [(7, 2, 6), (8, 2, 6)]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_audio_world_cutscene() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio::{Audio, Event, Music, Status},
        cutscene::Phase,
        game::Request,
        items::Rack,
        mission::Mission,
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut w = World::load(
        &assets,
        Hero::Ayame,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    let mut audio = Audio::load(&assets).unwrap();
    audio.begin_world(&assets, &w).unwrap();
    let mut timer = || 7;
    for _ in 0..4 {
        w.mission.game.music_busy = audio.music_busy();
        w.tick(&Default::default(), Default::default(), &mut timer)
            .unwrap();
        audio.world(&assets, &mut w, &mut timer).unwrap();
        audio.tick(&assets, false).unwrap();
    }
    assert_eq!(audio.music_status(), Status::Playing);
    assert!(!audio.music_busy());
    assert!((20..=23).all(|voice| audio.voice_in_use(voice)));
    let director = &mut w.story.as_mut().unwrap().director;
    director.phase = Phase::ReadSound;
    director.scene = 0;
    w.mission.in_cutscene = true;
    audio.configure(100, 0, false);
    audio.music(Music::Fade);
    let mut spoke = false;
    let mut heard = false;
    let mut waits = [0, 0];
    for _ in 0..400 {
        w.mission.game.music_busy = audio.music_busy();
        w.tick(&Default::default(), Default::default(), &mut timer)
            .unwrap();
        match w.story.as_ref().unwrap().director.phase {
            Phase::PrepareMusic => {
                assert!(audio.music_busy());
                waits[0] += 1;
            }
            Phase::WaitMusic => waits[1] += 1,
            Phase::Initialize => {
                assert!(!audio.music_busy());
                assert_eq!(audio.music_status(), Status::Playing);
                assert_eq!(audio.track(), Some(27));
            }
            _ => (),
        }
        audio.world(&assets, &mut w, &mut timer).unwrap();
        let signal = audio.tick(&assets, false).unwrap();
        if w.mission
            .game
            .requests
            .contains(&Request::Audio(Event::SceneVoice(4016, 4)))
        {
            spoke = true;
        }
        heard |= spoke && signal.into_iter().any(|s| s != [0; 2]);
    }
    assert!(waits[0] > 2);
    assert_eq!(waits[1], 3);
    assert_eq!(audio.track(), Some(27));
    assert!(spoke && heard);
    audio.end_world();
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_ambient_delay_precedes_the_player_restore() -> tenchu_assets::Result<()> {
    use glam::Vec3;
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio::{Audio, Event},
        cutscene::Phase,
        game::Request,
        input::{Port, START},
        items::Rack,
        mission::Mission,
        player::Control,
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut delays = Vec::new();
    for episode in [7, 8] {
        let mut w = World::load(
            &assets,
            Hero::for_episode(episode).unwrap(),
            0,
            Mission::new(episode.into(), 1),
            0,
            &Rack::from_save([-1; 100]),
        )?;
        let mut audio = Audio::load(&assets)?;
        audio.begin_world(&assets, &w)?;
        let source = audio
            .emitters()
            .map(|(e, _)| *e)
            .find(|e| e.position == [9000., -1300., -8800.])
            .unwrap();
        assert_eq!((source.sound, source.audible_radius), (3150, 700.));
        let point = Vec3::from(source.position);
        let distance =
            |w: &World| (w.player.actor.position + Vec3::Y * w.player.actor.height).distance(point);
        let mut elapsed = None;
        for _ in 0..400 {
            let mut port = Port::default();
            let d = &w.story.as_ref().unwrap().director;
            if d.phase == Phase::Playing && d.playback.frame > 0 {
                port.digital.held = START;
            }
            let before = distance(&w);
            let pause = audio.tick_world(
                &assets,
                &mut w,
                [&port; 2],
                [Control::default(); 2],
                &mut || 7,
            )?;
            audio.tick_after_tasks(&assets, pause, w.mission.game.paused)?;
            if w.mission
                .game
                .requests
                .contains(&Request::Audio(Event::Ambient(true)))
            {
                // ResumeSeEvent runs with the actor still on the cutscene track.
                // Restoring the mission warp takes the listener inside the radius.
                assert!((796.0..797.).contains(&before));
                assert!((401.0..402.).contains(&distance(&w)));
                elapsed = Some(0);
            }
            if let Some(tick) = elapsed.as_mut() {
                let audible = audio
                    .emitters()
                    .any(|(e, playing)| e.position == source.position && playing);
                if audible {
                    delays.push(*tick);
                    break;
                }
                *tick += 1;
            }
        }
    }
    assert_eq!(delays, [4, 4]);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_room_load_leaves_playback_running_and_holds_new_tracks() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio::{Audio, Music, PauseState, Status},
        items::Rack,
        mission::Mission,
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut world = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    let mut audio = Audio::load(&assets).unwrap();
    let mut uninterrupted = Audio::load(&assets).unwrap();
    let mut start = Audio::load(&assets).unwrap();
    for mixer in [&mut audio, &mut uninterrupted] {
        mixer.music(Music::Loop(55));
        for _ in 0..3 {
            mixer.tick(&assets, false).unwrap();
        }
    }
    start.music(Music::Loop(55));
    world.mission.game.requests.clear();
    for field in 0..12 {
        let pause = PauseState::sample(&world);
        // AgeDynLoadingCompCheck runs inside TaskSysMain. The flag changes
        // during this field, after the pause input check but before BGM.
        let loading = field < 8;
        world.mission.game.paused = loading;
        world.streaming.load_pause = loading;
        world.mission.hit_events.clear();
        if matches!(field, 0 | 8) {
            let sound = world.player.actor.sound_event(1);
            world.mission.hit_events.push(sound);
        }
        // Sound 1 has nonzero pitch variation on this disc. Its RNG
        // request shows which fields actually dispatch the ProLogic task.
        let mut draws = 0;
        start
            .world_tasks(&assets, &mut world, pause, &mut || {
                draws += 1;
                7
            })
            .unwrap();
        assert_eq!(draws, usize::from(matches!(field, 0 | 9)));
        let samples = audio.tick_after_tasks(&assets, pause, loading).unwrap();
        assert!(
            samples == uninterrupted.tick(&assets, false).unwrap(),
            "field {field}"
        );
        assert_eq!(audio.music_status(), Status::Playing);
        start.tick_after_tasks(&assets, pause, loading).unwrap();
        if field >= 1 {
            assert_eq!(
                start.music_status(),
                if loading {
                    Status::Ready
                } else {
                    Status::Playing
                }
            );
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_spatial_task_pause_and_retired_source() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio::Audio,
        items::Rack,
        mission::{HitEvent, Mission},
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut w = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    let mut audio = Audio::load(&assets).unwrap();
    audio.begin_world(&assets, &w).unwrap();
    audio.configure(100, 0, false);
    w.mission.game.requests.clear();
    w.mission.hit_events.clear();
    // A one-shot posted just before the source object left the object list.
    w.mission
        .hit_events
        .push(HitEvent::Sound(0x10000, 38, w.player.actor.position));
    for (event, system) in [(true, false), (false, true)] {
        w.mission.game.event_active = event;
        w.mission.game.paused = system;
        audio.world(&assets, &mut w, &mut || panic!()).unwrap();
        assert!(
            audio
                .tick(&assets, false)
                .unwrap()
                .iter()
                .all(|&s| s == [0; 2])
        );
        w.mission.hit_events.clear();
    }
    // Player-only pauses still dispatch group 3. No lookup can recover the
    // object's position here, so the first sample must use the original pose.
    w.mission.game.paused = false;
    w.mission.game.player_pauses = 1;
    audio.world(&assets, &mut w, &mut || 8723).unwrap();
    assert!(
        audio
            .tick(&assets, false)
            .unwrap()
            .iter()
            .any(|&s| s != [0; 2])
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_concealment_audio() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio::Audio,
        items::Rack,
        mission::{HitEvent, Mission},
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut w = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    let mut audio = Audio::load(&assets).unwrap();
    audio.begin_world(&assets, &w).unwrap();
    audio.configure(100, 0, false);
    let actor = w.player.actor.id;
    w.mission.game.requests.clear();
    let mut heard = false;
    for tick in 0..=36 {
        w.mission.hit_events.clear();
        if tick == 0 {
            w.mission.hit_events.push(HitEvent::ObjectLoop {
                actor,
                sound: 18,
                position: w.player.actor.position,
            });
        } else if tick == 32 {
            w.mission
                .hit_events
                .push(HitEvent::StopObjectLoop { actor, sound: 18 });
        }
        audio.world(&assets, &mut w, &mut || 0).unwrap();
        heard |= audio
            .tick(&assets, false)
            .unwrap()
            .iter()
            .any(|&f| f != [0; 2]);
        if tick == 31 {
            assert!(audio.voice_in_use(1));
        }
    }
    assert!(heard);
    assert!(!audio.voice_in_use(1));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_priority_of_actor_stealth_and_display_sounds() -> tenchu_assets::Result<()> {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio::{Audio, Event},
        game::Request,
        input::Port,
        items::Rack,
        mission::{GameMode, Mission},
        player::Control,
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut mission = Mission::new(0, 1);
    mission.mode = GameMode::Direct;
    let mut world = World::load(
        &assets,
        Hero::Ayame,
        0,
        mission,
        0,
        &Rack::from_save([-1; 100]),
    )?;
    let port = Port::default();
    for _ in 0..5 {
        world.tick(&port, Control::default(), &mut || 7)?;
    }
    // Concealment expires in the player task, claiming voice 1. The
    // assassination cue plays immediately on voice 2 at priority 20000,
    // before ProLogicInit keys voice 1 at priority 32000.
    world.player.actor.status |= 8;
    world.player.actor.status_time = 0;
    world.mission.stealth_effects = 1;
    let mut audio = Audio::load(&assets)?;
    audio.begin_world(&assets, &world)?;
    let pause = audio.tick_world(
        &assets,
        &mut world,
        [&port; 2],
        [Control::default(); 2],
        &mut || 7,
    )?;
    assert_eq!(actor_sounds(&world.mission, world.player.actor.id), [62]);
    assert!(
        world
            .mission
            .game
            .requests
            .contains(&Request::Audio(Event::Sound(20)))
    );
    audio.tick_after_tasks(&assets, pause, false)?;
    // The Japanese bank gives 9492 samples to cue 62 and 13636 to cue
    // 20. At tick 62 the former has ended even at its lowest pitch.
    for _ in 1..62 {
        audio.tick(&assets, false)?;
    }
    assert!(!audio.voice_in_use(1));
    assert!(audio.voice_in_use(2));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_prologic_pitch_precedes_weapon_highlights() -> tenchu_assets::Result<()> {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio::Audio,
        input::Port,
        items::Rack,
        mission::{GameMode, Mission},
        player::Control,
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let sample = |play| -> tenchu_assets::Result<_> {
        let mut mission = Mission::new(0, 1);
        mission.mode = GameMode::Direct;
        let mut world = World::load(
            &assets,
            Hero::Rin,
            0,
            mission,
            0,
            &Rack::from_save([-1; 100]),
        )?;
        let mut audio = Audio::load(&assets)?;
        audio.begin_world(&assets, &world)?;
        if play {
            audio.position(1, world.player.actor.position);
        }
        let mut draws = 0usize;
        audio.tick_world(
            &assets,
            &mut world,
            [&Port::default(); 2],
            [Control::default(); 2],
            &mut || {
                draws += 1;
                83
            },
        )?;
        Ok((draws, world.display.highlight))
    };
    let (draws, quiet) = sample(false)?;
    let (other, audible) = sample(true)?;
    // The last task adds one pitch draw immediately before the four
    // modelListDisplay samples, shifting all four tint components.
    assert_eq!(other, draws + 1);
    assert_eq!(audible[..3], quiet[1..]);
    assert_ne!(audible, quiet);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_mouse_loop_uses_pre_move_pose() -> tenchu_assets::Result<()> {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio::Audio,
        input::{Pad, Port, TRIANGLE},
        items::Rack,
        mission::{GameMode, HitEvent, Mission},
        player::Control,
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut mission = Mission::new(0, 1);
    mission.mode = GameMode::Direct;
    let mut w = World::load(
        &assets,
        Hero::Rin,
        0,
        mission,
        0,
        &Rack::from_save([-1; 100]),
    )?;
    let mut port = Port::default();
    for _ in 0..8 {
        w.tick(&port, Control::default(), &mut || 0)?;
    }
    w.player.actor.inventory = Default::default();
    assert!(w.player.actor.inventory.add(0x2736, 1));
    let mut audio = Audio::load(&assets)?;
    audio.begin_world(&assets, &w)?;
    let mut steps = 0;
    let mut voice = 0;
    let mut idle = 0;
    for tick in 0..50 {
        port.update(Pad {
            buttons: TRIANGLE,
            left: if (35..42).contains(&tick) {
                [127, 254]
            } else {
                [127, 127]
            },
            ..Default::default()
        });
        let mouse = |w: &World| {
            w.mission
                .items
                .items
                .iter()
                .find(|item| item.code == 0x2736)
                .map(|item| item.body.position)
        };
        let before = mouse(&w);
        let pause = audio.tick_world(
            &assets,
            &mut w,
            [&port; 2],
            [Control::default(); 2],
            &mut || 0,
        )?;
        let motor = audio.item_loops().find(|s| s.channel == 3);
        let request = w.mission.hit_events.iter().find_map(|event| match *event {
            HitEvent::LoopSound {
                channel: 3,
                position,
                ..
            } => Some(position),
            _ => None,
        });
        if let Some(point) = request {
            let source = motor.unwrap();
            assert_eq!(source.sound, 0x45);
            assert_eq!(Some(point), mouse(&w));
            assert_ne!(Some(point), before);
            if steps == 0 {
                // The mouse requests channel 3 after moving. Its first
                // point is captured directly by K2SE_GObjLoopSeOn.
                voice = source.voice;
                assert_eq!(source.position, point);
                assert!(
                    audio
                        .ambient_clip(source.sound)?
                        .frames
                        .iter()
                        .any(|s| *s != [0; 2])
                );
            } else {
                assert_eq!(source.voice, voice);
                assert_eq!(Some(source.position), before);
            }
            steps += 1;
        } else if steps > 0 {
            idle += 1;
            assert_eq!(motor.is_some(), idle <= 2);
        }
        audio.tick_after_tasks(&assets, pause, w.mission.game.paused)?;
    }
    assert_eq!((steps, idle), (7, 8));
    assert!(!audio.voice_in_use(voice));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_item_loops_around_pause() -> tenchu_assets::Result<()> {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio::Audio,
        items::Rack,
        mission::{HitEvent, Mission},
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )?;
    let mut audio = Audio::load(&assets)?;
    audio.begin_world(&assets, &w)?;
    w.mission.game.requests.clear();
    w.mission.hit_events.clear();
    // BeeHouse (9150) requests a loop before LP_SE (9990) copies positions.
    // The mouse (10000) requests its loop afterwards.
    for channel in [4, 3] {
        w.mission.hit_events.push(HitEvent::LoopSound {
            item: 0x10000 + usize::from(channel),
            channel,
            position: w.player.actor.position,
        });
    }
    audio.world(&assets, &mut w, &mut || 0)?;
    audio.tick(&assets, false)?;
    w.mission.hit_events.clear();
    let voices: Vec<_> = audio.item_loops().map(|s| s.voice).collect();
    assert_eq!(voices.len(), 2);
    assert_ne!(voices[0], voices[1]);
    // An event suspends both tasks. A system pause dispatches LP_SE only.
    for (event, expected) in [
        (true, vec![3, 4]),
        (false, vec![3, 4]),
        (false, vec![3]),
        (false, vec![]),
    ] {
        w.mission.game.event_active = event;
        w.mission.game.paused = !event;
        audio.world(&assets, &mut w, &mut || 0)?;
        assert_eq!(
            audio.item_loops().map(|s| s.channel).collect::<Vec<_>>(),
            expected
        );
        audio.tick(&assets, false)?;
        assert!(voices.iter().all(|&v| audio.voice_in_use(v)));
    }
    // ProLogicLoopMain consumes the pending stops on resume.
    w.mission.game.paused = false;
    for _ in 0..4 {
        audio.world(&assets, &mut w, &mut || 0)?;
        audio.tick(&assets, false)?;
    }
    assert!(voices.iter().all(|&v| !audio.voice_in_use(v)));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_distant_loop_gain() -> tenchu_assets::Result<()> {
    use glam::Vec3;
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio::{Audio, Event},
        items::Rack,
        mission::{HitEvent, Mission},
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )?;
    w.mission.game.requests.clear();
    // Keep the loop at the camera's left and change only the listener
    // distance. The signed attenuation differs by exactly 0x10000.
    let position = w
        .projection()
        .view
        .inverse()
        .transform_point3(Vec3::NEG_X * 1024.)
        .round();
    let mut record = |distance| -> tenchu_assets::Result<_> {
        let mut audio = Audio::load(&assets)?;
        audio.begin_world(&assets, &w)?;
        audio.event(
            &assets,
            Event::Ambient(false),
            &mut w.mission.random,
            &mut || 0,
        )?;
        w.player.actor.position = position + Vec3::X * distance - Vec3::Y * w.player.actor.height;
        w.mission.hit_events.clear();
        w.mission.hit_events.push(HitEvent::LoopSound {
            item: 0x10001,
            channel: 1,
            position,
        });
        audio.world(&assets, &mut w, &mut || 0)?;
        let initial = audio.tick(&assets, false)?;
        w.mission.hit_events.clear();
        audio.world(&assets, &mut w, &mut || 0)?;
        Ok([initial, audio.tick(&assets, false)?])
    };
    let near = record(2808.)?;
    let far = record(11000.)?;
    for (index, (a, b)) in near.iter().zip(&far).enumerate() {
        assert!(a.iter().any(|&frame| frame != [0; 2]));
        for (left, right) in a.iter().zip(b) {
            assert_eq!(left, right, "item loop field {index}");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_loop_arbitration() -> tenchu_assets::Result<()> {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio::Audio,
        input::{Pad, Port, TRIANGLE},
        items::Rack,
        mission::{GameMode, HitEvent, Mission},
        player::Control,
        world::World,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    use glam::Vec3;
    for code in [0x2721, 0x2736] {
        let mut mission = Mission::new(0, 1);
        mission.mode = GameMode::Direct;
        let mut w = World::load(
            &assets,
            Hero::Rin,
            0,
            mission,
            0,
            &Rack::from_save([-1; 100]),
        )?;
        w.enable_coop(&assets, 0)?;
        let mut port = Port::default();
        for _ in 0..8 {
            w.tick_coop([&port; 2], [Control::default(); 2], &mut || 0)?;
        }
        for player in [&mut w.player, &mut w.partner.as_mut().unwrap().player] {
            player.actor.inventory = Default::default();
            assert!(player.actor.inventory.add(code, 1));
        }
        let mut audio = Audio::load(&assets)?;
        audio.begin_world(&assets, &w)?;
        let mut before = [Vec3::ZERO; 2];
        let mut held = [0.; 2];
        let mut voice = None;
        for tick in 0..=37 {
            if code == 0x2736 && matches!(tick, 33 | 35) {
                // Move P2's idle mouse outside NinguDispCheck, then back
                // inside the area, farther away than P1's mouse.
                let mouse = w
                    .mission
                    .items
                    .items
                    .iter_mut()
                    .find(|item| item.code == code && item.owner == Some(1))
                    .unwrap();
                mouse.body.position.x += if tick == 33 { 5000. } else { -4500. };
                before[1] = mouse.body.position;
            }
            port.update(Pad {
                buttons: if tick == 0 || code == 0x2736 {
                    TRIANGLE
                } else {
                    0
                },
                ..Default::default()
            });
            let pause = audio.tick_world(
                &assets,
                &mut w,
                [&port; 2],
                [Control::default(); 2],
                &mut || 0,
            )?;
            let count = w
                .mission
                .hit_events
                .iter()
                .filter(|event| matches!(event, HitEvent::LoopSound { channel: 1, .. }))
                .count();
            let items = [0, 1].map(|owner| {
                w.mission
                    .items
                    .items
                    .iter()
                    .find(|item| item.code == code && item.owner == Some(owner))
                    .unwrap()
            });
            let positions = items.map(|item| item.body.position);
            let distance = items.map(|item| item.camera_distance_squared());
            let active = audio.item_loops().find(|s| s.channel == 1);
            let start = if code == 0x2736 { 30 } else { 34 };
            if tick < start {
                assert_eq!(count, 0);
                assert!(active.is_none());
            } else {
                assert_eq!(count, 2);
                let source = active.unwrap();
                assert_eq!(source.voice, *voice.get_or_insert(source.voice));
                // The first positional cue is copied at the first request.
                // Later ticks use the previous field's winning object.
                let expected = if tick == start {
                    positions[0]
                } else if code == 0x2736 && tick == 37 {
                    before[0]
                } else {
                    before[1]
                };
                assert_eq!(source.position, expected, "item {code}, tick {tick}");
            }
            match (code, tick) {
                // Firecracker noise runs after its own model request. P2
                // wins immediately after both mounted distances were equal.
                (0x2721, 33) => assert_eq!(distance, [10000.; 2]),
                (0x2721, 34) => assert!(distance[1] < distance[0]),
                // Movement outside the active area leaves the stored
                // distance intact. On re-entry the motor requests its
                // loop before its model request, so P2 wins once more.
                (0x2736, 32) => {
                    assert!(distance[1] < distance[0]);
                    held = distance;
                }
                (0x2736, 33 | 34) => assert_eq!(distance[1], held[1]),
                (0x2736, 35 | 36) => assert!(distance[1] > distance[0]),
                _ => {}
            }
            before = positions;
            audio.tick_after_tasks(&assets, pause, w.mission.game.paused)?;
        }
    }
    Ok(())
}
