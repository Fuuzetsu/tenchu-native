//! Offline host controls. These fixtures use sampled packets and no window.
use super::*;
use tenchu_kurenai::input::{SQUARE, START, UP};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_fresh_start_after_host_menu() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
    let root = std::env::temp_dir().join(format!("tenchu-krn-resume-{}", std::process::id()));
    let mut s = Session::with_campaign(
        Campaign::open(disc, Storage::volatile(), Some((0, 0)), true)?,
        Settings::default(),
        Store {
            path: root.join("settings.json"),
        },
        Players::Keyboard,
        None,
        crate::settings::library::Manager::new(root.join("presets.json")),
    );
    for _ in 0..90 {
        s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    }
    let second = Some(Pad {
        left: [127, 0],
        ..Default::default()
    });
    let chord = Some(Pad {
        buttons: START | SQUARE,
        ..Default::default()
    });
    s.read_local([chord, second]);
    s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    assert!(s.campaign.world().unwrap().mission.game.paused);

    // Physical devices are suppressed until release. The new Start and
    // stick deflection arrive before another PS2 PadRead can sample idle.
    s.panel.open = true;
    s.reset_input();
    s.close();
    let start = Some(Pad {
        buttons: START,
        ..Default::default()
    });
    s.read_local([start, second]);
    let [first, other] = &s.pads.ports;
    assert_eq!(first.digital.pressed, START);
    assert_eq!(first.released, SQUARE);
    assert_eq!(first.digital.buffered, START | SQUARE);
    assert_eq!(other.menu_repeat, UP);
    s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    assert!(!s.campaign.world().unwrap().mission.game.paused);

    // Holding either control for one more field creates no extra press.
    s.read_local([start, second]);
    assert_eq!(s.pads.ports[0].digital.pressed, 0);
    assert_eq!(s.pads.ports[1].menu_repeat, 0);
    s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    assert!(!s.campaign.world().unwrap().mission.game.paused);

    // readMpeg has a separate Start edge. Hold it through the decoder
    // lockout, then release and press it again while the host has focus.
    s.campaign.main_menu()?;
    s.campaign.intro();
    for _ in 0..64 {
        s.read_local([start, second]);
        s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    }
    let before = s.campaign.diagnostic();
    assert_eq!(before["movie"], 3);
    assert!(before["frame"].as_u64().is_some_and(|n| n >= 10));
    s.panel.open = true;
    s.reset_input();
    s.close();
    s.read_local([start, second]);
    s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    assert!(s.campaign.diagnostic()["frame"].is_null());
    s.read_local([Some(Pad::default()), second]);
    s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    assert_eq!(s.campaign.diagnostic()["movie"], 1);
    Ok(())
}
