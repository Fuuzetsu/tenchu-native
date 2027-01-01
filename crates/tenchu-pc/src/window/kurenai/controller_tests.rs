//! Offline host controls. These fixtures use sampled packets and no window.
use super::*;
use tenchu_kurenai::input::{SQUARE, START, UP};

fn session(label: &str, episode: u8) -> Result<Session> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
    let root = std::env::temp_dir().join(format!("tenchu-krn-{label}-{}", std::process::id()));
    Ok(Session::with_campaign(
        Campaign::open(disc, Storage::volatile(), Some((episode, 0)), true)?,
        Settings::default(),
        Store {
            path: root.join("settings.json"),
        },
        Players::Keyboard,
        None,
        crate::settings::library::Manager::new(root.join("presets.json")),
    ))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_fresh_start_after_host_menu() -> Result<()> {
    let mut s = session("resume", 0)?;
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

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_offline_playback_rate() -> Result<()> {
    let mut s = session("speed", 0)?;
    s.sync_practice(false);
    for _ in 0..90 {
        s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    }
    s.debug.speed = 50;
    s.settings.cutscene_speed = 4;
    assert_eq!(s.speed(), 50);
    s.campaign.world_mut().unwrap().mission.in_cutscene = true;
    assert_eq!(s.speed(), 200);
    s.debug.speed = 0;
    assert_eq!(s.speed(), 0);
    s.debug.speed = 50;
    s.campaign.main_menu()?;
    assert_eq!(s.speed(), 100);
    s.campaign.intro();
    assert_eq!(s.speed(), 200);
    s.debug.speed = 25;
    assert_eq!(s.speed(), 100);
    s.last -= Duration::from_secs(1);
    s.advance()?;
    assert_eq!(s.clock.ticks(), 15);

    s.debug.speed = 50;
    s.key(KeyCode::Backspace, true);
    assert_eq!(s.speed(), 0);
    s.key(KeyCode::F4, true);
    s.advance()?;
    assert_eq!(s.clock.ticks(), 16);
    s.advance()?;
    assert_eq!(s.clock.ticks(), 16);
    s.key(KeyCode::Backspace, false);
    assert_eq!(s.speed(), 200);
    s.settings.cutscene_speed = 0;
    s.key(KeyCode::F3, true);
    s.advance()?;
    assert!(s.clock.ticks() > 16);
    assert_eq!(s.clock.interpolation_at_rate(60), 0.);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_offline_speed_stops_at_the_pause_menu() -> Result<()> {
    let mut s = session("pause-rate", 0)?;
    s.sync_practice(false);
    for _ in 0..90 {
        s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    }
    let before = s.campaign.world().unwrap().mission.total_count;
    s.debug.speed = 0;
    s.key(KeyCode::KeyP, true);
    s.advance()?;
    assert!(s.campaign.world().unwrap().mission.game.paused);
    assert_eq!(s.clock.ticks(), 1);
    let report = crate::diagnostics::decode(&s.report()?)?;
    let input = &report["recent_inputs"]["inputs"][0];
    assert_eq!(input["tick_before"], before);
    assert_eq!(input["pads"][0]["pressed"], START);
    assert!(input["pads"][1].is_null());
    assert!(report["game"]["players"][1]["action"].is_number());
    assert_eq!(s.speed(), 100);
    s.key(KeyCode::KeyP, false);
    s.last -= Duration::from_secs(1);
    s.advance()?;
    assert_eq!(s.clock.ticks(), 16);
    s.key(KeyCode::KeyP, true);
    s.last -= Duration::from_secs(1);
    s.advance()?;
    assert_eq!(s.speed(), 0);
    assert_eq!(s.clock.ticks(), 17);
    assert_eq!(s.clock.interpolation_at_rate(60), 0.);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_offline_speed_keeps_game_prompts_at_normal_rate() -> Result<()> {
    use tenchu_kurenai::{game::Screen, results::RoundStatus};
    let mut story = session("continue-rate", 0)?;
    story.debug.speed = 25;
    for prompt in [Screen::Continue, Screen::GameOver] {
        story.campaign.world_mut().unwrap().mission.game.screen = prompt;
        assert_eq!(story.speed(), 100);
    }
    let mut training = session("training-rate", 32)?;
    training.debug.speed = 400;
    for _ in 0..90 {
        training
            .campaign
            .tick(&mut training.pads.ports, &mut || 7)?;
    }
    assert_eq!(training.speed(), 100);
    let mut survival = session("survival-rate", 34)?;
    survival.debug.speed = 0;
    for _ in 0..180 {
        survival
            .campaign
            .tick(&mut survival.pads.ports, &mut || 7)?;
    }
    assert_eq!(survival.speed(), 0);
    for status in [
        RoundStatus::Clear,
        RoundStatus::Defeated,
        RoundStatus::Timeout,
    ] {
        survival
            .campaign
            .world_mut()
            .unwrap()
            .round
            .as_mut()
            .unwrap()
            .status = status;
        assert_eq!(survival.speed(), 100);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_menu_buttons_work_in_pause_and_preserve_jump() -> Result<()> {
    use crate::settings::MenuButtons;
    use tenchu_kurenai::input::{CIRCLE, CROSS, TRIANGLE};
    let mut s = session("face-buttons", 0)?;
    let step = |s: &mut Session, buttons| -> Result<()> {
        s.read_local([
            Some(Pad {
                buttons,
                ..Default::default()
            }),
            Some(Pad::default()),
        ]);
        s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
        Ok(())
    };
    for _ in 0..90 {
        step(&mut s, 0)?;
    }
    for (layout, confirm, back, extra) in [
        (MenuButtons::CrossCircle, CROSS, CIRCLE, TRIANGLE),
        (MenuButtons::CrossTriangle, CROSS, TRIANGLE, CIRCLE),
        (MenuButtons::CircleCross, CIRCLE, CROSS, TRIANGLE),
    ] {
        s.settings.set_menu_buttons(layout);
        step(&mut s, START)?;
        assert!(s.campaign.world().unwrap().mission.game.paused);
        step(&mut s, 0)?;
        step(&mut s, back)?;
        assert_eq!(s.pads.ports[0].digital.pressed, CROSS);
        step(&mut s, extra)?;
        assert_eq!(s.pads.ports[0].digital.pressed, TRIANGLE);
        step(&mut s, confirm)?;
        assert_eq!(s.pads.ports[0].digital.pressed, CIRCLE);
        for _ in 0..4 {
            step(&mut s, confirm)?;
            assert_eq!(s.pads.ports[0].digital.pressed, 0);
        }
        assert!(!s.campaign.world().unwrap().mission.game.paused);
        step(&mut s, 0)?;
        let raw = Some(Pad {
            buttons: CROSS,
            ..Default::default()
        });
        assert_eq!(s.read_local([raw, raw]), [raw, raw]);
        step(&mut s, 0)?;
    }
    Ok(())
}

#[test]
fn kurenai_menu_prompts_resolve_before_keyboard_labels() {
    use crate::settings::MenuButtons;
    let buttons = MenuButtons::CrossTriangle;
    assert_eq!(buttons.kurenai_prompt("Circle  Select"), "Cross  Select");
    assert_eq!(
        buttons.kurenai_prompt("Start or Cross  Lobby"),
        "Start or Triangle  Lobby"
    );
    assert_eq!(
        buttons.kurenai_prompt("Triangle  Missions"),
        "Circle  Missions"
    );
    assert_eq!(
        buttons.kurenai_prompt("Circle  Circle action"),
        "Cross  Circle action"
    );
}
