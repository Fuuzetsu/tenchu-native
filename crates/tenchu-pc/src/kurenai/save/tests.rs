use super::*;
use std::fs;
use tenchu_kurenai::save::{CARD_FILE, CARD_SIZE};

#[test]
fn clock_bytes_and_campaign_summary() {
    let when = chrono::NaiveDate::from_ymd_opt(2026, 12, 29)
        .unwrap()
        .and_hms_opt(23, 58, 41)
        .unwrap();
    assert_eq!(clock(when), [0, 0x41, 0x58, 0x23, 0, 0x29, 0x12, 0x26]);
    let mut save = Save::default();
    save.game.characters[0].unlocks = 0x109;
    save.game.missions[4].available = 1;
    save.game.missions[4].rank[0][1] = [3, 4, 4];
    let lines = summary(&save.encode()).unwrap();
    assert_eq!(lines[0], "1 / 18 episodes cleared");
    assert!(lines[1].contains("3 / 13 abilities · Top rank in 1 / 18"));
    assert!(lines[2].contains("0 / 13 abilities · Top rank in 0 / 18"));
}

#[test]
fn bound_slots_round_trip_and_protect_unreadable_campaigns() {
    let root = std::env::temp_dir().join(format!(
        "tenchu-kurenai-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let path = root.join(CARD_FILE);
    let main = Storage::at(path.clone());
    assert!(main.load().unwrap().is_none());
    let mut save = Save::default();
    save.game.characters[0].stock[31] = 1;
    main.write(&mut save).unwrap();
    assert_ne!(save.game.time, Save::default().game.time);
    let bytes = fs::read(&path).unwrap();
    assert_eq!(bytes.len(), CARD_SIZE);
    let mut catalog = Catalog::load(path.clone()).unwrap();
    let copy = catalog.create("Rin", Some(0)).unwrap();
    catalog.select(copy).unwrap();
    let second = Storage::at(Catalog::active_path(path.clone()).unwrap());
    assert_eq!(second.load().unwrap().unwrap(), save);
    save.game.characters[0].stock[31] = 0;
    second.write(&mut save).unwrap();
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(second.load().unwrap().unwrap(), save);
    fs::write(&path, b"damaged").unwrap();
    let mut fresh = Save::default();
    assert!(main.load().is_err());
    assert!(main.write(&mut fresh).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"damaged");
    assert_eq!(fresh, Save::default());
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_save_defaults() {
    use tenchu_assets::ReadAt;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = crate::source::open_disc(path.as_ref()).unwrap();
    let entry = disc.find("SLPS_253.84").unwrap();
    let template = disc
        .file(&entry)
        .read(0x2c0180 - 0x100000 + 128, CARD_SIZE)
        .unwrap();
    let mut bytes = Save::default().encode();
    bytes[CARD_SIZE - 2..].fill(0);
    assert_eq!(bytes, template);
}

fn disc() -> tenchu_kurenai::Assets<impl tenchu_assets::ReadAt> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    tenchu_kurenai::Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_progress_and_extras() {
    use tenchu_assets::kurenai::player::Hero;
    let t = disc().save_tables().unwrap();
    let mut p = Save::default().game;
    assert_eq!(p.completion(&t), (0, 0));
    p.bosses[7].status = 0;
    p.characters[0].points = 999;
    p.characters[1].points = 550;
    assert!(p.check_gallery(&t));
    assert_eq!(&p.gallery[5..9], &[-1, 0, 0, -1]);
    assert!(p.gallery[11..19].iter().all(|&v| v == 0));
    assert!(!p.select_costume(Hero::Rin, 2));
    p.characters[1].points = 551;
    p.check_gallery(&t);
    assert!(p.select_costume(Hero::Rin, 2));
    assert_eq!(p.costumes(), [0, 3]);
    assert!(p.view_gallery(6));
    p.narration(7);
    assert_eq!(p.view_movie(&t, 6), Some(28));
    p.narration(8);
    assert_eq!(p.movies[6], 1);
    assert_eq!(p.view_movie(&t, 31), None);
    for m in &mut p.missions {
        m.available = 1;
        m.rank = [[[0; 3]; 3]; 2];
    }
    assert_eq!(p.max_layout(7), 2);
    p.missions[17].rank[1][2] = [-1; 3];
    p.check_gallery(&t);
    assert_eq!(p.movies[31], -1);
    p.missions[17].rank[1][2] = [1; 3];
    for c in &mut p.characters {
        c.points = 800;
        c.stock.fill(0);
        c.unlocks = 0x1fff;
    }
    p.survival[1..].iter_mut().for_each(|s| s.status = 1);
    assert_eq!(p.completion(&t), (1000, 1000));
    assert_eq!(p.view_movie(&t, 31), Some(56));
    assert_eq!(p.gallery[6], 1);
    p.characters[0].stock[80] = -1;
    assert_eq!(p.completion(&t), (1000, 997));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_loadout_world() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{mission::Mission, save::CarryError};
    let assets = disc();
    let items = &assets.save_tables().unwrap().item_menu;
    let mut save = Save::default();
    save.game.characters[1].unlocks = 1 << 11;
    save.game.characters[1].stock[35] = 2;
    save.game.cutscenes[9] = 1;
    let mut chosen = save.loadout(Hero::Rin);
    assert_eq!(chosen.take(items, 10034), Err(CarryError::Unavailable));
    chosen.take(items, 10035).unwrap();
    assert_eq!(chosen.take(items, 10035), Err(CarryError::ItemLimit));
    chosen.take(items, 10001).unwrap();
    for _ in 0..5 {
        chosen.take(items, 10008).unwrap();
    }
    assert_eq!(chosen.take(items, 10003), Err(CarryError::Capacity));
    assert!(chosen.put_back(10001));
    assert_eq!(chosen.chosen[2].item, 10008);
    assert_eq!(chosen.rack.get(10008), Some(1));
    assert_eq!(chosen.take(items, 10008), Err(CarryError::ItemLimit));
    let world = chosen
        .load_world(&assets, 0, Mission::new(0, 1), &save)
        .unwrap();
    assert_eq!(world.player.actor.inventory.count(10035), 0);
    assert_eq!(world.player.actor.inventory.count(10008), 5);
    assert_eq!(world.player.actor.abilities, 0x40);
    assert_ne!(world.player.actor.status & 1, 0);
    assert!(!world.mission.score.no_items);
    assert_eq!(world.mission.cutscene_unlock[9], 1);
    assert_eq!(save.loadout(Hero::Rin).rack.get(10008), Some(6));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_item_choice_uses_buffered_diagonals_and_a_copy_of_stock() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        input::{CIRCLE, CROSS, DOWN, LEFT, Pad, Port, START, UP},
        random::Random,
        save::{ItemChoice, ItemSelect},
    };
    let t = disc().save_tables().unwrap();
    let mut rng = Random::default();
    let mut calls = 0;
    let mut port = Port::default();
    let save = Save::default();
    let mut screen = ItemSelect::new(save.loadout(Hero::Ayame));
    let mut flags = 0;
    let mut tick = |ui: &mut ItemSelect, buttons, flags: &mut u32| {
        port.update(Pad {
            buttons,
            ..Default::default()
        });
        ui.tick(&t.item_menu, &port, flags, &mut rng, &mut || {
            calls += 1;
            7
        })
        .unwrap()
    };
    for _ in 0..7 {
        tick(&mut screen, 0, &mut flags);
    }
    assert!(screen.active());
    assert_eq!((screen.cursor, screen.item, screen.stock[31]), (31, 1, 2));
    tick(&mut screen, CIRCLE, &mut flags);
    assert_eq!(screen.loadout.remaining, 6);
    assert_eq!(screen.stock[31], 1);
    tick(&mut screen, CROSS, &mut flags);
    assert_eq!(screen.loadout.remaining, 7);
    assert_eq!(screen.stock[31], 2);
    tick(&mut screen, UP, &mut flags);
    for _ in 0..3 {
        tick(&mut screen, 0, &mut flags);
    }
    assert_eq!(screen.cursor, 31);
    tick(&mut screen, 0, &mut flags);
    assert_eq!((screen.cursor, screen.item), (32, 4));
    tick(&mut screen, LEFT | DOWN, &mut flags);
    for _ in 0..4 {
        tick(&mut screen, 0, &mut flags);
    }
    assert_eq!((screen.cursor, screen.item), (31, 1));
    flags = 0xe0;
    tick(&mut screen, CIRCLE, &mut flags);
    assert_eq!(flags, 0x80);
    assert_eq!(screen.loadout.remaining, 0x7ff8);
    assert_eq!(screen.loadout.rack.get(10001), Some(11));
    assert_eq!(screen.loadout.rack.get(10009), Some(10));
    assert_eq!(save.game.characters[0].stock[9], -1);
    tick(&mut screen, START, &mut flags);
    for _ in 0..63 {
        assert_eq!(tick(&mut screen, 0, &mut flags), None);
    }
    assert_eq!(tick(&mut screen, 0, &mut flags), Some(ItemChoice::Play));
    assert!(calls >= 48 + 2 * 76);
}
