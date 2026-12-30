//! Process boundary fixtures on the JP disc. Set branch conditions directly
//! and drive the ending scenes from the final story battle's handoff.
#[path = "story_tests/input.rs"]
mod input;
#[path = "story_tests/inventory.rs"]
mod inventory;
#[path = "story_tests/objectives.rs"]
mod objectives;
#[path = "story_tests/racks.rs"]
mod racks;
#[path = "story_tests/records.rs"]
mod records;
#[path = "story_tests/rounds.rs"]
mod rounds;
#[path = "story_tests/training.rs"]
mod training;
#[path = "story_tests/unlocks.rs"]
mod unlocks;
use super::*;
use std::fs;
use tenchu_kurenai::{
    input::{CIRCLE, CROSS, DOWN, L1, LEFT, R1, START},
    results::Phase,
    save::CARD_FILE,
};

fn assets() -> Result<Arc<Disc>> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    Ok(Arc::new(Assets::open(crate::source::open_disc(
        path.as_ref(),
    )?)?))
}

/// Count normal task fields up to the first decoded picture. Model-list
/// highlights still tick during process handoffs, never inside readMpeg.
pub(super) fn first_picture(c: &mut Campaign, part: Part, field: i32) -> Result<()> {
    let phase = |c: &Campaign| match &c.process {
        Process::Results(score, _) => score.random.weapon_x(),
        _ => c.random.weapon_x(),
    };
    let mut ports = [Port::default(), Port::default()];
    let mut visible_tasks = 0;
    for n in 1..=field {
        let before = phase(c);
        c.tick(&mut ports, &mut || 7)?;
        assert!(c.menu_guide(false).is_none());
        let sequence = c.movie.as_ref().unwrap();
        assert_eq!(sequence.part, part);
        assert_eq!(sequence.movie.is_some(), n == field, "{part:?} field {n}");
        visible_tasks += i32::from(phase(c) != before);
    }
    assert_eq!(visible_tasks, field - 1, "{part:?} menu fields");
    Ok(())
}

pub(super) fn skip_movie(c: &mut Campaign, expected: Part) -> Result<()> {
    let mut ports = [Port::default(), Port::default()];
    for _ in 0..64 {
        let sequence = c.movie.as_ref().unwrap();
        assert_eq!(sequence.part, expected);
        if sequence.movie.as_ref().is_some_and(|m| m.frame() >= 10) {
            ports[0].digital.held = START;
            c.tick(&mut ports, &mut || 7)?;
            // The movie has relinquished the display, but the process
            // still owns its pending sound data and exit callbacks.
            let fields = match expected {
                Part::Gallery(_) => 0,
                Part::Company | Part::Publisher => 1,
                Part::Title | Part::Introduction(_) | Part::Preview(_) => 3,
                Part::Narration(_) => 4,
                Part::StaffRoll => 6,
            };
            ports[0] = Port::default();
            for _ in 0..fields {
                let returning = c.movie.as_ref().unwrap();
                assert_eq!(returning.part, expected);
                assert!(returning.movie.is_none());
                c.tick(&mut ports, &mut || 7)?;
            }
            assert_ne!(c.movie.as_ref().map(|m| m.part), Some(expected));
            return Ok(());
        }
        c.tick(&mut ports, &mut || 7)?;
    }
    panic!("No pictures for {expected:?}");
}

fn advance(c: &mut Campaign, buttons: u16, fields: usize) -> Result<()> {
    let mut pads = [Port::default(), Port::default()];
    for field in 0..fields {
        pads[0].digital.pressed = if field == 0 { buttons } else { 0 };
        pads[0].menu_repeat = pads[0].digital.pressed;
        c.tick(&mut pads, &mut || 7)?;
    }
    Ok(())
}

fn open_title(c: &mut Campaign, row: u8) -> Result<()> {
    let mut ports = [Port::default(), Port::default()];
    for _ in 0..405 {
        if c.at_title() {
            break;
        }
        c.tick(&mut ports, &mut || 7)?;
    }
    assert!(c.at_title());
    if row == 0 && c.save.game.missions[0].available == 0 {
        // First-run options and mission select have their own fixture.
        c.save.settings.show_initial_options = false;
        c.save.settings.show_initial_mission_select = false;
    }
    ports[0].menu_repeat = START;
    for _ in 0..50 {
        c.tick(&mut ports, &mut || 7)?;
    }
    ports[0].menu_repeat = DOWN;
    for _ in 0..row {
        c.tick(&mut ports, &mut || 7)?;
    }
    ports[0].menu_repeat = 0;
    ports[0].digital.pressed = CIRCLE;
    for _ in 0..60 {
        c.tick(&mut ports, &mut || 7)?;
        if !c.at_title() {
            break;
        }
    }
    assert!(!c.at_title());
    Ok(())
}

fn open_story(c: &mut Campaign, episode: u8, difficulty: i16) -> Result<()> {
    open_title(c, 0)?;
    assert_eq!(c.process.page(), Some(Page::Missions));
    let mut ports = [Port::default(), Port::default()];
    for _ in 0..68 {
        c.tick(&mut ports, &mut || 7)?;
    }
    ports[0].menu_repeat = DOWN;
    for _ in 0..episode {
        c.tick(&mut ports, &mut || 7)?;
    }
    ports[0].menu_repeat = 0;
    if difficulty != 1 {
        ports[0].digital.pressed = if difficulty == 0 { L1 } else { R1 };
        c.tick(&mut ports, &mut || 7)?;
    }
    let hint = c.menu_guide(false).unwrap();
    assert!(
        hint.objective.is_some(),
        "episode {episode} – {}",
        hint.selection
    );
    ports[0].digital.pressed = CIRCLE;
    for _ in 0..70 {
        c.tick(&mut ports, &mut || 7)?;
        if c.playing_movie() {
            break;
        }
    }
    assert_eq!(c.process.page(), Some(Page::Items));
    assert_eq!(c.save.game.movies[usize::from(mission_number(episode))], -1);
    first_picture(c, Part::Narration(episode), 31)?;
    skip_movie(c, Part::Narration(episode))?;
    assert!(!c.playing_movie());
    Ok(())
}

pub(super) fn wait_for_world(c: &mut Campaign) -> Result<()> {
    let mut ports = [Port::default(), Port::default()];
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while matches!(c.process, Process::Loading(_)) {
        assert!(std::time::Instant::now() < deadline);
        c.tick(&mut ports, &mut || 7)?;
        std::thread::yield_now();
    }
    Ok(())
}

fn set_branch(w: &mut World, next: u8) -> Result<()> {
    let story = w.story.take();
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    for _ in 0..4 {
        w.tick(&Port::default(), Control::default(), &mut || 7)?;
    }
    match w.mission.episode {
        0 if next == 2 => {
            for slot in 0..w.roster.slot_count() {
                if let Some(enemy) = w.roster.get_mut(slot)
                    && enemy.unit.actor.model_resource != 16
                {
                    enemy.unit.actor.life = 0.;
                }
            }
        }
        6 if next == 7 => w.mission.score.detection(0),
        7 | 8 if next == 10 => {
            let carrier = w
                .partner
                .as_deref_mut()
                .map_or(&mut w.player, |p| &mut p.player);
            assert!(carrier.actor.inventory.add(10110, 1));
        }
        12 if next == 13 => w.roster.get_mut(0).unwrap().unit.actor.action_flags |= 0x20,
        15 if next == 17 => {
            let boss = w.mission.game.targets[0].unwrap();
            w.roster.get_mut(boss).unwrap().unit.actor.action_flags |= 0x20;
        }
        _ => (),
    }
    assert_eq!(w.mission.game.next_episode, None);
    w.mission.score.scrolls = [1, 2, 2, 1, 3];
    if next == 100 {
        // The last battle has selected scene 3. The JP scene program
        // chains to the route's own ending in scene 4 and requests results.
        let mut story = story.unwrap();
        story.director.scene = 3;
        story.director.wait_flags = 1;
        story.director.phase = tenchu_kurenai::cutscene::Phase::Waiting;
        w.mission.game.cutscene_mode = 1;
        w.mission.game.episode_step = 10;
        w.story = Some(story);
    } else {
        w.mission.game.end = Some(Exit::Results);
    }
    Ok(())
}

fn commit_save(c: &mut Campaign) -> Result<()> {
    assert_eq!(c.process.page(), Some(Page::AutoSave));
    let mut ports = [Port::default(), Port::default()];
    ports[0].digital.pressed = CIRCLE;
    for _ in 0..300 {
        assert!(!c.playing_movie());
        c.tick(&mut ports, &mut || 7)?;
        if c.process.page() != Some(Page::AutoSave) {
            break;
        }
    }
    assert_ne!(c.process.page(), Some(Page::AutoSave));
    assert_eq!(c.storage.load()?.as_ref(), Some(&c.save));
    Ok(())
}

fn record(c: &mut Campaign, next: u8) -> Result<()> {
    let mut ports = [Port::default(), Port::default()];
    if next == 100 {
        ports[0].digital.held = START;
    }
    for _ in 0..120 {
        c.tick(&mut ports, &mut || 7)?;
        if !matches!(c.process, Process::Game(_)) {
            break;
        }
    }
    let Process::Results(result, _) = &c.process else {
        panic!("Expected results")
    };
    assert_eq!(result.next_episode, next);
    if next == 100 {
        let scenes = if result.episode == 16 {
            [0, 0, -1]
        } else {
            [0, -1, 0]
        };
        assert_eq!(&c.save.game.cutscenes[38..41], &scenes);
        assert_eq!(c.save.game.movies[30], -1);
        first_picture(c, Part::StaffRoll, 5)?;
        skip_movie(c, Part::StaffRoll)?;
        assert_eq!(c.save.game.movies[30], 0);
    }
    assert!(!c.playing_movie());
    choose_destination(c, if next == 100 { CROSS } else { CIRCLE })
}

fn select_result(c: &mut Campaign, button: u16) -> Result<bool> {
    let mut ports = [Port::default(), Port::default()];
    let mut improved = false;
    for _ in 0..1500 {
        let Process::Results(result, _) = &c.process else {
            break;
        };
        improved = result.improved;
        // Step 702 can accept the destination immediately after ability credit.
        let a = &result.abilities;
        ports[0].digital.pressed = match result.phase() {
            Phase::Destination => {
                let hint = c.menu_guide(false).unwrap();
                if result.mode == GameMode::Story && result.next_episode == 100 {
                    assert_eq!(hint.controls, ["Cross  Title"]);
                } else if result.mode == GameMode::Story {
                    assert!(hint.controls.contains(&"Circle  Continue"));
                    assert!(!hint.controls.contains(&"Cross  Title"));
                }
                button
            }
            Phase::Abilities if !a.awaiting_input() && !a.counting() => 0,
            _ => CIRCLE,
        };
        c.tick(&mut ports, &mut || 7)?;
    }
    assert!(!matches!(c.process, Process::Results(..)));
    Ok(improved)
}

fn choose_destination(c: &mut Campaign, button: u16) -> Result<()> {
    select_result(c, button)?;
    commit_save(c)
}

fn route(path: [u8; 12], difficulty: i16, coop: bool) -> Result<()> {
    let root = std::env::temp_dir().join(format!(
        "tenchu-krn-ending-{difficulty}-{coop}-{}-{}",
        path[11],
        std::process::id()
    ));
    fs::create_dir(&root).unwrap();
    let assets = assets()?;
    let open = || {
        Campaign::with_disc(
            Arc::clone(&assets),
            Storage::at(root.join(CARD_FILE)),
            None,
            coop,
        )
    };
    let mut c = open()?;
    open_story(&mut c, 0, difficulty)?;
    for (index, episode) in path.into_iter().enumerate() {
        let next = path.get(index + 1).copied().unwrap_or(100);
        let hero = [Hero::Ayame, Hero::Rin][index % 2];
        let expected = Request {
            episode,
            hero,
            difficulty,
            ..Default::default()
        };
        let Process::Menu(menu) = &c.process else {
            panic!("Expected item select")
        };
        assert_eq!(menu.screen(), Page::Items);
        assert_eq!(menu.request, expected);
        assert_eq!(c.save.game.movies[index + 1], 0);
        let mut ports = [Port::default(), Port::default()];
        ports[0].digital.pressed = START;
        for field in 0..240 {
            if coop && field == 80 {
                assert_eq!(c.process.page(), Some(Page::Items));
                ports[0] = Port::default();
                ports[1].digital.pressed = START;
            }
            c.tick(&mut ports, &mut || 7)?;
            if c.process.page() != Some(Page::Items) {
                break;
            }
        }
        assert_eq!(c.process.page(), Some(Page::Loading(episode)));
        wait_for_world(&mut c)?;
        let w = c.world_mut().unwrap();
        assert_eq!(w.data.definition.hero, hero);
        assert_eq!(
            w.partner.as_ref().map(|p| p.data.definition.hero),
            coop.then(|| hero.other())
        );
        assert_eq!(w.mission.mode, GameMode::Story);
        assert_eq!(w.mission.episode, i16::from(episode));
        set_branch(w, next)?;
        record(&mut c, next)?;
        let progress = &c.save.game;
        let mission = &progress.missions[usize::from(episode)];
        assert_eq!(mission.available, 1);
        assert!(mission.rank[hero as usize][0][difficulty as usize] >= 0);
        assert_eq!(mission.rank[1 - hero as usize][0][difficulty as usize], -1);
        assert!(progress.title_enabled(1));
        if next == 100 {
            assert_eq!(c.process.page(), Some(Page::Title));
            first_picture(&mut c, Part::Title, 23)?;
            skip_movie(&mut c, Part::Title)?;
            assert!(c.at_title());
            break;
        }
        assert_eq!(progress.missions[usize::from(next)].available, 0);
        assert_eq!(progress.movies[usize::from(next) + 12], 0);
        assert_eq!(progress.movies[index + 2], -1);
        assert_eq!(c.movie.as_ref().unwrap().part, Part::Preview(next));
        if index < 2 {
            // Resume each protagonist by loading the slot and choosing Story.
            c = open()?;
            open_story(&mut c, next, difficulty)?;
        } else {
            first_picture(&mut c, Part::Preview(next), 7)?;
            skip_movie(&mut c, Part::Preview(next))?;
            first_picture(&mut c, Part::Narration(next), 30)?;
            skip_movie(&mut c, Part::Narration(next))?;
            assert!(!c.playing_movie());
        }
    }
    let progress = &c.save.game;
    assert_eq!(progress.last_mission(GameMode::Story), 12);
    assert_eq!(progress.last_mission(GameMode::AllMissions), 12);
    assert_eq!(
        progress
            .missions
            .iter()
            .filter(|m| m.available == 1)
            .count(),
        12
    );
    assert!(
        progress
            .characters
            .iter()
            .all(|h| h.points > 0 && h.unlocks != 0 && h.costumes[1] == 0)
    );
    assert_eq!(progress.gallery[19], 0);
    assert_eq!(&progress.movies[30..], &[0, -1]);
    assert_eq!(progress.survival[0].status, -1);
    assert!(
        progress.survival[1..]
            .iter()
            .all(|s| s.status == if difficulty > 0 { 0 } else { -1 })
    );
    if difficulty == 1 {
        unlocks::replay_after_credits(open()?)?;
    }
    if difficulty > 0 {
        gallery_movie(&mut c, 30)?;
    }
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_easy_ending() -> Result<()> {
    route([0, 1, 3, 5, 6, 7, 9, 11, 12, 13, 15, 16], 0, false)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_normal_ending() -> Result<()> {
    route([0, 2, 4, 5, 6, 8, 10, 11, 12, 14, 15, 17], 1, false)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_hard_coop_ending() -> Result<()> {
    route([0, 1, 3, 5, 6, 7, 10, 11, 12, 14, 15, 16], 2, true)
}

fn gallery_movie(c: &mut Campaign, film: usize) -> Result<()> {
    use tenchu_assets::kurenai::menu::GalleryPage;
    open_title(c, 4)?;
    assert_eq!(c.process.page(), Some(Page::Gallery(GalleryPage::Menu)));
    let mut ports = [Port::default(), Port::default()];
    for _ in 0..110 {
        c.tick(&mut ports, &mut || 7)?;
    }
    ports[0].menu_repeat = DOWN;
    for _ in 0..3 {
        c.tick(&mut ports, &mut || 7)?;
    }
    ports[0].menu_repeat = 0;
    ports[0].digital.pressed = CIRCLE;
    c.tick(&mut ports, &mut || 7)?;
    assert_eq!(c.process.page(), Some(Page::Gallery(GalleryPage::Movies)));
    ports[0].digital.pressed = 0;
    for _ in 0..70 {
        c.tick(&mut ports, &mut || 7)?;
    }
    for page in (film..=31).rev() {
        ports[0].menu_repeat = LEFT;
        c.tick(&mut ports, &mut || 7)?;
        ports[0] = Port::default();
        for _ in 0..40 {
            c.tick(&mut ports, &mut || 7)?;
        }
        ports[0].digital.pressed = CIRCLE;
        c.tick(&mut ports, &mut || 7)?;
        ports[0].digital.pressed = 0;
        if page != film {
            assert_eq!(c.events, [menu::Event::Sound(24, 2)]);
        }
    }
    assert_eq!(c.save.game.movies[film], 1);
    let previous = c.storage.load()?.unwrap().game.movies[film];
    input::return_from_gallery_movie(c, if film == 30 { 55 } else { 56 })?;
    if previous == 0 {
        commit_save(c)?;
    } else {
        assert_eq!(previous, 1);
    }
    assert_eq!(c.process.page(), Some(Page::Gallery(GalleryPage::Menu)));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_pause_returns_keep_live_unlocks_only() -> Result<()> {
    let mut c = Campaign::with_disc(assets()?, Storage::volatile(), None, false)?;
    let request = Request::default();
    c.save.settings.show_initial_options = false;
    let stock = c.save.game.characters[1].stock;
    let mut carried = c.save.loadout(request.hero);
    carried.take(&c.tables.item_menu, 10008).unwrap();
    c.start(request, carried)?;
    let w = c.world_mut().unwrap();
    // No scene task in this isolated pause callback.
    w.story = None;
    for _ in 0..4 {
        w.tick(&Port::default(), Control::default(), &mut || 7)?;
    }
    w.mission.cutscene_unlock[0] = 0;
    w.mission.boss_status[0] = 0;
    w.mission.score.scrolls[4] = 20;
    c.pause_action(pause::Action::Restart)?;
    for _ in 0..66 {
        c.tick(&mut [Port::default(), Port::default()], &mut || 7)?;
    }
    assert!(matches!(c.process, Process::Loading(_)));
    wait_for_world(&mut c)?;
    let w = c.world_mut().unwrap();
    assert_eq!(w.mission.boss_status[0], 0);
    assert_eq!(w.mission.cutscene_unlock[0], 0);
    assert_eq!(w.mission.score.scrolls, [0; 5]);
    assert_eq!(w.player.actor.inventory.count(10008), 1);
    w.mission.cutscene_unlock[1] = 0;
    c.pause_action(pause::Action::Title)?;
    assert!(c.at_title());
    assert_eq!(c.save.game.characters[1].stock, stock);
    assert_eq!(&c.save.game.cutscenes[..2], &[0, 0]);
    assert!(c.save.game.title_enabled(3));
    assert!(!c.save.game.title_enabled(1));
    assert!(c.storage.load()?.is_none());
    // ProcessReset keeps title_flag, so no second Start prompt.
    let mut ports = [Port::default(), Port::default()];
    ports[0].digital.pressed = CIRCLE;
    for _ in 0..60 {
        c.tick(&mut ports, &mut || 7)?;
    }
    assert_eq!(c.process.page(), Some(Page::Missions));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_item_pages_retry_state_and_returns() -> Result<()> {
    use tenchu_kurenai::input::TRIANGLE;
    let root = std::env::temp_dir().join(format!("tenchu-krn-bags-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let mut c = Campaign::with_disc(assets()?, Storage::at(root.join(CARD_FILE)), None, true)?;
    open_story(&mut c, 0, 1)?;

    let step = |c: &mut Campaign, controller: usize, button: u16, ticks: usize| -> Result<()> {
        let mut ports = [Port::default(), Port::default()];
        ports[controller].digital.pressed = button;
        for _ in 0..ticks {
            c.tick(&mut ports, &mut || 7)?;
            ports[controller].digital.pressed = 0;
        }
        Ok(())
    };
    // The partner selector is inactive through narration and the lead
    // selector's initial scene read. iselMain requests music on step 12.
    step(&mut c, 1, CIRCLE, 41)?;
    assert!(c.events.is_empty());
    step(&mut c, 1, CIRCLE, 1)?;
    assert_eq!(
        c.events,
        [menu::Event::Music {
            id: 4,
            repeat: true
        }]
    );
    step(&mut c, 0, 0, 4)?;
    step(&mut c, 0, CIRCLE, 1)?;
    step(&mut c, 0, START, 80)?;
    assert_eq!(c.process.page(), Some(Page::Items));
    step(&mut c, 1, CIRCLE, 1)?;
    step(&mut c, 1, TRIANGLE, 80)?;
    step(&mut c, 0, START, 80)?;
    assert_eq!(c.process.page(), Some(Page::Items));
    step(&mut c, 1, CIRCLE, 1)?;
    step(&mut c, 1, CIRCLE, 1)?;
    step(&mut c, 1, START, 80)?;
    wait_for_world(&mut c)?;
    let counts = |c: &Campaign| {
        let w = c.world().unwrap();
        let p = w.partner.as_deref().unwrap();
        assert_eq!(
            (w.data.definition.hero, p.data.definition.hero),
            (Hero::Ayame, Hero::Rin)
        );
        [
            w.player.actor.inventory.count(10001),
            p.player.actor.inventory.count(10001),
        ]
    };
    assert_eq!(counts(&c), [1, 2]);
    let use_one = |c: &mut Campaign| {
        assert!(
            c.world_mut()
                .unwrap()
                .partner
                .as_deref_mut()
                .unwrap()
                .player
                .actor
                .inventory
                .scatter(10001)
        );
    };
    use_one(&mut c);
    let state = c.checkpoint(
        &Pads::default(),
        &Default::default(),
        &mut crate::rewind::Recorder::default(),
    )?;
    c.retry()?;
    wait_for_world(&mut c)?;
    assert_eq!(counts(&c), [1, 2]);
    c.restore(state.decode()?, false, false)?;
    assert_eq!(counts(&c), [1, 1]);
    assert_eq!(c.save.game.characters[0].stock[1], 2);

    let w = c.world_mut().unwrap();
    assert!(
        w.partner
            .as_deref_mut()
            .unwrap()
            .player
            .actor
            .inventory
            .add(10008, 2)
    );
    w.mission.game.next_episode = Some(1);
    w.mission.score.scrolls = [1, 2, 2, 1, 3];
    c.leave(Exit::Results)?;
    c.load_art()?;
    record(&mut c, 1)?;
    let game = c.storage.load()?.unwrap().game;
    assert_eq!(
        [game.characters[0].stock[1], game.characters[0].stock[8]],
        [1, 8]
    );
    assert_eq!(game.missions[0].rank[0][0][1], -1);
    assert!(game.missions[0].rank[1][0][1] >= 0);
    fs::remove_dir_all(root).unwrap();
    Ok(())
}
