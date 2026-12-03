use super::*;
use crate::tenchu2::native::campaign::{Content, Playback};
use tenchu_assets::tenchu2::campaign::{Campaign, Kind};

mod introductions;
mod titles;

fn disc(variable: &str) -> Disc<crate::source::DiscSource> {
    crate::source::open_disc(std::env::var_os(variable).unwrap().as_ref()).unwrap()
}

#[test]
#[ignore = "requires TENCHU2_DISC and TENCHU2_EU_DISC; all campaign movie frame tables, complete STR interleaving and XA durations"]
fn regional_campaign_movies_use_their_encoded_cadence() {
    let campaign = Campaign::load(&disc("TENCHU2_DISC")).unwrap();
    for variable in ["TENCHU2_DISC", "TENCHU2_EU_DISC"] {
        let disc = disc(variable);
        let resources: std::collections::BTreeSet<_> = campaign
            .sequences
            .iter()
            .filter(|row| row.kind == Kind::Movie)
            .map(|row| row.resource)
            .collect();
        assert_eq!(resources.len(), 10);
        for resource in resources {
            let descriptor = frontend::Movie::load(&disc, resource).unwrap().unwrap();
            let entry = disc.find(&descriptor.audio.path).unwrap();
            let mut frames = Vec::new();
            for offset in 0..entry.size.div_ceil(2048) {
                let sector = disc.xa_sector(entry.sector + offset).unwrap();
                let data = &sector[8..2056];
                if data[..6] == [0x60, 0x01, 0x01, 0x80, 0, 0] {
                    frames.push((offset, u32::from_le_bytes(data[8..12].try_into().unwrap())));
                }
            }
            assert_eq!(frames.first(), Some(&(0, 1)), "{variable} movie {resource}");
            assert_eq!(frames.last().unwrap().1, descriptor.last_frame);
            assert_eq!(frames.len(), descriptor.last_frame as usize);
            for (index, &(offset, number)) in frames.iter().enumerate() {
                assert_eq!(number as usize, index + 1);
                let nominal = index as u32 * descriptor.sectors_per_frame;
                assert!((nominal..=nominal + 1).contains(&offset));
                if offset != nominal {
                    let audio = disc.xa_sector(entry.sector + nominal).unwrap();
                    assert_eq!((audio[0], audio[1], audio[2] & 0x24), (1, 1, 0x24));
                }
            }
            let movie = Movie::load(&disc, resource).unwrap();
            assert_eq!(movie.frame.as_ref().unwrap().number, 1);
            assert_eq!(
                movie.frame.as_ref().unwrap().size,
                [
                    320,
                    if variable == "TENCHU2_EU_DISC" {
                        256
                    } else {
                        240
                    }
                ]
            );
            let audio = movie.audio.as_ref().unwrap();
            assert!(
                audio
                    .frames
                    .iter()
                    .flatten()
                    .any(|sample| sample.unsigned_abs() > 100)
            );
            let seconds = audio.frames.len() as f64 / f64::from(audio.rate);
            let video_seconds =
                f64::from(descriptor.last_frame * descriptor.sectors_per_frame) / 150.0;
            assert!(
                (seconds - video_seconds).abs() < 0.1,
                "{variable} movie {resource}: {seconds} vs {video_seconds}"
            );
            assert_eq!(movie.last_frame, descriptor.last_frame - 3);
            eprintln!(
                "{variable} movie {resource}: {} frames at {}/150 seconds, {seconds:.3}s audio",
                descriptor.last_frame, descriptor.sectors_per_frame
            );
        }
        for resource in [0, 3, 11] {
            assert!(frontend::Movie::load(&disc, resource).unwrap().is_none());
        }
        assert!(frontend::Movie::load(&disc, 13).is_err());
    }
}

#[test]
#[ignore = "requires TENCHU2_DISC, TENCHU2_EU_DISC and isolated TENCHU_T2_CONFIG; complete regional movie playback, next-scene choice, seek clock, skip and unavailable-disc fallback"]
fn english_campaign_movies_preserve_identity_and_transitions() {
    std::env::var_os("TENCHU_T2_CONFIG").expect("Use isolated disc preferences");
    let path: std::path::PathBuf = std::env::var_os("TENCHU2_DISC").unwrap().into();
    let europe: std::path::PathBuf = std::env::var_os("TENCHU2_EU_DISC").unwrap().into();
    let config = crate::storage::UserFile::Tenchu2.path().unwrap();
    let connect = |english, available| {
        crate::storage::atomic_write(
            &config,
            &serde_json::to_vec(&serde_json::json!({
                "selected": path,
                "entries": [["Japan", path], ["Europe", if available {europe.clone()} else {europe.with_extension("missing-cue")}]],
                "english_cinematics": english,
            })).unwrap(),
        ).unwrap();
    };
    let campaign = Campaign::load(&disc("TENCHU2_DISC")).unwrap();
    let sequence = campaign
        .sequences
        .iter()
        .position(|row| row.kind == Kind::Movie && row.resource == 1)
        .unwrap();
    let start =
        || Playback::load(disc("TENCHU2_DISC"), sequence, 2, 17, Some([0; 21]), None).unwrap();
    let mut run = None;
    for english in [false, true] {
        connect(english, true);
        let source = disc(if english {
            "TENCHU2_EU_DISC"
        } else {
            "TENCHU2_DISC"
        });
        let descriptor = frontend::Movie::load(&source, 1).unwrap().unwrap();
        let mut reference =
            tenchu_assets::movie::Stream::open(&source, &descriptor.audio.path).unwrap();
        let mut expected = reference.next(&source).unwrap().unwrap();
        let mut playback = start();
        let initial = postcard::to_allocvec(&playback.run).unwrap();
        if let Some(run) = &run {
            assert_eq!(&initial, run);
        } else {
            run = Some(initial.clone());
        }
        let Content::Movie(movie) = &playback.content else {
            panic!("not a movie")
        };
        assert_eq!(movie.source.is_some(), english);
        let original_audio = movie.audio.as_ref().unwrap().clone();
        assert_eq!(
            original_audio.frames,
            Clip::load(&source, &descriptor.audio).unwrap().frames
        );
        let mut ticks = 0u32;
        while matches!(&playback.content, Content::Movie(movie) if !movie.finished) {
            ticks += 1;
            if ticks == 37 {
                playback.set_english_cinematics(!english).unwrap();
                connect(!english, false);
            }
            playback.step(0).unwrap();
            let Content::Movie(movie) = &playback.content else {
                panic!("movie transitioned early")
            };
            let expected_number = 1 + ticks * 150 / (descriptor.sectors_per_frame * 30);
            while expected.number < expected_number {
                expected = reference.next(&source).unwrap().unwrap();
            }
            let frame = movie.frame.as_ref().unwrap();
            assert_eq!(frame.number, expected.number);
            assert_eq!(frame.rgba, expected.rgba);
            assert!(Arc::ptr_eq(movie.audio.as_ref().unwrap(), &original_audio));
            assert_eq!(movie.seconds(), f64::from(ticks) / 30.0);
            assert_eq!(postcard::to_allocvec(&playback.run).unwrap(), initial);
            assert!(ticks < 1000);
        }
        let Content::Movie(movie) = &playback.content else {
            unreachable!()
        };
        assert_eq!(
            movie.frame.as_ref().unwrap().number,
            descriptor.last_frame - 3
        );
        let update = playback.step(0).unwrap();
        assert!(update.stop_music);
        assert!(matches!(playback.content, Content::Results(_)));
        assert_eq!(
            playback.run.sequence,
            campaign.sequences[sequence].next.unwrap()
        );
        eprintln!(
            "{} movie 1 completed in {ticks} host ticks",
            if english { "EU" } else { "JP" }
        );
    }
    for available in [false, true] {
        connect(true, available);
        let mut playback = start();
        let Content::Movie(movie) = &playback.content else {
            unreachable!()
        };
        assert_eq!(movie.source.is_some(), available);
        assert_eq!(movie.last_frame, if available { 453 } else { 402 });
        let initial = postcard::to_allocvec(&playback.run.progress).unwrap();
        playback.step(9).unwrap();
        assert!(playback.step(0).unwrap().quit);
        assert_eq!(
            postcard::to_allocvec(&playback.run.progress).unwrap(),
            initial
        );
    }
    connect(true, true);
    for button in [8, 0x2000] {
        let mut movie = Movie::load_preferred(&disc("TENCHU2_DISC"), 1, true).unwrap();
        movie.previous = button;
        movie.step(&disc("TENCHU2_DISC"), button).unwrap();
        assert!(!movie.finished, "held input must not skip the movie");
        movie.step(&disc("TENCHU2_DISC"), 0).unwrap();
        movie.step(&disc("TENCHU2_DISC"), button).unwrap();
        assert!(movie.finished && !movie.quit);
    }
}
