use super::Assets;
use tenchu_assets::kurenai::audio::{Bank, HALF_FRAMES};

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
    for i in 0..75 {
        let track = assets.music_track(i).unwrap();
        let first = assets.music_read(&track, 0, 2).unwrap();
        let final_half = 2 + (track.halves() - 3) / 4 * 4;
        let last = assets.music_read(&track, final_half, 4).unwrap();
        assert_eq!(first.len(), 2 * HALF_FRAMES);
        assert_eq!(last.len(), 4 * HALF_FRAMES);
        let used = track.frames() as usize - HALF_FRAMES * final_half as usize;
        assert!(last[used..].iter().all(|&frame| frame == [0; 2]));
        frames += track.frames();
    }
    assert_eq!(frames, 320010496);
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
