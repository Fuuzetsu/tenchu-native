use super::*;
use crate::netplay::{
    Launch,
    protocol::Configuration,
    relay::{Faults, Relay},
};

fn agree(apps: &[Application], after: i32) {
    let sessions: Vec<_> = apps
        .iter()
        .map(|app| {
            app.multiplayer
                .client
                .as_ref()
                .unwrap()
                .rollback
                .as_ref()
                .unwrap()
        })
        .collect();
    let frame = sessions[0]
        .metrics
        .checksums
        .keys()
        .rev()
        .copied()
        .find(|frame| {
            *frame > after
                && sessions.iter().all(|r| {
                    r.session.confirmed_frame() >= *frame && r.metrics.checksums.contains_key(frame)
                })
        })
        .expect("a shared confirmed checkpoint");
    let expected = sessions[0].metrics.checksums[&frame];
    for session in sessions {
        assert_eq!(
            session.metrics.checksums[&frame], expected,
            "player {} at {frame}",
            session.local
        );
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; real WebSockets, 200 ms RTT, focus/menu neutrality, restart and leader departure"]
fn network_focus_restart_and_departure_keep_the_room_running() {
    let relay = Relay::start(
        "127.0.0.1:0",
        Faults {
            latency_ms: 100,
            jitter_ms: 40,
            loss_percent: 2,
        },
    )
    .unwrap();
    let url = format!("ws://{}", relay.address);
    let configuration = Configuration::default();
    let mut apps: Vec<_> = (0..4).map(|_| application(configuration.options)).collect();
    let previous: Vec<_> = apps
        .iter()
        .map(|app| postcard::to_allocvec(&app.campaign.game).unwrap())
        .collect();
    apps[0].start_multiplayer(Launch {
        relay: url.clone(),
        room: "lifecycle".into(),
        create: Some(configuration),
    });
    let deadline = Instant::now() + Duration::from_secs(120);
    while apps[0]
        .multiplayer
        .client
        .as_ref()
        .unwrap()
        .assignment
        .is_none()
    {
        apps[0].advance_multiplayer();
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
    for app in &mut apps[1..] {
        app.start_multiplayer(Launch {
            relay: url.clone(),
            room: "lifecycle".into(),
            create: None,
        });
    }
    let mut restarted = false;
    let mut left = false;
    let mut new_leader_restarted = false;
    let mut neutral_checked = false;
    loop {
        for (slot, app) in apps.iter_mut().enumerate() {
            if left && slot == 0 {
                continue;
            }
            let frame = app
                .multiplayer
                .client
                .as_ref()
                .and_then(|c| c.rollback.as_ref())
                .map_or(0, |r| r.session.current_frame());
            app.focused = slot != 2 || !(150..450).contains(&frame);
            if slot == 3 && (150..450).contains(&frame) {
                app.set_paused(true);
            } else if slot == 3 && frame >= 450 {
                app.multiplayer.open = false;
            }
            let keys = [
                KeyCode::KeyW,
                KeyCode::KeyD,
                KeyCode::KeyJ,
                KeyCode::Space,
                KeyCode::KeyE,
                KeyCode::KeyC,
            ];
            for (i, key) in keys.into_iter().enumerate() {
                app.controls.key(
                    key,
                    frame < 900 && (frame / 20 + slot as i32) % 9 == i as i32,
                );
            }
            app.advance_multiplayer();
            assert!(
                app.multiplayer.client.is_some(),
                "player {slot}: {}",
                app.multiplayer.status()
            );
            assert!(!app.is_suspended());
        }
        let frame = apps[1]
            .multiplayer
            .client
            .as_ref()
            .unwrap()
            .rollback
            .as_ref()
            .map_or(0, |r| r.session.current_frame());
        if frame > 250 && !neutral_checked {
            for app in &apps[2..] {
                assert_eq!(app.campaign.game.player().pad.held, 0);
            }
            neutral_checked = true;
        }
        if frame > 450 && !restarted {
            agree(&apps, 300);
            apps[0].multiplayer_action(super::super::multiplayer::Event::Restart);
            restarted = true;
        }
        if frame > 650 && !left {
            agree(&apps, 500);
            assert!(
                apps.iter().all(|app| app.campaign.game.tick < 250),
                "shared restart resets every world"
            );
            apps[0].multiplayer_action(super::super::multiplayer::Event::Leave);
            assert_eq!(
                postcard::to_allocvec(&apps[0].campaign.game).unwrap(),
                previous[0]
            );
            left = true;
        }
        if frame > 800 && !new_leader_restarted {
            let leader = apps[1..]
                .iter_mut()
                .min_by_key(|app| {
                    app.multiplayer
                        .client
                        .as_ref()
                        .unwrap()
                        .assignment
                        .unwrap()
                        .0
                })
                .unwrap();
            leader.multiplayer_action(super::super::multiplayer::Event::Restart);
            new_leader_restarted = true;
        }
        if frame > 1100 {
            agree(&apps[1..], 1000);
            for app in &apps[1..] {
                let session = app
                    .multiplayer
                    .client
                    .as_ref()
                    .unwrap()
                    .rollback
                    .as_ref()
                    .unwrap();
                assert_eq!(session.disconnected, [0]);
                assert!(
                    app.campaign.game.tick < 350,
                    "remaining leader can restart: player {}, game tick {} at network frame {}",
                    session.local,
                    app.campaign.game.tick,
                    session.session.current_frame()
                );
                println!("{}", app.multiplayer.status());
            }
            break;
        }
        assert!(Instant::now() < deadline, "room did not advance");
        std::thread::sleep(Duration::from_millis(1));
    }
    for (slot, app) in apps.iter_mut().enumerate().skip(1) {
        app.multiplayer_action(super::super::multiplayer::Event::Leave);
        assert_eq!(
            postcard::to_allocvec(&app.campaign.game).unwrap(),
            previous[slot]
        );
    }
}
