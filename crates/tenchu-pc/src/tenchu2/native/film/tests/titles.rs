use super::*;

fn connect(english: bool, available: bool) {
    std::env::var_os("TENCHU_T2_CONFIG").expect("Use isolated disc preferences");
    let japan: std::path::PathBuf = std::env::var_os("TENCHU2_DISC").unwrap().into();
    let europe: std::path::PathBuf = std::env::var_os("TENCHU2_EU_DISC").unwrap().into();
    crate::storage::atomic_write(
        &crate::storage::UserFile::Tenchu2.path().unwrap(),
        &serde_json::to_vec(&serde_json::json!({
            "selected": japan,
            "entries": [["Japan", japan], ["Europe", if available { europe.clone() } else { europe.with_extension("missing-cue") }]],
            "english_cinematics": english,
        })).unwrap(),
    ).unwrap();
}

fn capture(frame: &tenchu_assets::movie::Frame, english: bool, opening: bool) {
    let Some(path) = std::env::var_os("TENCHU_TITLE_CAPTURE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    std::fs::create_dir_all(&path).unwrap();
    let path = path.join(format!(
        "{}-{}-{}.png",
        if english { "eu" } else { "jp" },
        if opening { "opening" } else { "title" },
        frame.number
    ));
    let mut encoder = png::Encoder::new(
        std::fs::File::create(path).unwrap(),
        frame.size[0] as u32,
        frame.size[1] as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&frame.rgba)
        .unwrap();
}

#[test]
#[ignore = "requires TENCHU2_DISC and TENCHU2_EU_DISC; complete owned title STR headers and source cutoffs"]
fn regional_title_movies_use_encoded_cadence_and_source_cutoffs() {
    for (variable, counts, stops, period) in [
        ("TENCHU2_DISC", [2695, 218], [2690, 213], 10),
        ("TENCHU2_EU_DISC", [2996, 242], [2991, 239], 9),
    ] {
        let disc = disc(variable);
        for (i, opening) in [true, false].into_iter().enumerate() {
            let descriptor = frontend::Movie::title(&disc, opening).unwrap();
            assert_eq!(descriptor.last_frame, stops[i]);
            assert_eq!(descriptor.sectors_per_frame, period);
            let file = disc.find(&descriptor.audio.path).unwrap();
            let mut count = 0;
            for offset in 0..file.size.div_ceil(2048) {
                let sector = disc.xa_sector(file.sector + offset).unwrap();
                let data = &sector[8..2056];
                if data[..6] != [0x60, 0x01, 0x01, 0x80, 0, 0] {
                    continue;
                }
                let nominal = count * period;
                count += 1;
                assert_eq!(u32::from_le_bytes(data[8..12].try_into().unwrap()), count);
                assert!((nominal..=nominal + 1).contains(&offset));
                if offset != nominal {
                    let xa = disc.xa_sector(file.sector + nominal).unwrap();
                    assert_eq!((xa[0], xa[1], xa[2] & 0x24), (1, 1, 0x24));
                }
            }
            assert_eq!(count, counts[i]);
            let audio = Clip::load(&disc, &descriptor.audio).unwrap();
            let seconds = audio.frames.len() as f64 / f64::from(audio.rate);
            assert!((seconds - f64::from(count * period) / 150.0).abs() < 0.1);
            eprintln!(
                "{variable} opening={opening}: {count} frames, stop {}, period {period}, {seconds:.3}s PCM",
                descriptor.last_frame
            );
        }
    }
}

#[test]
#[ignore = "requires both T2 discs and isolated TENCHU_T2_CONFIG; four full attract films, source lifetime, skip and title return"]
fn english_title_movies_preserve_sources_and_title_transitions() {
    for first_english in [false, true] {
        connect(first_english, true);
        let mut playback = Playback::title(disc("TENCHU2_DISC"), 2, 17, None).unwrap();
        let initial = postcard::to_allocvec(&playback.run).unwrap();
        let Content::Title(title) = &mut playback.content else {
            unreachable!()
        };
        title.state.attract = true;
        title.state.finished = true;
        playback.step(0).unwrap();
        for opening in [true, false] {
            let english = if opening {
                first_english
            } else {
                !first_english
            };
            let source = disc(if english {
                "TENCHU2_EU_DISC"
            } else {
                "TENCHU2_DISC"
            });
            let descriptor = frontend::Movie::title(&source, opening).unwrap();
            let mut stream =
                tenchu_assets::movie::Stream::open(&source, &descriptor.audio.path).unwrap();
            let mut expected = stream.next(&source).unwrap().unwrap();
            let Content::TitleMovie {
                movie,
                opening: actual,
            } = &playback.content
            else {
                panic!("missing title movie")
            };
            assert_eq!(*actual, opening);
            assert_eq!(movie.source.is_some(), english);
            let audio = movie.audio.as_ref().unwrap().clone();
            assert_eq!(
                audio.frames,
                Clip::load(&source, &descriptor.audio).unwrap().frames
            );
            let mut ticks = 0;
            while matches!(&playback.content, Content::TitleMovie { movie, .. } if !movie.finished)
            {
                ticks += 1;
                if ticks == 37 {
                    playback.set_english_cinematics(!english).unwrap();
                    connect(!english, false);
                }
                playback.step(0).unwrap();
                let Content::TitleMovie { movie, .. } = &playback.content else {
                    panic!("early title transition")
                };
                let number = 1 + ticks * 150 / (descriptor.sectors_per_frame * 30);
                while expected.number < number {
                    expected = stream.next(&source).unwrap().unwrap();
                }
                let frame = movie.frame.as_ref().unwrap();
                assert_eq!(frame.number, expected.number);
                assert_eq!(frame.rgba, expected.rgba);
                assert_eq!(movie.seconds(), f64::from(ticks) / 30.0);
                assert!(Arc::ptr_eq(movie.audio.as_ref().unwrap(), &audio));
                assert!(!movie.quit);
                if movie.finished {
                    capture(frame, english, opening);
                }
                assert_eq!(postcard::to_allocvec(&playback.run).unwrap(), initial);
                assert!(ticks < 6000);
            }
            assert_eq!(expected.number, descriptor.last_frame);
            connect(!english, true);
            playback.step(0).unwrap();
            eprintln!(
                "{} opening={opening} completed in {ticks} host ticks",
                if english { "EU" } else { "JP" }
            );
        }
        assert!(matches!(&playback.content, Content::Title(title) if title.state.fade == 0));
        assert_eq!(postcard::to_allocvec(&playback.run).unwrap(), initial);
    }
    for available in [false, true] {
        connect(true, available);
        for button in [8, 0x2000] {
            let japan = disc("TENCHU2_DISC");
            let mut movie = Movie::title_preferred(&japan, false, true).unwrap();
            assert_eq!(movie.source.is_some(), available);
            assert_eq!(movie.last_frame, if available { 239 } else { 213 });
            movie.step_title(&japan, button).unwrap();
            assert!(!movie.finished, "carried input must not skip");
            movie.step_title(&japan, 9).unwrap();
            assert!(
                !movie.finished && !movie.quit,
                "title movie has no campaign quit chord"
            );
            movie.step_title(&japan, 0).unwrap();
            movie.step_title(&japan, button).unwrap();
            assert!(movie.finished && !movie.quit);
        }
    }
    connect(false, true);
}
