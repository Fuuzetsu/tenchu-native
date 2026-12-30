use super::*;
use std::fs;
use tenchu_kurenai::{
    input::{CIRCLE, CROSS},
    save::CARD_FILE,
};

fn advance(game: &mut Campaign, ticks: usize, pressed: u16, messages: &[usize]) -> Result<()> {
    let page = game.process.page().unwrap();
    assert!(matches!(page, Page::Startup | Page::AutoSave));
    let mut ports = [Port::default(), Port::default()];
    ports[0].digital.pressed = pressed;
    for _ in 0..ticks {
        game.tick(&mut ports, &mut || 0)?;
    }
    assert!(!game.playing_movie());
    let Process::Menu(menu) = &game.process else {
        panic!()
    };
    assert_eq!(menu.screen(), page);
    let art = game.art.as_ref().unwrap();
    let expected: Vec<_> = messages
        .iter()
        .map(|&id| {
            let sprite = art.options.card[id];
            sprite
                .uploaded(art.extra(sprite.page), sprite.x, sprite.y)
                .glyph()
        })
        .collect();
    assert_eq!(
        menu.draw(&game.save, art),
        expected,
        "after {ticks} ticks, messages {messages:?}"
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_option_preview_and_item_pitch_precede_display_tasks() -> Result<()> {
    use crate::rewind::Recorder;
    use tenchu_kurenai::{
        audio::Event::{Sound, Voice},
        input::{DOWN, LEFT, RIGHT, START},
    };
    // Compare one live menu field against just the JP command sequence,
    // beginning at the same timer, RNG seed and music playhead.
    fn compare(
        c: &mut Campaign,
        port: Port,
        cues: &[audio::Event],
        effects_volume: Option<u8>,
    ) -> Result<()> {
        let mut record = Recorder::default();
        c.audio.capture(&mut record)?;
        let mut direct = Audio::load(&c.assets)?;
        direct.restore(&c.assets, record.finish()?.decode()?)?;
        let mut seed = c.random;
        direct.events(&c.assets, cues.iter().copied(), &mut seed, &mut || 317)?;
        if let Some(volume) = effects_volume {
            direct.configure(
                volume,
                c.save.settings.music_volume,
                c.save.settings.surround,
            );
        }
        let actual = c.tick(&mut [port, Port::default()], &mut || 317)?;
        assert!(
            actual == direct.tick(&c.assets, false)?,
            "menu cues {cues:?}"
        );
        Ok(())
    }

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Arc::new(Disc::open(crate::source::open_disc(path.as_ref())?)?);
    let mut c = Campaign::with_disc(Arc::clone(&assets), Storage::volatile(), None, false)?;
    c.title(true)?;
    for _ in 0..150 {
        let mut p = Port::default();
        p.menu_repeat = START;
        p.digital.pressed = CIRCLE;
        c.tick(&mut [p, Port::default()], &mut || 317)?;
        if c.process.page() == Some(Page::Options) {
            break;
        }
    }
    assert_eq!(c.process.page(), Some(Page::Options));
    for _ in 0..120 {
        c.tick(&mut Default::default(), &mut || 317)?;
    }
    let mut ports = [Port::default(), Port::default()];
    ports[0].digital.pressed = CIRCLE;
    c.tick(&mut ports, &mut || 317)?;
    for _ in 0..45 {
        c.tick(&mut Default::default(), &mut || 317)?;
    }
    let mut p = Port::default();
    p.menu_repeat = DOWN;
    p.digital.held = LEFT;
    compare(&mut c, p, &[Voice(21, 1), Voice(30, 3)], Some(99))?;
    assert_eq!(c.save.settings.effects_volume, 99);
    // A surround toggle has two selection cues and no master command.
    let mut p = Port::default();
    p.menu_repeat = DOWN;
    p.digital.pressed = RIGHT;
    compare(&mut c, p, &[Voice(21, 1), Voice(21, 1)], None)?;
    assert!(c.audio.surround);

    let mut c = Campaign::with_disc(assets, Storage::volatile(), None, false)?;
    c.process = Process::Menu(Box::new(Menu::items(Request::default(), &c.save)));
    c.load_art()?;
    for _ in 0..64 {
        c.tick(&mut Default::default(), &mut || 317)?;
    }
    // A successful add chooses a free voice before tnTaskItemPause
    // samples the title color and background strips.
    let mut p = Port::default();
    p.digital.pressed = CIRCLE;
    compare(&mut c, p, &[Sound(30)], None)?;
    assert_eq!(c.events, [menu::Event::AutoSound(30)]);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_direct_start_keeps_effects_mute() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Arc::new(Disc::open(crate::source::open_disc(path.as_ref())?)?);
    let open = |quick| {
        let slot = Storage::volatile();
        let mut save = Save::default();
        save.settings.effects_volume = 0;
        save.settings.music_volume = 0;
        slot.write(&mut save)?;
        Campaign::with_disc(Arc::clone(&disc), slot, quick, false)
    };
    let audible = |game: &mut Campaign| -> Result<bool> {
        game.audio.event(
            &disc,
            audio::Event::Voice(22, 2),
            &mut game.random,
            &mut || 7,
        )?;
        Ok(game.audio.tick(&disc, false)?.iter().any(|&v| v != [0; 2]))
    };
    // A direct start and F6 during the startup checks both bypass the
    // title's first sound transfer. Normal retries have already run it.
    let mut quick = open(Some((0, 0)))?;
    assert!(!audible(&mut quick)?);
    quick.retry()?;
    story_tests::wait_for_world(&mut quick)?;
    assert!(!audible(&mut quick)?);
    let mut f6 = open(None)?;
    f6.launch_with_costumes(Request::default(), false, [None; 2])?;
    assert!(!audible(&mut f6)?);

    // A room's clean profile remains independent of the offline campaign.
    let mut room = f6.for_network(Request::default(), Default::default())?;
    assert!(audible(&mut room)?);
    assert!(!audible(&mut f6)?);

    let mut full = open(None)?;
    for _ in 0..405 {
        if full.at_title() {
            break;
        }
        full.tick(&mut [Port::default(), Port::default()], &mut || 7)?;
    }
    assert!(full.at_title());
    for episode in [0, 1] {
        let request = Request {
            episode,
            hero: hero(episode)?,
            ..Default::default()
        };
        full.prepare(request, full.save.loadout(request.hero))?;
        story_tests::wait_for_world(&mut full)?;
        assert!(!audible(&mut full)?);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_startup_before_company_logo() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Arc::new(Assets::open(crate::source::open_disc(path.as_ref())?)?);
    let open = |slot| {
        let mut game = Campaign::with_disc(Arc::clone(&assets), slot, None, false)?;
        game.intro();
        Ok::<_, String>(game)
    };
    let mut ports = [Port::default(), Port::default()];
    let mut empty = open(Storage::volatile())?;
    // Scene 10 loads nine sheets, then a full card check alternates
    // 90 requests and completion polls. The directory takes four fields.
    advance(&mut empty, 22, 0, &[])?;
    advance(&mut empty, 1, 0, &[11])?;
    advance(&mut empty, 185, 0, &[11])?;
    empty.tick(&mut ports, &mut || 0)?;
    assert_eq!(empty.movie.as_ref().unwrap().part, Part::Company);
    story_tests::first_picture(&mut empty, Part::Company, 35)?;
    story_tests::skip_movie(&mut empty, Part::Company)?;
    story_tests::first_picture(&mut empty, Part::Title, 21)?;
    story_tests::skip_movie(&mut empty, Part::Title)?;
    assert!(empty.at_title());
    assert!(empty.storage.load()?.is_none());

    let slot = Storage::volatile();
    let mut profile = Save::default();
    profile.game.characters[0].stock[31] = 5;
    profile.settings.auto_save = false;
    slot.write(&mut profile)?;
    let mut game = open(slot)?;
    assert_eq!(game.save, profile);
    game.save = Save::default();
    advance(&mut game, 208, 0, &[11])?;
    advance(&mut game, 1, 0, &[16])?;
    advance(&mut game, 13, CIRCLE, &[16])?;
    advance(&mut game, 1, 0, &[6])?;
    assert_eq!(game.save, profile);
    advance(&mut game, 180, 0, &[6])?;
    advance(&mut game, 1, 0, &[6])?;
    game.tick(&mut ports, &mut || 0)?;
    assert_eq!(game.movie.as_ref().unwrap().part, Part::Company);
    game.save.game.characters[0].stock[31] = 2;
    game.action(Action::Save, 0)?;
    assert_eq!(game.storage.load()?, Some(profile));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_startup_retry_and_continue() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Arc::new(Assets::open(crate::source::open_disc(path.as_ref())?)?);
    let root = std::env::temp_dir().join(format!("tenchu-krn-startup-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let file = root.join(CARD_FILE);
    let open = || Campaign::with_disc(Arc::clone(&assets), Storage::at(file.clone()), None, false);
    let mut saved = Save::default();
    saved.settings.music_volume = 56;
    let mut ports = [Port::default(), Port::default()];

    // Inaccessible slot. Restoring access during the delay restarts the check.
    fs::create_dir(&file).unwrap();
    let mut game = open()?;
    advance(&mut game, 203, 0, &[22])?;
    advance(&mut game, 2, CIRCLE, &[22])?;
    fs::remove_dir(&file).unwrap();
    fs::write(&file, saved.encode()).unwrap();
    // The yes/no prompt survives the first field of the new check.
    advance(&mut game, 60, 0, &[11, 27])?;
    advance(&mut game, 200, 0, &[6])?;
    advance(&mut game, 1, CIRCLE, &[6])?;
    game.tick(&mut ports, &mut || 0)?;
    assert!(game.at_title());
    assert_eq!(game.save, saved);
    game.save.settings.music_volume = 75;
    game.action(Action::Save, 0)?;
    game.load_art()?;
    advance(&mut game, 253, CIRCLE, &[19])?;
    assert_eq!(game.storage.load()?, Some(saved.clone()));
    // The first accepted choice remains latched until the quick
    // check ends, even if the opposite button follows immediately.
    advance(&mut game, 1, CIRCLE, &[19, 27])?;
    assert_eq!(game.events, [menu::Event::Sound(22, 0)]);
    advance(&mut game, 14, CROSS, &[19, 27])?;
    assert!(game.events.is_empty());
    advance(&mut game, 1, 0, &[30, 27])?;
    assert_eq!(game.storage.load()?, Some(saved.clone()));
    advance(&mut game, 14, 0, &[25])?;
    assert_eq!(game.storage.load()?.unwrap().settings.music_volume, 75);

    // A checksum failure is reported after the load request. Both buttons
    // trigger their sounds and Cross wins when pressed together.
    fs::write(&file, [1, 2, 3]).unwrap();
    let mut retry = open()?;
    advance(&mut retry, 209, 0, &[16])?;
    advance(&mut retry, 14, 0, &[24])?;
    advance(&mut retry, 45, CIRCLE, &[24, 40])?;
    advance(&mut retry, 1, CIRCLE | CROSS, &[24, 40, 27])?;
    assert_eq!(
        retry.events,
        [menu::Event::Sound(22, 0), menu::Event::Sound(21, 0)]
    );
    // The second key-on replaces the first on hardware voice zero.
    // Advance the IOP to the same phase as the first active prompt.
    let mut explicit = Audio::load(&assets)?;
    for _ in 0..268 {
        explicit.tick(&assets, false)?;
    }
    explicit.events(
        &assets,
        [audio::Event::Voice(22, 0), audio::Event::Voice(21, 0)],
        &mut Random::default(),
        &mut || 0,
    )?;
    explicit.tick(&assets, false)?;
    fs::write(&file, saved.encode()).unwrap();
    let samples = retry.tick(&mut ports, &mut || 0)?;
    assert!(samples.iter().any(|s| *s != [0; 2]));
    assert!(samples == explicit.tick(&assets, false)?);
    assert!(retry.audio.voice_in_use(0));
    assert!((1..24).all(|v| !retry.audio.voice_in_use(v)));
    advance(&mut retry, 215, 0, &[6])?;
    assert_eq!(retry.save, saved);

    // Continuing without loading must also protect a slot repaired later.
    fs::write(&file, [1, 2, 3]).unwrap();
    let mut skip = open()?;
    advance(&mut skip, 284, CIRCLE, &[24, 40, 27])?;
    skip.tick(&mut ports, &mut || 0)?;
    assert!(skip.at_title());
    assert_eq!(skip.save, Save::default());
    skip.action(Action::Save, 0)?;
    assert!(skip.at_title());
    assert_eq!(fs::read(&file).unwrap(), [1, 2, 3]);
    fs::write(&file, saved.encode()).unwrap();
    skip.action(Action::Save, 0)?;
    assert_eq!(skip.storage.load()?, Some(saved));
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_save_dialog_suspends_the_gallery_and_movies() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Arc::new(Assets::open(crate::source::open_disc(path.as_ref())?)?);
    let root = std::env::temp_dir().join(format!("tenchu-krn-saving-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let file = root.join(CARD_FILE);
    let mut game =
        Campaign::with_disc(Arc::clone(&assets), Storage::at(file.clone()), None, false)?;
    let mut ports = [Port::default(), Port::default()];
    game.action(Action::Gallery, 0)?;
    game.load_art()?;
    let gallery = game.process.page();
    game.action(Action::Save, 0)?;
    game.load_art()?;
    assert_eq!(game.process.page(), Some(Page::AutoSave));

    // Cancel creating a new save. The gallery keeps its position.
    advance(&mut game, 3, 0, &[])?;
    let Process::Menu(menu) = &game.process else {
        unreachable!()
    };
    assert_eq!(menu.fade().remaining, 2);
    advance(&mut game, 250, 0, &[15])?;
    advance(&mut game, 1, CROSS, &[15, 27])?;
    advance(&mut game, 14, 0, &[8, 27])?;
    advance(&mut game, 45, CIRCLE, &[8])?;
    advance(&mut game, 16, CIRCLE, &[10, 27])?;
    advance(&mut game, 1, CIRCLE, &[10, 27])?;
    game.tick(&mut ports, &mut || 0)?;
    assert_eq!(game.process.page(), gallery);
    assert!(!file.exists());

    // Lose and recover the slot during the Game Over save confirmation.
    game.main_menu()?;
    game.offer_save(Some(Launch::Title));
    game.load_art()?;
    advance(&mut game, 22, 0, &[11])?;
    let Process::Menu(menu) = &game.process else {
        unreachable!()
    };
    assert!(menu.fade().finished());
    assert_eq!(menu.fade().alpha, 0.);
    advance(&mut game, 186, 0, &[15])?;
    fs::create_dir(&file).unwrap();
    advance(&mut game, 60, 0, &[12, 27])?;
    advance(&mut game, 2, 0, &[12, 8])?;
    fs::remove_dir(&file).unwrap();
    advance(&mut game, 60, 0, &[11, 27])?;
    advance(&mut game, 186, 0, &[15])?;
    advance(&mut game, 60, CIRCLE, &[15, 27])?;
    assert!(!file.exists());
    advance(&mut game, 1, 0, &[17, 27])?;
    advance(&mut game, 12, CROSS, &[17])?;
    assert!(!file.exists());
    advance(&mut game, 3, CROSS, &[5])?;
    assert_eq!(game.storage.load()?, Some(game.save.clone()));
    game.tick(&mut ports, &mut || 0)?;
    assert_eq!(game.process.page(), Some(Page::Title));
    assert_eq!(game.movie.as_ref().unwrap().part, Part::Title);

    let mut temp = Campaign::with_disc(assets, Storage::volatile(), None, false)?;
    temp.main_menu()?;
    temp.action(Action::Save, 0)?;
    assert!(temp.at_title());
    assert!(temp.storage.load()?.is_none());
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_title_attract_and_movie_return() -> Result<()> {
    use tenchu_kurenai::menu::Event;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Arc::new(Disc::open(crate::source::open_disc(path.as_ref())?)?);
    let mut game = Campaign::with_disc(assets, Storage::volatile(), None, false)?;
    let mut ports = [Port::default(), Port::default()];
    let read_title = |game: &mut Campaign, ports: &mut [Port; 2]| -> Result<()> {
        for _ in 0..20 {
            game.tick(ports, &mut || 7)?;
            assert!(game.events.is_empty());
        }
        game.tick(ports, &mut || 7)?;
        assert!(game.events.contains(&Event::Music {
            id: 0,
            repeat: false
        }));
        Ok(())
    };
    for (resume, limit) in [(false, 5040), (true, 10800)] {
        game.title(resume)?;
        read_title(&mut game, &mut ports)?;
        for _ in 0..64 {
            if game.audio.music_status() == audio::Status::Playing {
                break;
            }
            game.tick(&mut ports, &mut || 7)?;
        }
        assert_eq!(game.audio.music_status(), audio::Status::Playing);
        // titleMain latches the timer at the playing poll. Fade on
        // elapsed > limit and hand off after scEffectFadeCheck succeeds.
        for elapsed in 0..=limit + 62 {
            game.tick(&mut ports, &mut || 7)?;
            if elapsed == limit || elapsed == limit + 1 {
                let Process::Menu(menu) = &game.process else {
                    panic!()
                };
                assert_eq!(
                    menu.fade().remaining,
                    if elapsed == limit { -1 } else { 59 }
                );
            }
            assert_eq!(game.playing_movie(), elapsed == limit + 62);
        }
        assert!(game.events.contains(&Event::StopMusic));
        story_tests::first_picture(&mut game, Part::Title, 22)?;
        story_tests::skip_movie(&mut game, Part::Title)?;
        assert!(game.at_title());
        read_title(&mut game, &mut ports)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_campaign_switch_while_card_busy() -> Result<()> {
    use crate::campaign_saves::{Catalog, Game, Manager};

    let root = std::env::temp_dir().join(format!("tenchu-krn-cards-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let primary = root.join(CARD_FILE);
    let mut saved = Save::default();
    saved.game.characters[1].stock[31] = 4;
    saved.settings.show_initial_options = false;
    let original = saved.encode();
    fs::write(&primary, &original).unwrap();
    let mut catalog = Catalog::load(primary.clone())?;
    let fresh = catalog.create("Fresh", None)?;
    let broken = catalog.create("Damaged", None)?;
    let file = catalog.path(fresh)?;
    let damaged = catalog.path(broken)?;
    fs::write(&damaged, [1, 2, 3]).unwrap();
    let mut manager = Manager::default();
    manager.open_at(Game::Kurenai, primary.clone())?;

    // Interrupt startup during the read. Neither the queued logo nor
    // the old profile may resume after switching campaigns.
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Arc::new(Disc::open(crate::source::open_disc(path.as_ref())?)?);
    let mut c = Campaign::with_disc(assets, Storage::at(primary.clone()), None, false)?;
    c.intro();
    advance(&mut c, 216, 0, &[16])?;
    c.switch(&mut manager, fresh)?;
    assert!(c.at_title());
    assert_eq!(c.save, Save::default());
    assert_eq!(Catalog::active_path(primary.clone())?, file);

    // A fresh save and an overwrite both remain reversible until the
    // native file request. A refused switch must leave the dialog alone.
    for (id, message) in [(0, 17), (fresh, 30)] {
        c.save.game.characters[1].stock[31] = 7;
        c.offer_save(Some(Launch::Title));
        c.load_art()?;
        advance(&mut c, 280, CIRCLE, &[message])?;
        manager.open_at(Game::Kurenai, primary.clone())?;
        assert!(c.switch(&mut manager, broken).is_err());
        assert_eq!(c.process.page(), Some(Page::AutoSave));
        c.switch(&mut manager, id)?;
        for _ in 0..40 {
            c.tick(&mut Default::default(), &mut || 7)?;
        }
        assert!(c.at_title());
        assert_eq!(
            c.save,
            if id == 0 {
                saved.clone()
            } else {
                Save::default()
            }
        );
        assert_eq!(fs::read(&primary).unwrap(), original);
        assert_eq!(fs::read(&damaged).unwrap(), [1, 2, 3]);
        assert!(!file.exists());
    }
    fs::remove_dir_all(root).unwrap();
    Ok(())
}
