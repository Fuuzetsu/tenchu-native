//! ProcessTutorial keeps a single dirty flag for the whole training visit.
use super::*;

fn last_lesson(c: &mut Campaign, rewarded: bool) -> Result<()> {
    let mut pads = [Port::default(), Port::default()];
    advance(c, 0, 48)?;
    assert!(
        c.menu_guide(false)
            .unwrap()
            .selection
            .contains("Basic controls")
    );
    // Back out of the first explanation page and re-open it. This
    // alone does not count as a new completion.
    pads[0].menu_repeat = DOWN;
    for _ in 0..7 {
        c.tick(&mut pads, &mut || 7)?;
    }
    pads[0].menu_repeat = 0;
    assert!(
        c.menu_guide(false)
            .unwrap()
            .selection
            .contains("Other techniques")
    );
    let mut progress = c.save.game.clone();
    for button in [CROSS, START] {
        advance(c, CIRCLE, 65)?;
        let t = c.world().unwrap().tutorial.as_ref().unwrap();
        assert_eq!(t.lesson(), 7);
        let hint = c.menu_guide(false).unwrap();
        assert!(hint.selection.contains("Page 1 of"));
        assert!(hint.controls.contains(&"Start  Practice"));
        assert!(!t.apply(&mut progress));
        advance(c, button, 49)?;
    }
    let w = c.world().unwrap();
    assert_eq!(w.roster.active_count(), 2);
    assert!(w.tutorial.as_ref().unwrap().playing());
    let guide = c.menu_guide(false).unwrap();
    assert!(guide.selection.contains("map"));
    assert!(guide.controls.contains(&"Start  Finish lesson"));
    pads[1].digital.pressed = START;
    c.tick(&mut pads, &mut || 7)?;
    assert!(c.world().unwrap().tutorial.as_ref().unwrap().playing());
    pads[1].digital.pressed = 0;
    advance(c, START, 49)?;
    let w = c.world().unwrap();
    assert!(!w.show_hud);
    assert_eq!(w.roster.active_count(), 0);
    let tutorial = w.tutorial.as_ref().unwrap();
    assert_eq!(tutorial.apply(&mut progress), rewarded);
    assert_eq!(progress.tutorial, [1; 8]);
    assert!(progress.characters.iter().all(|ch| ch.stock[36] == 1));
    // Utusemi has its own acknowledgement the first time.
    if rewarded {
        assert!(
            c.menu_guide(false)
                .unwrap()
                .selection
                .contains("Resurrection")
        );
        advance(c, CROSS, 2)?;
        assert!(!c.world().unwrap().tutorial.as_ref().unwrap().finished());
    }
    advance(c, CROSS, 1)?;
    for _ in 0..150 {
        c.tick(&mut pads, &mut || 7)?;
        if c.world().is_none() {
            return Ok(());
        }
    }
    panic!("Training failed to return to the menu")
}

fn training_handoff(c: &mut Campaign, hero: Hero) -> Result<()> {
    let mut pads = [Port::default(), Port::default()];
    let (early, late) = match hero {
        Hero::Ayame => (0, L1),
        Hero::Rin => (L1, 0),
    };
    for _ in 0..2 {
        assert!(c.world().is_none());
        pads[0].digital.held = early;
        pads[1].digital.held = late;
        c.tick(&mut pads, &mut || 7)?;
    }
    assert!(c.world().is_none());
    pads[0].digital.held = late;
    pads[1].digital.held = early;
    c.tick(&mut pads, &mut || 7)?;
    let w = c.world().unwrap();
    assert_eq!(w.data.definition.hero, hero);
    assert_eq!(
        w.partner.as_ref().unwrap().data.definition.hero,
        hero.other()
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tutorial_first_lesson_from_title() -> Result<()> {
    let root = std::env::temp_dir().join(format!("tenchu-krn-first-lesson-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let card = root.join(CARD_FILE);
    let disc = assets()?;
    let open = || Campaign::with_disc(Arc::clone(&disc), Storage::at(card.clone()), None, true);

    // First visit from Training goes through setup, with no second
    // invitation to enter Training. Press L1 on the game task only.
    let mut c = open()?;
    open_title(&mut c, 2)?;
    assert_eq!(c.process.page(), Some(Page::Options));
    advance(&mut c, 0, 108)?;
    advance(&mut c, START, 14)?;
    advance(&mut c, CIRCLE, 19)?;
    advance(&mut c, CROSS, 3)?;
    training_handoff(&mut c, Hero::Ayame)?;
    complete_basic(&mut c, 0)?;
    advance(&mut c, CROSS, 70)?;
    commit_save(&mut c)?;
    assert!(c.at_title());
    let saved = c.storage.load()?.unwrap();
    assert!(!saved.settings.show_initial_options);
    assert!(saved.settings.show_initial_mission_select);
    assert_eq!(saved.game.tutorial, [1, 0, 0, 0, 0, 0, 0, 0]);
    drop(c);

    // Reopen the card. Release L1 after the title task finishes and
    // before the first game task. A repeat lesson earns no second save.
    let mut c = open()?;
    advance(&mut c, 0, 405)?;
    assert!(c.at_title());
    advance(&mut c, 0, 50)?;
    advance(&mut c, START, 16)?;
    advance(&mut c, START, 2)?;
    advance(&mut c, DOWN, 1)?;
    advance(&mut c, DOWN, 1)?;
    advance(&mut c, CIRCLE, 1)?;
    let mut pads = [Port::default(), Port::default()];
    pads[0].digital.held = L1;
    for _ in 0..60 {
        c.tick(&mut pads, &mut || 7)?;
        if c.events.contains(&menu::Event::StopMusic) {
            break;
        }
    }
    assert!(c.events.contains(&menu::Event::StopMusic));
    training_handoff(&mut c, Hero::Rin)?;
    complete_basic(&mut c, 0)?;
    advance(&mut c, CROSS, 70)?;
    assert!(c.at_title());
    assert_eq!(c.storage.load()?.unwrap(), saved);
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tutorial_card_return() -> Result<()> {
    let root = std::env::temp_dir().join(format!("tenchu-krn-training-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let card = root.join(CARD_FILE);
    let disc = assets()?;
    let open = || Campaign::with_disc(Arc::clone(&disc), Storage::at(card.clone()), None, true);
    let mut save = Save::default();
    save.game.tutorial[..7].fill(1);
    fs::write(&card, save.encode()).unwrap();

    // Take Training from the initial Story options. Hold L1 when the
    // prompt hands control to the process to put Ayame on pad one.
    let mut c = open()?;
    c.title(true)?;
    advance(&mut c, 0, 35)?;
    advance(&mut c, CIRCLE, 311)?;
    assert_eq!(c.process.page(), Some(Page::Options));
    for (buttons, fields) in [(START, 14), (CIRCLE, 19), (CROSS, 2)] {
        advance(&mut c, buttons, fields)?;
    }
    assert_eq!(c.process.page(), Some(Page::Options));
    advance(&mut c, CIRCLE, 2)?;
    training_handoff(&mut c, Hero::Ayame)?;
    last_lesson(&mut c, true)?;
    assert_eq!(fs::read(&card).unwrap(), save.encode());
    commit_save(&mut c)?;
    assert_eq!(c.process.page(), Some(Page::Missions));
    let written = fs::read(&card).unwrap();
    drop(c);

    // Re-open the physical slot from Title. The same completion with
    // Rin leading neither offers the reward nor opens another save.
    let mut c = open()?;
    open_title(&mut c, 2)?;
    let w = c.world().unwrap();
    assert_eq!(w.data.definition.hero, Hero::Rin);
    assert_eq!(
        w.partner.as_ref().unwrap().data.definition.hero,
        Hero::Ayame
    );
    last_lesson(&mut c, false)?;
    assert_eq!(c.process.page(), Some(Page::Title));
    assert_eq!(fs::read(&card).unwrap(), written);
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tutorial_keyboard() -> Result<()> {
    let mut c = Campaign::with_disc(assets()?, Storage::volatile(), None, false)?;
    c.launch_with_costumes(Request::quick(32, 0, None)?, false, [None; 2])?;
    advance(&mut c, 0, 48)?;
    advance(&mut c, CIRCLE, 65)?;
    let keyboard = crate::controls::Controls::default();
    let tip = |c: &Campaign| {
        c.guide_with_keys(false, Some(&keyboard))
            .unwrap()
            .objective
            .unwrap()
    };
    assert!(tip(&c).contains("Space (Cross) to jump"));
    assert!(c.save.settings.remap(0, 3));
    let page = tip(&c);
    assert!(
        page.contains("W / A / S / D") && page.contains("J (Square) to jump"),
        "{page}"
    );
    let controller = c.menu_guide(false).unwrap();
    assert!(controller.objective.unwrap().contains("Square to jump"));
    assert!(controller.controls.contains(&"Cross  Back"));
    advance(&mut c, CIRCLE, 1)?;
    assert!(tip(&c).contains("Left Alt"));
    advance(&mut c, START, 49)?;
    let tip = |c: &Campaign| c.guide_with_keys(false, Some(&keyboard)).unwrap().selection;
    assert!(tip(&c).contains("J to jump"));
    advance(&mut c, 0, 512)?;
    assert!(tip(&c).contains("Press J again"));
    advance(&mut c, START, 1)?;
    assert!(c.menu_guide(false).is_none());
    Ok(())
}

fn complete_basic(c: &mut Campaign, lesson: usize) -> Result<()> {
    advance(c, 0, 48)?;
    for _ in 0..lesson {
        advance(c, DOWN, 1)?;
    }
    advance(c, CIRCLE, 45)?;
    advance(c, START, 48)?;
    let tutorial = c.world().unwrap().tutorial.as_ref().unwrap();
    assert_eq!(tutorial.lesson(), lesson);
    assert!(tutorial.playing());
    advance(c, START, 48)?;
    assert!(!c.world().unwrap().show_hud);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tutorial_retry_before_card() -> Result<()> {
    let root = std::env::temp_dir().join(format!("tenchu-krn-lesson-retry-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let card = root.join(CARD_FILE);
    let mut original = Save::default();
    original.game.tutorial[1..].fill(1);
    fs::write(&card, original.encode()).unwrap();
    let mut c = Campaign::with_disc(assets()?, Storage::at(card.clone()), None, true)?;
    c.process = Process::Menu(Box::new(Menu::missions(Request::default())));
    c.action(Action::Tutorial, L1)?;
    complete_basic(&mut c, 0)?;
    // Retry current session before acknowledging the reward. The
    // course controller restarts, but the visit still owes a save.
    c.retry()?;
    advance(&mut c, 0, 48)?;
    let w = c.world().unwrap();
    assert_eq!(w.data.definition.hero, Hero::Ayame);
    assert_eq!(w.partner.as_ref().unwrap().data.definition.hero, Hero::Rin);
    let mut progress = original.game.clone();
    assert!(w.tutorial.as_ref().unwrap().apply(&mut progress));
    assert_eq!(progress.tutorial, [1; 8]);
    assert!(progress.characters.iter().all(|p| p.stock[36] == 1));
    assert_eq!(c.save.game.tutorial, progress.tutorial);
    assert_eq!(fs::read(&card).unwrap(), original.encode());
    advance(&mut c, CROSS, 70)?;
    commit_save(&mut c)?;
    assert_eq!(c.process.page(), Some(Page::Missions));
    assert_eq!(c.storage.load()?.unwrap().game.tutorial, [1; 8]);
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tutorial_quick_visit_from_story() -> Result<()> {
    let mut c = Campaign::with_disc(assets()?, Storage::volatile(), None, false)?;
    c.process = Process::Menu(Box::new(Menu::missions(Request::default())));
    c.action(Action::Tutorial, 0)?;
    complete_basic(&mut c, 0)?;
    // A new F6 launch uses a temporary copy, even if the caller was
    // already in Training with a Story destination.
    c.launch_with_costumes(Request::quick(32, 0, Some(Hero::Ayame))?, true, [None; 2])?;
    complete_basic(&mut c, 1)?;
    advance(&mut c, CROSS, 70)?;
    assert!(c.at_title());
    assert_eq!(c.save.game.tutorial, [1, 0, 0, 0, 0, 0, 0, 0]);
    assert!(c.backup.is_none());
    c.action(Action::Tutorial, 0)?;
    complete_basic(&mut c, 1)?;
    c.main_menu()?;
    assert_eq!(c.save.game.tutorial, [1, 1, 0, 0, 0, 0, 0, 0]);
    assert!(c.storage.load()?.is_none());
    Ok(())
}
