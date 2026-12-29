use super::super::{Disc, Players, Storage, Store};
use super::*;
use crate::netplay::{protocol::Phase, relay::Faults, tests::pair};
use std::{thread, time::Instant};

fn session(episode: u8, players: Players) -> Result<Session> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
    let campaign = Campaign::open(disc, Storage::volatile(), Some((episode, 0)), false)?;
    let root = std::env::temp_dir().join(format!(
        "tenchu-kurenai-test-{}-{episode}",
        std::process::id()
    ));
    Ok(Session::with_campaign(
        campaign,
        Settings::default(),
        Store {
            path: root.join("settings.json"),
        },
        players,
        None,
        crate::settings::library::Manager::new(root.join("presets.json")),
    ))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_network_sessions_agree_and_restore_offline_campaigns() -> Result<()> {
    let mut games = [session(3, Players::Keyboard)?, session(7, Players::Solo)?];
    games[0].paused = true;
    games[1].settings.retro = !games[0].settings.retro;
    let offline = games
        .each_ref()
        .map(|s| checksum(&s.campaign, &s.pads).unwrap());
    let config = Configuration {
        players: 2,
        delay: 4,
        options: crate::session::Options {
            mission: 1,
            layout: 2,
            difficulty: Difficulty::Hard,
            ..Default::default()
        },
        ..Default::default()
    };
    let (_relay, clients) = pair(
        Title::Kurenai,
        config,
        Faults {
            latency_ms: 2,
            jitter_ms: 1,
            loss_percent: 2,
        },
    )?;
    for (s, client) in games.iter_mut().zip(clients) {
        s.open_room();
        assert_eq!(s.multiplayer.missions.len(), 18);
        s.multiplayer.client = Some(client);
    }
    for (round, target) in [155, 35].into_iter().enumerate() {
        let epoch = games[0]
            .multiplayer
            .client
            .as_ref()
            .unwrap()
            .lobby
            .as_ref()
            .unwrap()
            .epoch;
        games[0].room_action(Event::Retry);
        let deadline = Instant::now() + Duration::from_secs(35);
        loop {
            let mut ready = true;
            for (slot, s) in games.iter_mut().enumerate() {
                let started = s
                    .multiplayer
                    .client
                    .as_ref()
                    .unwrap()
                    .lobby
                    .as_ref()
                    .is_some_and(|l| l.epoch != epoch && l.phase == Phase::Playing);
                let due = !started || s.network.stream.frame() < target;
                let elapsed = if due {
                    Duration::from_nanos(16_666_667)
                } else {
                    Duration::ZERO
                };
                s.network_tick(elapsed)?;
                if !started || s.network.stream.frame() < target {
                    ready = false;
                } else {
                    assert_eq!(s.network.stream.frame(), target);
                    assert_eq!(s.network_view(), Some(slot));
                    assert!(s.campaign.world().unwrap().partner.is_some());
                    let request = s.campaign.quick_request();
                    assert_eq!(
                        (request.episode, request.difficulty, request.layout),
                        (0, 2, 1)
                    );
                }
            }
            if ready {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "room failed to reach tick {target} on launch {round}"
            );
            thread::sleep(Duration::from_millis(1));
        }
        let states = games
            .each_ref()
            .map(|s| checksum(&s.campaign, &s.pads).unwrap());
        assert_eq!(states[0], states[1]);
    }
    games[1].room_action(Event::Lobby);
    let deadline = Instant::now() + Duration::from_secs(15);
    while games.iter().any(|s| s.network.offline.is_some()) {
        for s in &mut games {
            s.network_tick(Duration::ZERO)?;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    for (s, expected) in games.iter_mut().zip(offline) {
        assert!(s.multiplayer.open);
        assert_eq!(s.network_view(), None);
        assert_eq!(checksum(&s.campaign, &s.pads)?, expected);
        s.room_action(Event::Leave);
        s.room_action(Event::Close);
        assert!(!s.multiplayer.active());
    }
    assert!(games[0].paused && games[0].controls.keyboard_first());
    assert!(!games[1].paused && !games[1].controls.keyboard_first());
    Ok(())
}
