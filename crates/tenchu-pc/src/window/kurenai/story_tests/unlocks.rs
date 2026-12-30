//! The last missing All Missions record through the JP card and bonus film.
use super::*;
use tenchu_kurenai::input::{RIGHT, UP};

fn check_cast(c: &Campaign, archive: u16, parts: u32) {
    let preview = match &c.process {
        Process::Menu(menu) => menu.preview(),
        Process::Results(results, _) => results.preview(),
        _ => None,
    }
    .expect("Missing Kurenai preview");
    let actor = &preview.actors[0];
    assert_eq!(actor.slot, archive);
    assert_eq!(actor.skin.resource, archive);
    assert_eq!(actor.model.parts & parts, parts);
}

fn result_preview(c: &mut Campaign, secret: i16, rank: u8, archive: u16) -> Result<()> {
    // Drive the results handoff without simulating a final battle.
    let m = &mut c.world_mut().unwrap().mission;
    m.score.secret = secret;
    m.game.end = Some(Exit::Results);
    let mut ports = [Port::default(), Port::default()];
    let mut dispatched = None;
    for _ in 0..180 {
        let m = &c.world().unwrap().mission;
        if m.game.completed_exit() == Some(Exit::Results) {
            let mut rng = m.random;
            rng.weapon_highlights(&mut || 7);
            dispatched = Some(rng);
        }
        c.tick(&mut ports, &mut || 7)?;
        if !matches!(c.process, Process::Game(_)) {
            break;
        }
    }
    let Process::Results(result, _) = &c.process else {
        panic!("Missing results")
    };
    assert_eq!(result.score.rank(), rank);
    assert_eq!(dispatched, Some(result.random));
    assert!(!c.playing_movie());
    let first = if rank == 4 { 36 } else { 38 };
    for field in 1..=first {
        c.tick(&mut ports, &mut || 7)?;
        let Process::Results(result, _) = &c.process else {
            unreachable!()
        };
        assert_eq!(result.preview().is_some(), field == first);
    }
    check_cast(c, archive, if archive < 5 { 0x81 } else { 0x80 });
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_all_missions_bonus_movie() -> Result<()> {
    let root = std::env::temp_dir().join(format!("tenchu-krn-bonus-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let disc = assets()?;
    let open = || {
        Campaign::with_disc(
            Arc::clone(&disc),
            Storage::at(root.join(CARD_FILE)),
            None,
            false,
        )
    };
    let mut save = Save::default();
    save.settings.show_initial_options = false;
    save.settings.show_initial_mission_select = false;
    // One difficulty per hero and layout suffices. Leave the final layout
    // for the non-story hero at a different difficulty from her other clears.
    for mission in &mut save.game.missions {
        mission.available = 1;
        for row in mission.rank.iter_mut().flatten() {
            row[1] = 2;
        }
    }
    save.game.missions[17].rank[Hero::Ayame as usize][2][1] = -1;
    save.game.characters[1].points = 1050;
    save.game.characters[1].unlocks = 0x1fff;
    save.game.check_gallery(&disc.save_tables()?);
    assert!(save.game.select_costume(Hero::Rin, 1));
    assert!(save.game.select_costume(Hero::Ayame, 3));
    assert_eq!(save.game.movies[31], -1);
    fs::write(root.join(CARD_FILE), save.encode()).unwrap();

    let mut c = open()?;
    open_title(&mut c, 1)?;
    assert_eq!(c.process.page(), Some(Page::Players));
    let mut ports = [Port::default(), Port::default()];
    for _ in 0..72 {
        c.tick(&mut ports, &mut || 7)?;
    }
    check_cast(&c, 1, 0x81);
    ports[0].menu_repeat = RIGHT;
    c.tick(&mut ports, &mut || 7)?;
    ports[0].menu_repeat = 0;
    for _ in 0..80 {
        c.tick(&mut ports, &mut || 7)?;
    }
    check_cast(&c, 9, 0x80);
    ports[0].digital.pressed = CIRCLE;
    for _ in 0..500 {
        c.tick(&mut ports, &mut || 7)?;
        if c.process.page() != Some(Page::Players) {
            break;
        }
    }
    assert_eq!(c.process.page(), Some(Page::Missions));
    ports[0] = Port::default();
    for _ in 0..63 {
        c.tick(&mut ports, &mut || 7)?;
    }
    ports[0].menu_repeat = DOWN;
    for _ in 0..17 {
        c.tick(&mut ports, &mut || 7)?;
    }
    ports[0].menu_repeat = 0;
    ports[0].digital.pressed = R1 | CIRCLE;
    c.tick(&mut ports, &mut || 7)?;
    ports[0] = Port::default();
    for _ in 0..15 {
        c.tick(&mut ports, &mut || 7)?;
    }
    ports[0].menu_repeat = RIGHT;
    for _ in 0..2 {
        c.tick(&mut ports, &mut || 7)?;
    }
    ports[0].menu_repeat = 0;
    ports[0].digital.pressed = CIRCLE;
    for _ in 0..60 {
        c.tick(&mut ports, &mut || 7)?;
        if c.process.page() != Some(Page::Missions) {
            break;
        }
    }
    let Process::Menu(menu) = &c.process else {
        panic!("Expected item select")
    };
    assert_eq!(menu.screen(), Page::Items);
    assert_eq!(
        menu.request,
        Request {
            mode: GameMode::AllMissions,
            episode: 17,
            hero: Hero::Ayame,
            layout: 2,
            difficulty: 2,
        }
    );
    assert!(!c.playing_movie());
    ports[0].digital.pressed = START;
    for _ in 0..136 {
        c.tick(&mut ports, &mut || 7)?;
        if c.process.page() != Some(Page::Items) {
            break;
        }
    }
    wait_for_world(&mut c)?;
    let w = c.world_mut().unwrap();
    assert_eq!(w.data.definition.hero, Hero::Ayame);
    assert_eq!(w.mission.mode, GameMode::AllMissions);
    assert_eq!(w.mission.episode, 17);
    assert_eq!(w.display.player_archive, 9);
    result_preview(&mut c, 500, 4, 9)?;
    choose_destination(&mut c, CIRCLE)?;
    assert_eq!(c.process.page(), Some(Page::Players));
    assert_eq!(
        c.save.game.missions[17].rank[Hero::Ayame as usize][2],
        [-1, -1, 4]
    );
    assert_eq!(&c.save.game.movies[30..], &[-1, 0]);

    for _ in 0..2 {
        let mut replay = open()?;
        gallery_movie(&mut replay, 31)?;
        assert_eq!(&replay.storage.load()?.unwrap().game.movies[30..], &[-1, 1]);
    }
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_imported_rank() -> Result<()> {
    let root = std::env::temp_dir().join(format!("tenchu-krn-medal-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let card = root.join(CARD_FILE);
    let mut imported = Save::default();
    imported.settings.show_initial_options = false;
    imported.settings.show_initial_mission_select = false;
    imported.game.missions[0].available = 1;
    imported.game.missions[0].rank[Hero::Ayame as usize][0][1] = i8::MAX;
    let image = imported.encode();
    fs::write(&card, &image).unwrap();
    let mut c = Campaign::with_disc(assets()?, Storage::at(card.clone()), None, false)?;
    open_title(&mut c, 0)?;
    let mut ports = [Port::default(), Port::default()];
    for _ in 0..73 {
        c.tick(&mut ports, &mut || 7)?;
    }
    let Process::Menu(menu) = &c.process else {
        unreachable!()
    };
    assert_eq!(menu.screen(), Page::Missions);
    let art = c.art.as_ref().unwrap();
    let mut reference = c.save.clone();
    reference.game.missions[0].rank[Hero::Ayame as usize][0][1] = -1;
    let blank = menu.draw(&reference, art);
    assert_eq!(menu.draw(&c.save, art), blank);
    for rank in [i8::MIN, -2, 5, 0, 4] {
        reference.game.missions[0].rank[Hero::Ayame as usize][0][1] = rank;
        assert_eq!(menu.draw(&reference, art) != blank, matches!(rank, 0 | 4));
    }
    assert_eq!(c.save, imported);
    assert_eq!(fs::read(&card).unwrap(), image);
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

// Enter All Missions on the slot just written by the normal ending fixture.
// Only the second ending and layouts 0 and 1 are available at this point.
pub(super) fn replay_after_credits(mut c: Campaign) -> Result<()> {
    let prior = c.storage.load()?.unwrap();
    assert_eq!(prior.game.movies[30], 0);
    assert_eq!(prior.game.missions[16].available, -1);
    assert_eq!(prior.game.missions[17].available, 1);
    let advance = |c: &mut Campaign, fields, button| -> Result<()> {
        let mut ports = [Port::default(), Port::default()];
        ports[0].digital.pressed = button;
        ports[0].menu_repeat = button;
        for _ in 0..fields {
            c.tick(&mut ports, &mut || 7)?;
            ports[0] = Port::default();
        }
        Ok(())
    };
    let memory = |c: &mut Campaign| -> Result<()> {
        open_title(c, 5)?;
        assert_eq!(c.process.page(), Some(Page::Options));
        advance(c, 92, 0)?;
        for _ in 0..4 {
            advance(c, 1, DOWN)?;
        }
        advance(c, 40, CIRCLE)
    };
    memory(&mut c)?;
    advance(&mut c, 1, UP)?;
    advance(&mut c, 1, RIGHT)?;
    assert!(!c.save.settings.auto_save);
    advance(&mut c, 40, CROSS)?;
    advance(&mut c, 35, CROSS)?;
    open_title(&mut c, 1)?;
    advance(&mut c, 75, 0)?;
    advance(&mut c, 1, CIRCLE)?;
    for _ in 0..500 {
        if c.process.page() != Some(Page::Players) {
            break;
        }
        advance(&mut c, 1, 0)?;
    }
    assert_eq!(c.process.page(), Some(Page::Missions));
    advance(&mut c, 63, 0)?;
    for _ in 0..11 {
        advance(&mut c, 1, RIGHT)?;
    }
    advance(&mut c, 1, CIRCLE)?;
    assert_eq!(c.events, [menu::Event::Sound(24, 2)]);
    advance(&mut c, 1, DOWN)?;
    advance(&mut c, 15, CIRCLE | R1)?;
    advance(&mut c, 1, RIGHT)?;
    advance(&mut c, 1, RIGHT)?;
    advance(&mut c, 1, CIRCLE)?;
    assert_eq!(c.events, [menu::Event::Sound(24, 2)]);
    advance(&mut c, 1, LEFT)?;
    advance(&mut c, 66, CIRCLE)?;
    let Process::Menu(items) = &c.process else {
        panic!("Expected All Missions items")
    };
    assert_eq!(items.screen(), Page::Items);
    assert_eq!(
        items.request,
        Request {
            mode: GameMode::AllMissions,
            hero: Hero::Rin,
            episode: 17,
            difficulty: 2,
            layout: 1,
        }
    );
    advance(&mut c, 38, 0)?;
    advance(&mut c, 68, START)?;
    wait_for_world(&mut c)?;
    result_preview(&mut c, 500, 4, 0)?;
    select_result(&mut c, CROSS)?;
    assert_eq!(c.process.page(), Some(Page::Title));
    let rank = |s: &Save| s.game.missions[17].rank[Hero::Rin as usize][1][2];
    assert_eq!(rank(&prior), -1);
    assert_eq!(rank(&c.save), 4);

    skip_movie(&mut c, Part::Title)?;
    assert_eq!(c.storage.load()?.unwrap(), prior);

    // Cancel a manual load with unsaved progress, then accept the next load.
    memory(&mut c)?;
    advance(&mut c, 1, DOWN)?;
    advance(&mut c, 85, CIRCLE)?;
    advance(&mut c, 4, CROSS)?;
    advance(&mut c, 26, CIRCLE)?;
    assert_eq!(rank(&c.save), 4);
    advance(&mut c, 85, CIRCLE)?;
    advance(&mut c, 202, CIRCLE)?;
    advance(&mut c, 26, CIRCLE)?;
    assert_eq!(c.save.settings, prior.settings);
    assert_eq!(c.save.game.missions, prior.game.missions);
    assert_eq!(c.save.game.characters, prior.game.characters);
    assert_eq!(c.storage.load()?.unwrap(), prior);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_all_missions_restored_costume() -> Result<()> {
    let mut c = Campaign::with_disc(assets()?, Storage::volatile(), None, false)?;
    let request = Request {
        mode: GameMode::AllMissions,
        hero: Hero::Rin,
        ..Request::default()
    };
    c.save.game.characters[0].costumes[1] = 0;
    assert!(c.save.game.select_costume(Hero::Rin, 1));
    c.save.game.missions[0].rank[0][0][1] = 4;
    c.save.game.missions[0].score[0][0][1] = 600;
    let original = c.save.clone();
    c.launch_with_costumes(request, false, [Some(2), None])?;
    let checkpoint = c.checkpoint(
        &Pads::default(),
        &crate::settings::Settings::default(),
        &mut crate::rewind::Recorder::default(),
    )?;
    c.launch_with_costumes(request, false, [Some(0), None])?;
    assert_eq!(c.world().unwrap().display.player_archive, 0);
    c.restore(checkpoint.decode()?, false, true)?;
    assert_eq!(c.world().unwrap().display.player_archive, 2);
    result_preview(&mut c, -1000, 0, 2)?;
    let mut ports = [Port::default(), Port::default()];
    ports[0].digital.pressed = CIRCLE;
    for _ in 0..1500 {
        c.tick(&mut ports, &mut || 7)?;
        if !matches!(c.process, Process::Results(..)) {
            break;
        }
    }
    assert_eq!(c.process.page(), Some(Page::Players));
    assert_eq!(c.save.game.missions[0].score[0][0][1], 600);
    ports[0] = Port::default();
    for _ in 0..75 {
        c.tick(&mut ports, &mut || 7)?;
    }
    check_cast(&c, 1, 0x81);
    c.main_menu()?;
    assert_eq!(c.save, original);
    assert!(c.storage.load()?.is_none());
    Ok(())
}
