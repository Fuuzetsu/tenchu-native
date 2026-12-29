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
