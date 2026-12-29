use super::*;
use std::fs;
use tenchu_kurenai::{
    input::{CIRCLE, CROSS},
    save::CARD_FILE,
};

fn advance(game: &mut Campaign, ticks: usize, pressed: u16, messages: &[usize]) -> Result<()> {
    let mut ports = [Port::default(), Port::default()];
    ports[0].digital.pressed = pressed;
    for _ in 0..ticks {
        game.tick(&mut ports, &mut || 0)?;
    }
    assert!(!game.playing_movie());
    let Process::Menu(menu) = &game.process else {
        panic!()
    };
    assert_eq!(menu.screen(), Page::Startup);
    let art = game.art.as_ref().unwrap();
    let expected: Vec<_> = messages
        .iter()
        .map(|&id| {
            let sprite = art.options.card[id];
            sprite.uploaded(art.extra(sprite.page), sprite.x, sprite.y)
        })
        .collect();
    assert_eq!(menu.draw(&game.save, art), expected);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_startup_before_company_logo() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Rc::new(Assets::open(crate::source::open_disc(path.as_ref())?)?);
    let open = |slot| {
        let mut game = Campaign::with_disc(Rc::clone(&assets), slot, None, false)?;
        game.intro();
        Ok::<_, String>(game)
    };
    let mut ports = [Port::default(), Port::default()];
    let mut empty = open(Storage::volatile())?;
    advance(&mut empty, 3, 0, &[11])?;
    advance(&mut empty, 3, 0, &[11])?;
    empty.tick(&mut ports, &mut || 0)?;
    assert_eq!(empty.movie.as_ref().unwrap().part, Part::Company);
    assert!(empty.storage.load()?.is_none());

    let slot = Storage::volatile();
    let mut profile = Save::default();
    profile.game.characters[0].stock[31] = 5;
    profile.settings.auto_save = false;
    slot.write(&mut profile)?;
    let mut game = open(slot)?;
    assert_eq!(game.save, profile);
    game.save = Save::default();
    advance(&mut game, 7, 0, &[16])?;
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
    let assets = Rc::new(Assets::open(crate::source::open_disc(path.as_ref())?)?);
    let root = std::env::temp_dir().join(format!("tenchu-krn-startup-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let file = root.join(CARD_FILE);
    let open = || Campaign::with_disc(Rc::clone(&assets), Storage::at(file.clone()), None, false);
    let mut saved = Save::default();
    saved.settings.music_volume = 56;
    let mut ports = [Port::default(), Port::default()];

    // Inaccessible slot. Restoring access during the delay restarts the check.
    fs::create_dir(&file).unwrap();
    let mut game = open()?;
    advance(&mut game, 4, 0, &[22])?;
    advance(&mut game, 2, CIRCLE, &[22])?;
    fs::remove_dir(&file).unwrap();
    fs::write(&file, saved.encode()).unwrap();
    advance(&mut game, 3, 0, &[11])?;
    advance(&mut game, 5, 0, &[6])?;
    advance(&mut game, 1, CIRCLE, &[6])?;
    game.tick(&mut ports, &mut || 0)?;
    assert!(game.at_title());
    assert_eq!(game.save, saved);
    game.save.settings.music_volume = 75;
    game.action(Action::Save, 0)?;
    assert_eq!(game.storage.load()?.unwrap().settings.music_volume, 75);

    // A checksum failure is reported after the load request. Both buttons
    // trigger their sounds and Cross wins when pressed together.
    fs::write(&file, [1, 2, 3]).unwrap();
    let mut retry = open()?;
    advance(&mut retry, 7, 0, &[16])?;
    advance(&mut retry, 1, 0, &[24])?;
    advance(&mut retry, 45, CIRCLE, &[24, 40])?;
    advance(&mut retry, 1, CIRCLE | CROSS, &[24, 40, 27])?;
    assert_eq!(
        retry.events,
        [menu::Event::Sound(22, 0), menu::Event::Sound(21, 0)]
    );
    fs::write(&file, saved.encode()).unwrap();
    advance(&mut retry, 6, 0, &[6])?;
    assert_eq!(retry.save, saved);

    // Continuing without loading must also protect a slot repaired later.
    fs::write(&file, [1, 2, 3]).unwrap();
    let mut skip = open()?;
    advance(&mut skip, 54, CIRCLE, &[24, 40, 27])?;
    skip.tick(&mut ports, &mut || 0)?;
    assert!(skip.at_title());
    assert_eq!(skip.save, Save::default());
    skip.action(Action::Save, 0)?;
    assert_eq!(fs::read(&file).unwrap(), [1, 2, 3]);
    fs::write(&file, saved.encode()).unwrap();
    skip.action(Action::Save, 0)?;
    assert_eq!(skip.storage.load()?, Some(saved));
    fs::remove_dir_all(root).unwrap();
    Ok(())
}
