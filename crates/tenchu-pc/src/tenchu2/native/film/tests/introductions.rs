use super::*;

fn connect(english: bool, available: bool) {
    std::env::var_os("TENCHU_T2_CONFIG").expect("Use isolated disc preferences");
    let japan: std::path::PathBuf = std::env::var_os("TENCHU2_DISC").unwrap().into();
    let europe: std::path::PathBuf = std::env::var_os("TENCHU2_EU_DISC").unwrap().into();
    crate::storage::atomic_write(
        &crate::storage::UserFile::Tenchu2.path().unwrap(),
        &serde_json::to_vec(&serde_json::json!({
            "selected": japan,
            "entries": [["Japan", japan], ["Europe", if available {europe.clone()} else {europe.with_extension("missing-cue")}]],
            "english_cinematics": english,
        })).unwrap(),
    ).unwrap();
}

#[test]
#[ignore = "requires JP/EU discs and isolated TENCHU_T2_CONFIG; complete chapter/prologue audio, rational clocks, controls and fallback"]
fn regional_narration_keeps_its_resources_and_source_clock() {
    let japan = disc("TENCHU2_DISC");
    for english in [false, true] {
        let edition = if english {
            Edition::Europe
        } else {
            Edition::Japan
        };
        let source = disc(if english {
            "TENCHU2_EU_DISC"
        } else {
            "TENCHU2_DISC"
        });
        let rate = u64::from(edition.ticks_per_second() * 2);
        for resource in [2, 3, 4, 8, 9, 10, 11] {
            connect(english, true);
            let mut intro = Introduction::load_preferred(&japan, resource, english).unwrap();
            assert_eq!(intro.resources.edition, edition);
            let audio = intro.audio.clone();
            if let Some(audio) = &audio {
                let narration = &intro.resources.narration.as_ref().unwrap();
                assert_eq!(
                    audio.frames,
                    Clip::load(&source, &narration.audio).unwrap().frames
                );
                assert!(audio.frames.iter().flatten().any(|&v| v != 0));
                assert_eq!(
                    narration.background.size,
                    [320, if english { 256 } else { 240 }]
                );
            } else {
                assert_eq!(resource, 9);
            }
            let mut ticks = 0u64;
            let mut starts = 0;
            while intro.state.phase != Phase::Finished {
                ticks += 1;
                // The disc list and preference can change while a loaded narration plays.
                if ticks == 37 {
                    connect(!english, false);
                }
                starts += usize::from(intro.step(0));
                assert_eq!(intro.resources.edition, edition);
                if let Some(audio) = &audio {
                    assert!(Arc::ptr_eq(intro.audio.as_ref().unwrap(), audio));
                }
                assert!(ticks < 4000);
            }
            assert_eq!(starts, usize::from(audio.is_some()));
            let narration_ticks = audio.as_ref().map_or(0, |audio| {
                (audio.frames.len() as u64 * rate)
                    .div_ceil(u64::from(audio.rate) * u64::from(intro.narration_vblanks()))
                    + 64
            });
            assert_eq!(u64::from(intro.state.tick), narration_ticks);
            assert_eq!(
                ticks,
                ((512 + narration_ticks * u64::from(intro.narration_vblanks())) * 30)
                    .div_ceil(rate)
            );
            assert_eq!(
                intro.seconds(),
                narration_ticks as f64 * f64::from(intro.narration_vblanks()) / rate as f64
            );
            eprintln!(
                "{edition:?} chapter {resource}: {ticks} host ticks, {narration_ticks} narration draws"
            );
        }

        connect(english, true);
        let mut prologue = Prologue::load_preferred(&japan, english).unwrap();
        assert_eq!(prologue.resources.edition, edition);
        assert_eq!(
            prologue.audio.frames,
            Clip::load(&source, &prologue.resources.audio)
                .unwrap()
                .frames
        );
        let end = (prologue.audio.frames.len() as u64 * rate)
            .div_ceil(u64::from(prologue.audio.rate) * u64::from(prologue.vblanks()));
        let mut ticks = 0u64;
        connect(!english, false);
        while !prologue.state.finished {
            prologue.step(0, false);
            ticks += 1;
            assert!(ticks < 4000);
        }
        assert_eq!(u64::from(prologue.state.tick), end + 30);
        assert_eq!(
            ticks,
            ((end + 31) * u64::from(prologue.vblanks()) * 30).div_ceil(rate)
        );
        assert_eq!(
            prologue.seconds(),
            (end + 30) as f64 * f64::from(prologue.vblanks()) / rate as f64
        );
        eprintln!(
            "{edition:?} prologue: {ticks} host ticks, {} source draws",
            prologue.state.tick
        );

        for button in [8, 0x2000, 0x4000, 9] {
            let mut intro = Introduction::load(&source, 9).unwrap();
            for _ in 0..40 {
                intro.step(0);
            }
            intro.step(button);
            let mut ticks = 41;
            while intro.state.phase != Phase::Finished {
                intro.step(0);
                ticks += 1;
                assert!(ticks < 400);
            }
            assert_eq!(intro.state.phase, Phase::Finished);
            assert_eq!(
                intro.state.outcome,
                if button == 9 {
                    tenchu_core::tenchu2::introduction::Outcome::Quit
                } else {
                    tenchu_core::tenchu2::introduction::Outcome::Continue
                }
            );
            assert_eq!(ticks < (512 * 30u64).div_ceil(rate), button != 0x4000);
        }
    }
    connect(true, false);
    assert_eq!(
        Introduction::load_preferred(&japan, 2, true)
            .unwrap()
            .resources
            .edition,
        Edition::Japan
    );
    assert_eq!(
        Prologue::load_preferred(&japan, true)
            .unwrap()
            .resources
            .edition,
        Edition::Japan
    );
}

#[test]
#[ignore = "requires JP/EU discs and isolated TENCHU_T2_CONFIG; chapter and menu-prologue transitions retain campaign identity"]
fn english_narration_uses_the_next_campaign_choice() {
    use crate::tenchu2::native::{campaign::Action, selection::Edit};
    connect(true, true);
    let campaign = Campaign::load(&disc("TENCHU2_DISC")).unwrap();
    let sequence = campaign
        .sequences
        .iter()
        .position(|row| row.kind == Kind::Introduction && row.resource == 2)
        .unwrap();
    let mut playback =
        Playback::load(disc("TENCHU2_DISC"), sequence, 2, 17, Some([0; 21]), None).unwrap();
    let run = postcard::to_allocvec(&playback.run).unwrap();
    playback.set_english_cinematics(false).unwrap();
    while matches!(&playback.content, Content::Introduction(intro) if intro.state.phase != Phase::Finished)
    {
        playback.step(0).unwrap();
        let Content::Introduction(intro) = &playback.content else {
            unreachable!()
        };
        assert_eq!(intro.resources.edition, Edition::Europe);
        assert_eq!(postcard::to_allocvec(&playback.run).unwrap(), run);
    }
    playback.step(0).unwrap();
    assert_eq!(
        playback.run.sequence,
        campaign.sequences[sequence].next.unwrap()
    );

    connect(true, true);
    let mut playback = Playback::menu(disc("TENCHU2_DISC"), 2, 17, None).unwrap();
    for _ in 0..15 {
        playback.step(0).unwrap();
    }
    playback.action = Some(Action::MissionSelection(Edit::Mission(1)));
    playback.step(0).unwrap();
    playback.action = Some(Action::Continue);
    playback.step(0).unwrap();
    for _ in 0..100 {
        if matches!(playback.content, Content::Prologue(_)) {
            break;
        }
        playback.step(0).unwrap();
    }
    let Content::Prologue(prologue) = &playback.content else {
        panic!("missing first-training prologue")
    };
    assert_eq!(prologue.resources.edition, Edition::Europe);
    let run = postcard::to_allocvec(&playback.run).unwrap();
    playback.set_english_cinematics(false).unwrap();
    for _ in 0..40 {
        playback.step(0).unwrap();
    }
    playback.action = Some(Action::Continue);
    playback.step(0).unwrap();
    while matches!(&playback.content, Content::Prologue(intro) if !intro.state.finished) {
        playback.step(0).unwrap();
        assert_eq!(postcard::to_allocvec(&playback.run).unwrap(), run);
    }
    playback.step(0).unwrap();
    let Content::Story { story, .. } = &playback.content else {
        panic!("prologue did not enter training scene")
    };
    assert_eq!(story.resources.edition, Edition::Japan);
}
