use super::*;
use std::{
    thread,
    time::{Duration, Instant},
};
use tenchu_core::input;

fn input(slot: usize, frame: i32) -> rollback::Input {
    rollback::Input {
        buttons: if frame < 180 {
            match (frame / 15 + slot as i32) % 4 {
                0 => input::UP,
                1 => input::RIGHT,
                2 => input::R1 | input::UP,
                _ => 0,
            }
        } else {
            0
        },
        ..Default::default()
    }
}

#[test]
fn wire_rejects_invalid_rooms_settings_and_trailing_data() {
    assert!(!protocol::valid_room("../secret"));
    assert!(!protocol::valid_room("ab"));
    assert!(protocol::valid_room("ninja-four_8"));
    let configuration = Configuration {
        players: 0,
        ..Default::default()
    };
    assert!(configuration.validate().is_err());
    let mut bytes = protocol::encode(&ClientMessage::Ready {
        epoch: 1,
        checksum: [3; 32],
    })
    .unwrap();
    bytes.push(0);
    assert!(protocol::decode::<ClientMessage>(&bytes).is_err());
    let command = rollback::Input {
        camera: Some([i32::MAX; 6]),
        ..Default::default()
    };
    assert!(command.command().is_err());
}

#[test]
fn departure_during_initial_sync_does_not_rollback_an_unsimulated_frame() {
    struct Socket;
    impl ggrs::NonBlockingSocket<u16> for Socket {
        fn send_to(&mut self, _: &ggrs::Message, _: &u16) {}
        fn receive_all_messages(&mut self) -> Vec<(u16, ggrs::Message)> {
            Vec::new()
        }
    }
    let mut session = ggrs::SessionBuilder::<rollback::Config>::new()
        .with_num_players(2)
        .unwrap()
        .add_player(ggrs::PlayerType::Local, 0)
        .unwrap()
        .add_player(ggrs::PlayerType::Remote(1), 1)
        .unwrap()
        .start_p2p_session(Socket)
        .unwrap();
    session.disconnect_player(1).unwrap();
    session
        .add_local_input(0, rollback::Input::default())
        .unwrap();
    let requests = session.advance_frame().unwrap();
    assert_eq!(session.current_frame(), 1);
    assert!(
        !requests
            .iter()
            .any(|r| matches!(r, ggrs::GgrsRequest::LoadGameState { .. }))
    );
    assert!(
        requests
            .iter()
            .any(|r| matches!(r, ggrs::GgrsRequest::AdvanceFrame { inputs }
        if inputs[1].1 == ggrs::InputStatus::Disconnected))
    );
}

fn exercise(players: u16, faults: relay::Faults) {
    exercise_room(players, faults, None);
}

#[test]
#[ignore = "requires Gaisen, Japanese T2 and Xbox resource discs"]
fn mixed_sources_rollback_matches_local_replay() {
    use crate::randomizer::{Document, Origin::*, Run, Sources};
    let mut doc = Document {
        sources: Sources {
            stages: Some([T2, T3].into()),
            enemies: Some([T3].into()),
            items: Some([T1, T2].into()),
        },
        ..Default::default()
    };
    doc.rules.mission = 209;
    exercise_room(2, relay::Faults::default(), Some(Run::new(doc)));
}

fn exercise_room(players: u16, faults: relay::Faults, run: Option<crate::randomizer::Run>) {
    let source = std::env::var_os("TENCHU_DISC").expect("Set TENCHU_DISC");
    let assets = GameAssets::open(crate::source::open_disc(source.as_ref()).unwrap()).unwrap();
    let relay = relay::Relay::start("127.0.0.1:0", faults).unwrap();
    let url = format!("ws://{}", relay.address);
    let configuration = Configuration {
        players,
        randomizer: run.map(Into::into),
        ..Configuration::default()
    };
    let mut host = Client::connect_for(
        protocol::Title::Gaisen,
        &url,
        "fixture".into(),
        "Host".into(),
        Some(configuration.clone()),
        || {},
    )
    .unwrap();
    let mut host_game = configuration.options.load(&assets).unwrap();
    let deadline = Instant::now() + Duration::from_secs(180);
    while host.lobby.is_none() {
        host.poll(&assets, &mut host_game).unwrap();
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    let mut clients = vec![(host, host_game)];
    for _ in 1..players {
        clients.push((
            Client::connect_for(
                protocol::Title::Gaisen,
                &url,
                "fixture".into(),
                "Guest".into(),
                None,
                || {},
            )
            .unwrap(),
            configuration.options.load(&assets).unwrap(),
        ));
    }
    let mut launched = false;
    while clients.iter().any(|(c, _)| {
        c.rollback
            .as_ref()
            .is_none_or(|r| r.session.confirmed_frame() <= 240 || r.session.current_frame() <= 240)
    }) {
        if !launched && clients[0].0.waiting.0 == players {
            clients[0].0.launch(None).unwrap();
            launched = true;
        }
        for (client, game) in &mut clients {
            client.poll(&assets, game).unwrap();
            if let Some(rollback) = &mut client.rollback {
                for _ in 0..4 {
                    if !rollback.due().unwrap() {
                        break;
                    }
                    let controls = input(rollback.local, rollback.session.current_frame());
                    rollback.advance(game, controls).unwrap();
                }
            }
        }
        assert!(Instant::now() < deadline, "network fixture timed out");
        thread::sleep(Duration::from_millis(1));
    }
    let mut reference = configuration.load(&assets).unwrap();
    if let Some(run) = &configuration.randomizer {
        for (client, _) in &clients {
            let plan = client.plan.as_ref().unwrap();
            assert_eq!(plan.mission, run.document.rules.mission);
            assert_eq!(
                reference
                    .roster
                    .get(reference.player_actor(1).unwrap())
                    .health as u16,
                plan.health.unwrap()
            );
        }
    }
    for frame in 0..240 {
        let commands = (0..players)
            .map(|slot| {
                if frame < i32::from(configuration.delay) {
                    rollback::Input::default()
                } else {
                    input(usize::from(slot), frame - i32::from(configuration.delay))
                }
                .command()
                .unwrap()
            })
            .collect::<Vec<_>>();
        reference.step_coop(&commands).unwrap();
    }
    let snapshot =
        rollback::capture(&mut reference, &mut crate::rewind::Recorder::default()).unwrap();
    let hash = rollback::fingerprint(&snapshot).unwrap();
    let expected = u128::from_le_bytes(hash[..16].try_into().unwrap());
    for (client, _) in &clients {
        let session = client.rollback.as_ref().unwrap();
        assert_eq!(
            session.metrics.checksums.get(&240),
            Some(&expected),
            "player {} disagrees with offline replay",
            session.local
        );
        println!(
            "players={players} latency={} jitter={} loss={} slot={} metrics={}",
            faults.latency_ms,
            faults.jitter_ms,
            faults.loss_percent,
            session.local,
            serde_json::to_string(&session.metrics).unwrap()
        );
    }
    if faults.latency_ms > 0 {
        assert!(
            clients
                .iter()
                .any(|(c, _)| c.rollback.as_ref().unwrap().metrics.rollbacks > 0)
        );
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; real loopback WebSockets and four deterministic games"]
fn four_clients_over_loopback_match_offline_replay() {
    exercise(4, relay::Faults::default());
}

#[test]
#[ignore = "requires TENCHU_DISC; 200 ms RTT with application packet jitter and loss"]
fn four_clients_at_200ms_with_jitter_and_loss() {
    exercise(
        4,
        relay::Faults {
            latency_ms: 100,
            jitter_ms: 40,
            loss_percent: 2,
        },
    );
}

#[test]
#[ignore = "requires TENCHU_DISC; eight clients, 200 ms RTT, jitter and loss"]
fn eight_clients_at_200ms_with_jitter_and_loss() {
    exercise(
        8,
        relay::Faults {
            latency_ms: 100,
            jitter_ms: 40,
            loss_percent: 2,
        },
    );
}

pub(crate) fn pair(
    title: protocol::Title,
    config: Configuration,
    faults: relay::Faults,
) -> Result<(relay::Relay, [Client; 2])> {
    let (relay, clients) = group(title, config, faults)?;
    let clients = clients.try_into().map_err(|_| "Expected two clients")?;
    Ok((relay, clients))
}

pub(crate) fn group(
    title: protocol::Title,
    config: Configuration,
    faults: relay::Faults,
) -> Result<(relay::Relay, Vec<Client>)> {
    let count = usize::from(config.players);
    let relay = relay::Relay::start("127.0.0.1:0", faults)?;
    let url = format!("ws://{}", relay.address);
    let connect = |name: String, create| {
        Client::connect_for(title, &url, "source-tasks".into(), name, create, || {})
    };
    let mut host = connect("Host".into(), Some(config))?;
    let deadline = Instant::now() + Duration::from_secs(15);
    while host.lobby.is_none() {
        host.poll_pair::<()>(|_, _| unreachable!())?;
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    let mut clients = vec![host];
    for slot in 1..count {
        clients.push(connect(format!("Guest {slot}"), None)?);
        while clients.iter().any(|c| usize::from(c.waiting.0) != slot + 1) {
            for client in &mut clients {
                client.poll_pair::<()>(|_, _| unreachable!())?;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        }
    }
    clients[1].chat("Ready".into())?;
    Ok((relay, clients))
}

#[test]
fn paired_clients_detect_different_states_during_play() -> Result<()> {
    let (_relay, mut clients) = pair(
        protocol::Title::Tenchu2,
        Configuration {
            players: 2,
            delay: 0,
            ..Default::default()
        },
        Default::default(),
    )?;
    clients[0].launch(None)?;
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut frames = [0; 2];
    loop {
        for (slot, client) in clients.iter_mut().enumerate() {
            client.poll_pair(|_, _| Ok(((), [1; 32])))?;
            if let Some(pair) = &mut client.pair {
                let digest = if frames[slot] == 30 { slot as u8 } else { 0 };
                match pair.advance(Default::default(), || Ok([digest; 32])) {
                    Ok(Some(_)) => frames[slot] += 1,
                    Ok(None) => (),
                    Err(message) => {
                        assert!(message.contains("states differ"), "{message}");
                        assert_eq!(frames[slot], 30);
                        assert!(client.history.iter().any(|e| e.text == "Ready"));
                        return Ok(());
                    }
                }
            }
        }
        assert!(Instant::now() < deadline, "{frames:?}");
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn mixed_sources_room_preserves_rules_and_advances_only_the_roll() -> Result<()> {
    use crate::randomizer::{Document, Origin::*, Run, Source, Sources, Stages};
    for (title, source) in [
        (protocol::Title::Gaisen, Source::Gaisen),
        (protocol::Title::Tenchu2, Source::Tenchu2),
    ] {
        let mut doc = Document::for_source(source);
        doc.sources = Sources {
            stages: Some([T2, T3].into()),
            enemies: Some([T1, T2, T3].into()),
            items: Some([T1].into()),
        };
        doc.rules.stages = Stages::Tour;
        let run = Run::new(doc);
        let host = Configuration {
            players: 2,
            randomizer: Some(run.clone().into()),
            ..Default::default()
        };
        title.validate(&host)?;
        assert!(protocol::Title::Darkness.validate(&host).is_err());
        assert_eq!(
            protocol::Title::Tenchu2.validate(&host).is_ok(),
            title == protocol::Title::Tenchu2
        );
        let guest: Configuration = protocol::decode(&protocol::encode(&host)?)?;
        assert_eq!(guest, host);
        let next = guest.next_mission()?.unwrap();
        assert_eq!(next.randomizer.as_deref(), Some(&run.next()?));
        assert_eq!(guest.randomizer.as_deref(), Some(&run));
        assert_eq!(next.options, host.options);
    }
    Ok(())
}
