use super::*;
use tenchu_core::ai::Difficulty;

fn world(playback: &Playback<crate::source::DiscSource>) -> &tenchu_core::tenchu2::world::World {
    let Content::Gameplay(session) = &playback.content else {
        panic!("not gameplay")
    };
    &session.world
}

#[test]
#[ignore = "requires Japanese TENCHU2_DISC; live difficulty preserves complete running state, updates menus and survives states, scenes and retries"]
fn native_difficulty_changes_keep_running_state_and_campaign_transitions() {
    let mut playback = start(9);
    let mut menu = super::super::super::preferences::Menu::default();
    for _ in 0..30 {
        playback.step(0).unwrap();
    }
    let original_world = world(&playback).clone();
    let original_run = playback.run.clone();
    let generation = playback.generation;
    for (difficulty, source) in [
        (Difficulty::Hard, 3),
        (Difficulty::Easy, 1),
        (Difficulty::Normal, 2),
    ] {
        playback.set_difficulty(difficulty);
        menu.sync_difficulty(&playback);
        assert_eq!(menu.tools.debug.tenchu2_difficulty, difficulty);
        assert_eq!(playback.generation, generation);
        let mut expected_world = original_world.clone();
        expected_world.difficulty = source;
        let mut expected_run = original_run.clone();
        expected_run.difficulty = source;
        assert_eq!(
            postcard::to_allocvec(world(&playback)).unwrap(),
            postcard::to_allocvec(&expected_world).unwrap()
        );
        assert_eq!(
            postcard::to_allocvec(&playback.run).unwrap(),
            postcard::to_allocvec(&expected_run).unwrap()
        );
    }
    playback.set_difficulty(Difficulty::Easy);
    let saved = playback.capture_state().unwrap();
    playback.set_difficulty(Difficulty::Hard);
    playback.restore_state(&saved).unwrap();
    menu.sync_difficulty(&playback);
    assert_eq!(menu.tools.debug.tenchu2_difficulty, Difficulty::Easy);
    assert_eq!(world(&playback).difficulty, 1);

    let Content::Gameplay(session) = &mut playback.content else {
        unreachable!()
    };
    session.world.mission.phase = Phase::Finished {
        outcome: tenchu_core::tenchu2::mission::Outcome::Arrived,
        finished_at: 300,
    };
    playback.step(0).unwrap();
    assert_eq!(playback.run.sequence, 10);
    assert!(matches!(playback.content, Content::Story { .. }));
    playback.set_difficulty(Difficulty::Hard);
    let saved = playback.capture_state().unwrap();
    playback.set_difficulty(Difficulty::Easy);
    playback.restore_state(&saved).unwrap();
    for tick in 0..6000 {
        playback.step(if tick == 30 { 0x4000 } else { 0 }).unwrap();
        if matches!(playback.content, Content::Gameplay(_)) {
            break;
        }
    }
    assert_eq!(playback.run.sequence, 11);
    assert_eq!(world(&playback).difficulty, 3);

    playback.show_title().unwrap();
    playback.set_difficulty(Difficulty::Easy);
    playback.select_mission().unwrap();
    assert_eq!(playback.difficulty(), Difficulty::Easy);
    playback.set_difficulty(Difficulty::Normal);
    playback.run.retry(&playback.campaign).unwrap();
    playback.loadout = None;
    playback.load_current().unwrap();
    assert!(matches!(playback.content, Content::Equipment(_)));
    playback.set_difficulty(Difficulty::Hard);
    for _ in 0..15 {
        playback.step(0).unwrap();
    }
    playback.action = Some(Action::Continue);
    for _ in 0..60 {
        playback.step(0).unwrap();
        if matches!(playback.content, Content::Gameplay(_)) {
            break;
        }
    }
    assert_eq!(world(&playback).difficulty, 3);
}

#[test]
#[ignore = "requires Japanese TENCHU2_DISC; difficulty changes during a held death keep saved retry state valid"]
fn native_difficulty_changes_update_pending_death_retry() {
    let mut playback = start(9);
    playback.death.configure(&crate::settings::Settings {
        wait_after_death: true,
        ..Default::default()
    });
    super::death::start_death(&mut playback);
    for _ in 0..300 {
        playback.step(0).unwrap();
        if playback.death.waiting() {
            break;
        }
    }
    assert!(playback.death.waiting());
    playback.set_difficulty(Difficulty::Easy);
    assert_eq!(playback.death.pending.as_ref().unwrap().0.difficulty, 1);
    let saved = playback.capture_state().unwrap();
    playback.set_difficulty(Difficulty::Hard);
    playback.restore_state(&saved).unwrap();
    playback.confirm();
    playback.step(0).unwrap();
    assert!(matches!(playback.content, Content::Failed));
    assert_eq!(playback.run.difficulty, 1);
    playback.action = Some(Action::Retry);
    playback.step(0).unwrap();
    assert_eq!(world(&playback).difficulty, 1);
}

#[test]
#[ignore = "requires TENCHU_DISC and Japanese TENCHU2_DISC; imported T1 stages keep native difficulty in gameplay, retries and snapshots"]
fn native_difficulty_changes_apply_to_imported_gaisen_stages() {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let source = super::super::super::gaisen::Source::open(
        std::env::var_os("TENCHU_DISC").unwrap().as_ref(),
        0,
        0,
        1,
        tenchu_assets::script::Language::Japanese,
    )
    .unwrap();
    let mut playback = Playback::gaisen(disc, source, 2, 2, 17, Some([0; 21]), 4000).unwrap();
    let mut expected = world(&playback).clone();
    expected.difficulty = 1;
    playback.set_difficulty(Difficulty::Easy);
    assert_eq!(
        postcard::to_allocvec(world(&playback)).unwrap(),
        postcard::to_allocvec(&expected).unwrap()
    );
    let saved = playback.capture_state().unwrap();
    playback.set_difficulty(Difficulty::Hard);
    playback.restore_state(&saved).unwrap();
    playback.run.retry(&playback.campaign).unwrap();
    playback.load_current().unwrap();
    assert_eq!(world(&playback).difficulty, 1);
    assert_eq!(playback.difficulty(), Difficulty::Easy);
}
