use super::*;
use tenchu_assets::audio::bank::Bank;
use tenchu_audio::{
    Mixer,
    library::{Library, Original},
};

#[test]
#[ignore = "requires TENCHU_DISC and TENCHU2_DISC; verifies all nonempty cues in actual T1/T2 banks, original PCM parity and replacements"]
fn owned_bank_sounds_keep_original_pcm_and_support_individual_replacement() {
    let t1 = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let game = crate::session::Options::default().load(&t1).unwrap();
    let t2 = crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let mut banks: Vec<Arc<Bank>> = vec![
        Arc::new(crate::audio::game_bank(&t1, &game).unwrap()),
        Arc::new(tenchu_assets::tenchu2::audio::menu(&t2).unwrap()),
    ];
    for hero in 0..3 {
        banks.push(Arc::new(
            tenchu_assets::tenchu2::audio::sound_bank(&t2, hero, 0).unwrap(),
        ));
    }
    let replacement = asset(-8000).clip().unwrap();
    let mut total = 0;
    for (index, bank) in banks.into_iter().enumerate() {
        let library = Arc::new(Mutex::new(Library::default()));
        let mut actual = Mixer::new(48000);
        actual.set_library(library.clone());
        actual.set_bank(bank.clone());
        let mut expected = Mixer::new(48000);
        expected.set_bank(bank.clone());
        let mut count = 0;
        for (program, p) in bank.programs.iter().enumerate() {
            let Some(p) = p else {
                continue;
            };
            for (tone, t) in p.tones.iter().enumerate() {
                if bank
                    .samples
                    .get(t.sample)
                    .is_none_or(|s| s.frames.is_empty())
                {
                    continue;
                }
                let id = (program * 16 + tone) as i16;
                library.lock().unwrap().install(false, BTreeMap::new());
                actual.clear_effects();
                expected.clear_effects();
                actual.play_at(5, id, [100, 60], 36);
                expected.play_at(5, id, [100, 60], 36);
                for _ in 0..1000 {
                    assert_eq!(actual.frame(), expected.frame(), "bank {index}, sound {id}");
                }
                let recent = library.lock().unwrap().recent[0].clone();
                assert!(
                    matches!(recent.original, Original::Voice { id: source_id, .. } if source_id == id)
                );
                library.lock().unwrap().install(
                    true,
                    [(
                        recent.id.clone(),
                        Rule {
                            clips: vec![replacement.clone()],
                            gain: 1.0,
                            muted: false,
                            selection: Selection::First,
                        },
                    )]
                    .into(),
                );
                actual.clear_effects();
                actual.play_at(5, id, [100, 0], 36);
                let frame = actual.frame();
                assert_eq!(frame[1], 0.0);
                if bank.volume > 0 && p.volume > 0 && t.volume > 0 {
                    assert!(frame[0] < 0.0, "bank {index}, sound {id}");
                }
                assert_eq!(library.lock().unwrap().recent[0].id, recent.id);
                count += 1;
            }
        }
        eprintln!(
            "Sound library: bank {index}: {count} owned cues retain original PCM and use isolated replacements"
        );
        assert!(count > 16);
        total += count;
    }
    assert!(total > 200);
}

#[test]
#[ignore = "requires TENCHU_DISC; verifies all five retail movie soundtracks decode and have portable pack identities, including silent beds behind banked voices"]
fn owned_movie_soundtracks_have_portable_source_identities() {
    use tenchu_assets::{
        audio::stream::{Clip, Track},
        frontend::Movie,
    };
    let disc = crate::source::open_disc(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let mut ids = std::collections::BTreeSet::new();
    for movie in [
        Movie::Opening,
        Movie::Training,
        Movie::Rikimaru,
        Movie::Ayame,
        Movie::Credits,
    ] {
        let file = disc.find(movie.path()).unwrap();
        let clip = Clip::load(
            &disc,
            &Track {
                encoding: tenchu_assets::audio::stream::Encoding::Xa,
                path: movie.path().into(),
                channel: 1,
                start: 0,
                end: file.size.div_ceil(2048),
                repeat: false,
            },
        )
        .unwrap();
        assert!(clip.frames.len() > clip.rate as usize);
        let id = tenchu_audio::library::stream_id(&clip);
        assert!(tenchu_audio::library::valid_id(&id));
        ids.insert(id);
        eprintln!(
            "{}: {:.2} seconds of source audio with a portable sound ID (audible: {})",
            movie.path(),
            clip.frames.len() as f64 / f64::from(clip.rate),
            clip.frames.iter().any(|f| f[0] != 0 || f[1] != 0)
        );
    }
    assert!(ids.len() >= 2);
}
