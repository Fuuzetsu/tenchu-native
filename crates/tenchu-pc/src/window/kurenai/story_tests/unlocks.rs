//! The last missing All Missions record through the JP card and bonus film.
use super::*;
use tenchu_kurenai::input::RIGHT;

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
    for _ in 0..180 {
        c.tick(&mut ports, &mut || 7)?;
        if !matches!(c.process, Process::Game(_)) {
            break;
        }
    }
    let Process::Results(result, _) = &c.process else {
        panic!("Missing results")
    };
    assert_eq!(result.score.rank(), rank);
    assert!(!c.playing_movie());
    for _ in 0..35 {
        c.tick(&mut ports, &mut || 7)?;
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
    for _ in 0..40 {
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
    for _ in 0..25 {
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
    for _ in 0..100 {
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
    for _ in 0..40 {
        c.tick(&mut ports, &mut || 7)?;
    }
    check_cast(&c, 1, 0x81);
    c.main_menu()?;
    assert_eq!(c.save, original);
    assert!(c.storage.load()?.is_none());
    Ok(())
}
