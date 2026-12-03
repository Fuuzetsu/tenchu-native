use super::*;
use crate::tenchu2::native::Session;
use tenchu_assets::{disc::Disc, tenchu2::Edition};
use tenchu_core::tenchu2::tutorial::{Input, State};

fn disc(variable: &str) -> Disc<crate::source::DiscSource> {
    crate::source::open_disc(std::env::var_os(variable).unwrap().as_ref()).unwrap()
}

fn input(player: &tenchu_core::tenchu2::actor::Actor, camera: i16) -> Input<'_> {
    Input {
        player,
        duration: 12,
        camera,
        defeated_practice_guards: 0,
        audio_finished: true,
    }
}

fn connect(available: bool) {
    std::env::var_os("TENCHU_T2_CONFIG").expect("Use isolated disc preferences");
    let jp: std::path::PathBuf = std::env::var_os("TENCHU2_DISC").unwrap().into();
    let eu: std::path::PathBuf = std::env::var_os("TENCHU2_EU_DISC").unwrap().into();
    crate::storage::atomic_write(&crate::storage::UserFile::Tenchu2.path().unwrap(), &serde_json::to_vec(&serde_json::json!({
        "selected": jp, "entries": [["Japan", jp], ["Europe", if available { eu.clone() } else { eu.with_extension("missing-cue") }]],
    })).unwrap()).unwrap();
}

#[test]
#[ignore = "requires both T2 discs; all authored caption rows and lesson/advance/reminder/checkpoint boundaries"]
fn training_captions_preserve_source_rows_and_saved_lesson_identity() {
    let japan = disc("TENCHU2_DISC");
    let japanese = Captions::load(&japan).unwrap();
    let english = Captions::load(&disc("TENCHU2_EU_DISC")).unwrap();
    let mut session = Session::load(&japan, 1, 17).unwrap();
    let data = session.world.tutorial.as_ref().unwrap().data.clone();
    let jp = [
        (0, 0),
        (0, 1),
        (1, 1),
        (2, 1),
        (3, 1),
        (4, 1),
        (5, 1),
        (6, 1),
        (7, 1),
        (8, 2),
        (10, 2),
        (0, 0),
        (12, 1),
        (13, 1),
        (14, 1),
        (15, 1),
        (16, 1),
        (17, 1),
        (0, 0),
        (18, 1),
        (19, 2),
        (0, 0),
        (0, 0),
        (21, 1),
        (22, 1),
        (23, 2),
        (0, 0),
    ];
    let eu = [
        (0, 0),
        (0, 1),
        (1, 1),
        (2, 2),
        (4, 1),
        (5, 1),
        (6, 1),
        (7, 1),
        (8, 2),
        (10, 3),
        (13, 3),
        (0, 0),
        (16, 3),
        (19, 1),
        (20, 1),
        (21, 1),
        (22, 1),
        (23, 2),
        (0, 0),
        (25, 1),
        (26, 2),
        (0, 0),
        (0, 0),
        (28, 1),
        (29, 1),
        (30, 2),
        (0, 0),
    ];
    for (source, edition, rows, main, height) in [
        (&japanese, Edition::Japan, jp, 18, 13),
        (&english, Edition::Europe, eu, 23, 10),
    ] {
        assert_eq!(source.edition, edition);
        for hero in 0..2 {
            for (lesson, &(image, lines)) in data.lessons.iter().zip(&rows) {
                let expected =
                    (lines != 0).then_some(tenchu_assets::tenchu2::tutorial::captions::Caption {
                        sheet: if image < main { 0 } else { hero + 1 },
                        top: image % main * height,
                        height: lines * height,
                        pivot: height / 2,
                    });
                assert_eq!(source.caption(lesson.cue, hero), expected);
            }
        }
        assert!(
            source.caption(19, 0).is_none(),
            "reminder cue has no lesson caption"
        );
        assert!(source.caption(u16::MAX, 0).is_none());
    }
    let mut player = session.world.actors[session.world.player].actor.clone();
    player.position = data.lessons[0].position.map(|v| i32::from(v) * 1000).into();
    let mut state = State::default();
    assert_eq!(state.step(&data, input(&player, 0)).entered, Some(0));
    assert!(state.spoken.is_none());
    state.lesson = Some(1);
    state.spoken = Some(data.lessons[1].cue);
    state.step(&data, input(&player, 6));
    assert_eq!(state.lesson, Some(2));
    assert_eq!(
        state.spoken,
        Some(data.lessons[1].cue),
        "advance frame keeps previous caption"
    );
    session.world.tutorial.as_mut().unwrap().state = state.clone();
    let saved = session.capture_state().unwrap();
    let mut recorder = crate::rewind::Recorder::default();
    recorder.begin();
    session.snapshot().capture(&mut recorder).unwrap();
    assert_eq!(
        recorder.finish().unwrap().bytes().unwrap(),
        postcard::to_allocvec(&session.snapshot()).unwrap()
    );
    let captions = session.training_captions.take().unwrap();
    assert_eq!(
        session.capture_state().unwrap(),
        saved,
        "caption resources are outside checkpoint bytes"
    );
    session.training_captions = Some(captions);
    session.world.tutorial.as_mut().unwrap().state = State::default();
    session.restore_state(&saved).unwrap();
    assert_eq!(session.capture_state().unwrap(), saved);
    let owned: crate::tenchu2::native::state::Owned = crate::savestate::decode(&saved).unwrap();
    let restored = owned.restore(None, &japan).unwrap();
    assert!(restored.training_captions.is_some());
    assert_eq!(restored.capture_state().unwrap(), saved);
    let throw = data
        .lessons
        .iter()
        .position(|l| {
            matches!(
                l.command,
                tenchu_assets::tenchu2::tutorial::Command::ThrowShuriken
            )
        })
        .unwrap();
    state.course = data.starts.iter().rposition(|&i| i <= throw).unwrap();
    state.lesson = Some(throw);
    state.spoken = Some(data.lessons[throw].cue);
    state.repetitions = 0;
    let [left, right, back, front] = data.bounds[state.course];
    player.position = [
        (i32::from(left) + i32::from(right)) * 500,
        i32::from(data.lessons[throw].position[1]) * 1000,
        (i32::from(back) + i32::from(front)) * 500,
    ]
    .into();
    player.motion.action = 0x803;
    player.motion.frame = 6;
    player.inventory.active = 4.try_into().unwrap();
    assert_eq!(state.step(&data, input(&player, 0)).cue, Some(19));
    assert_eq!(state.spoken, Some(data.lessons[throw].cue));
    assert!(english.caption(state.spoken.unwrap(), 0).is_some());
    player.position = [900000, 0, 900000].into();
    state.step(&data, input(&player, 0));
    assert!(state.lesson.is_none() && state.spoken.is_none());
}

#[test]
#[ignore = "requires both T2 discs, isolated TENCHU_T2_CONFIG, TENCHU_MODEL_REVIEW and GPU; original/English multiline captions, fallback and read-only rendering"]
fn training_caption_rendering_keeps_language_independent_and_state_unchanged() {
    let japan = disc("TENCHU2_DISC");
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    for hero in 0..2 {
        let campaign = tenchu_assets::tenchu2::campaign::Campaign::load(&japan).unwrap();
        let sequence = campaign.first_gameplay(hero, 0).unwrap();
        let mut session = Session::load(&japan, sequence, 17).unwrap();
        let training = session.world.tutorial.as_mut().unwrap();
        training.state.lesson = Some(10);
        training.state.spoken = Some(training.data.lessons[9].cue);
        let before = session.capture_state().unwrap();
        for preset in [0, 8] {
            let mut settings = crate::settings::Settings::default();
            settings.set_visual_preset(preset);
            settings.graphics.asset_pack = false;
            let mut pictures = Vec::new();
            for (name, language, available) in [
                ("jp", None, true),
                ("en", Some(Language::English), true),
                ("missing", Some(Language::English), false),
                ("french", Some(Language::French), true),
            ] {
                connect(available);
                let path = output.join(format!("training-caption-{hero}-{preset}-{name}.png"));
                super::super::capture_frame(
                    &session.assets.sprites.vram,
                    &settings.graphics,
                    &path,
                    |renderer| {
                        let mut drawing =
                            super::super::Drawing::new(&session, &settings.graphics, renderer)?;
                        drawing.subtitle_language = language;
                        drawing.update(&session, renderer, None)?;
                        let selected = if language == Some(Language::English) {
                            drawing.tutorial.english.as_ref()
                        } else {
                            None
                        }
                        .or(drawing.tutorial.original.as_ref())
                        .unwrap();
                        assert_eq!(
                            selected.source.edition,
                            if language == Some(Language::English) && available {
                                Edition::Europe
                            } else {
                                Edition::Japan
                            }
                        );
                        let mut surfaces = Vec::new();
                        drawing
                            .tutorial
                            .append(&mut surfaces, &session, language, renderer);
                        let [surface] = surfaces.as_slice() else {
                            panic!("missing caption")
                        };
                        let expected_height = if language == Some(Language::English) && available {
                            30.0
                        } else {
                            26.0
                        };
                        let low = surface
                            .vertices
                            .iter()
                            .map(|v| v.position[1])
                            .fold(f32::INFINITY, f32::min);
                        let high = surface
                            .vertices
                            .iter()
                            .map(|v| v.position[1])
                            .fold(f32::NEG_INFINITY, f32::max);
                        assert_eq!(high - low, expected_height);
                        Ok((drawing.scene, session.world.camera.view, drawing.texts))
                    },
                )
                .unwrap();
                pictures.push(std::fs::read(path).unwrap());
                assert_eq!(session.capture_state().unwrap(), before);
            }
            assert_ne!(pictures[0], pictures[1]);
            assert_eq!(pictures[0], pictures[2]);
            assert_eq!(pictures[0], pictures[3]);
        }
    }
    connect(true);
}
