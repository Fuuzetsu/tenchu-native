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
