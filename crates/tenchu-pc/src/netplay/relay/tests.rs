use super::*;
use protocol::Phase;
use std::sync::mpsc::Receiver;

fn join_request(create: bool, name: &str) -> ClientMessage {
    ClientMessage::Join {
        version: protocol::VERSION,
        title: protocol::Title::Gaisen,
        build: "test".into(),
        room: "group".into(),
        name: name.into(),
        create: create.then_some(Configuration {
            players: 8,
            ..Default::default()
        }),
    }
}

fn join(hub: &mut Hub, create: bool, name: &str) -> (usize, Receiver<ServerMessage>) {
    let (tx, rx) = mpsc::sync_channel(256);
    let (_, id, _) = hub.join(join_request(create, name), tx).unwrap();
    (id, rx)
}

#[test]
fn accepted_peer_waits_for_the_first_room_request() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let (stream, _) = listener.accept().unwrap();
    // Reproduce Winsock's inherited mode on platforms that clear it.
    stream.set_nonblocking(true).unwrap();
    let peer = thread::spawn(move || {
        connection(
            stream,
            Arc::default(),
            Arc::default(),
            Faults::default(),
            true,
        )
    });
    let (mut socket, _) = tungstenite::client("ws://localhost/", client).unwrap();
    // The game sends Join on the next poll after the WebSocket opens.
    thread::sleep(Duration::from_millis(20));
    let bytes = protocol::encode(&join_request(true, "Host")).unwrap();
    socket.send(Message::Binary(bytes)).unwrap();
    let reply = socket.read().unwrap().into_data();
    assert!(matches!(
        protocol::decode::<ServerMessage>(&reply).unwrap(),
        ServerMessage::Welcome { id: 0, .. }
    ));
    socket.close(None).unwrap();
    peer.join().unwrap().unwrap();
}

fn epoch(hub: &Hub) -> u32 {
    hub.rooms["group"].epoch
}
fn launch(hub: &mut Hub, id: usize) {
    hub.message(
        "group",
        id,
        ClientMessage::Launch {
            epoch: epoch(hub),
            configuration: None,
        },
    )
    .unwrap();
}
fn ready(hub: &mut Hub, id: usize, checksum: u8) {
    hub.message(
        "group",
        id,
        ClientMessage::Ready {
            epoch: epoch(hub),
            checksum: [checksum; 32],
        },
    )
    .unwrap();
}

#[test]
fn chat_and_membership_log_keep_order_names_and_bounded_history_across_rejoins() {
    let mut hub = Hub::default();
    let (a, rx_a) = join(&mut hub, true, "A");
    let (b, rx_b) = join(&mut hub, false, "B");
    hub.message("group", b, ClientMessage::Chat("Hello 忍者".into()))
        .unwrap();
    hub.message("group", b, ClientMessage::Rename("Ayame".into()))
        .unwrap();
    hub.message("group", b, ClientMessage::Chat("Ready".into()))
        .unwrap();
    let logs = rx_a
        .try_iter()
        .filter_map(|m| match m {
            ServerMessage::Log(e) => Some(e),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        logs.iter().map(|e| e.sequence).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5]
    );
    assert!(logs.iter().all(|e| e.utc_ms > 1_700_000_000_000));
    assert_eq!(logs[2].name.as_deref(), Some("B"));
    assert_eq!(logs[2].text, "Hello 忍者");
    assert_eq!(logs[4].name.as_deref(), Some("Ayame"));
    assert!(
        hub.message("group", a, ClientMessage::Chat("\n".into()))
            .is_err()
    );
    assert!(
        hub.message(
            "group",
            a,
            ClientMessage::Chat("x".repeat(protocol::CHAT_LIMIT + 1))
        )
        .is_err()
    );
    hub.leave("group", b);
    assert_eq!(
        hub.rooms["group"].history.back().unwrap().text,
        "Ayame left the room"
    );
    drop(rx_b);
    for i in 0..60 {
        hub.message("group", a, ClientMessage::Chat(format!("Message {i}")))
            .unwrap();
        rx_a.try_iter().for_each(drop);
    }
    let (_, rx_c) = join(&mut hub, false, "C");
    let ServerMessage::Welcome { history, .. } = rx_c.recv().unwrap() else {
        panic!("expected welcome")
    };
    assert_eq!(history.len(), 48);
    assert_eq!(history.first().unwrap().text, "Message 12");
    assert_eq!(history.last().unwrap().text, "Message 59");
    let ServerMessage::Log(joined) = rx_c.recv().unwrap() else {
        panic!("expected join notification")
    };
    assert_eq!(joined.sequence, history.last().unwrap().sequence + 1);
    assert_eq!(joined.text, "C joined the room");
}

#[test]
fn lobby_launches_present_players_and_carries_names_rules_and_loadouts_between_missions() {
    let mut hub = Hub::default();
    let (a, _rx) = join(&mut hub, true, "Rikimaru");
    let (b, rx) = join(&mut hub, false, "忍者");
    let mut configuration = Configuration::default();
    configuration.options.mission = 3;
    configuration.inventory[4] = 12;
    configuration.simulation.sight_percent = 125;
    configuration.coop.projectiles = true;
    hub.message(
        "group",
        b,
        ClientMessage::Configure {
            epoch: 0,
            configuration,
        },
    )
    .unwrap();
    launch(&mut hub, b);
    assert_eq!(hub.rooms["group"].configuration.players, 2);
    assert_eq!(hub.rooms["group"].phase, Phase::Loading);
    ready(&mut hub, a, 7);
    assert_eq!(hub.rooms["group"].phase, Phase::Loading);
    ready(&mut hub, b, 7);
    assert_eq!(hub.rooms["group"].phase, Phase::Playing);
    assert!(
        rx.try_iter()
            .any(|m| matches!(m, ServerMessage::Start { epoch: 1 }))
    );
    hub.message("group", b, ClientMessage::Rename("Ayame".into()))
        .unwrap();
    hub.leave("group", a);
    assert_eq!(hub.rooms["group"].phase, Phase::Playing);
    launch(&mut hub, b);
    let room = &hub.rooms["group"];
    assert_eq!(room.roster, [b as u16]);
    assert_eq!(room.configuration.players, 1);
    assert_eq!(room.configuration.inventory[4], 12);
    assert!(room.configuration.coop.projectiles);
    assert_eq!(room.configuration.simulation.sight_percent, 125);
    assert_eq!(room.snapshot().members[0].name, "Ayame");
    ready(&mut hub, b, 9);
    assert_eq!(hub.rooms["group"].phase, Phase::Playing);
}

#[test]
fn old_packets_ready_messages_and_simultaneous_launches_cannot_cross_mission_epochs() {
    let mut hub = Hub::default();
    let (a, _rx) = join(&mut hub, true, "A");
    let (b, rx) = join(&mut hub, false, "B");
    launch(&mut hub, a);
    hub.message(
        "group",
        b,
        ClientMessage::Launch {
            epoch: 0,
            configuration: None,
        },
    )
    .unwrap();
    assert_eq!(epoch(&hub), 1);
    ready(&mut hub, a, 1);
    ready(&mut hub, b, 1);
    launch(&mut hub, b);
    let _ = rx.try_iter().count();
    hub.message(
        "group",
        a,
        ClientMessage::Packet {
            epoch: 1,
            to: b as u16,
            bytes: vec![8],
        },
    )
    .unwrap();
    hub.message(
        "group",
        a,
        ClientMessage::Ready {
            epoch: 1,
            checksum: [1; 32],
        },
    )
    .unwrap();
    assert!(rx.try_recv().is_err());
    assert!(
        hub.rooms["group"].peers[a]
            .as_ref()
            .unwrap()
            .ready
            .is_none()
    );
    ready(&mut hub, a, 2);
    ready(&mut hub, b, 2);
    hub.message("group", a, ClientMessage::Return { epoch: 1 })
        .unwrap();
    assert_eq!(hub.rooms["group"].phase, Phase::Playing);
    hub.message(
        "group",
        a,
        ClientMessage::Packet {
            epoch: 2,
            to: b as u16,
            bytes: vec![9],
        },
    )
    .unwrap();
    assert!(
        rx.try_iter()
            .any(|m| matches!(m, ServerMessage::Packet { epoch: 2, bytes, .. } if bytes == [9]))
    );
}

#[test]
fn content_mismatch_loading_failure_and_departure_return_everyone_to_a_reusable_lobby() {
    let mut hub = Hub::default();
    let (a, _rx) = join(&mut hub, true, "A");
    let (b, _rx) = join(&mut hub, false, "B");
    launch(&mut hub, b);
    ready(&mut hub, a, 1);
    ready(&mut hub, b, 2);
    assert_eq!(hub.rooms["group"].phase, Phase::Lobby);
    assert!(
        hub.rooms["group"]
            .notice
            .as_ref()
            .unwrap()
            .contains("differs")
    );
    launch(&mut hub, a);
    let current = epoch(&hub);
    hub.message(
        "group",
        b,
        ClientMessage::LoadFailed {
            epoch: current,
            reason: "Missing motion".into(),
        },
    )
    .unwrap();
    assert_eq!(hub.rooms["group"].phase, Phase::Lobby);
    assert!(
        hub.rooms["group"]
            .notice
            .as_ref()
            .unwrap()
            .contains("Missing motion")
    );
    launch(&mut hub, a);
    ready(&mut hub, a, 3);
    hub.leave("group", b);
    assert_eq!(hub.rooms["group"].phase, Phase::Lobby);
    let (new, _rx) = join(&mut hub, false, "C");
    assert_eq!(new, b);
    launch(&mut hub, new);
    ready(&mut hub, a, 4);
    ready(&mut hub, new, 4);
    assert_eq!(hub.rooms["group"].phase, Phase::Playing);
}

#[test]
fn team_choices_are_mapped_to_dense_mission_slots_after_lobby_departures() {
    let mut hub = Hub::default();
    let (a, _a) = join(&mut hub, true, "A");
    let (b, _b) = join(&mut hub, false, "B");
    let (c, _c) = join(&mut hub, false, "C");
    hub.message("group", a, ClientMessage::Team { epoch: 0, team: 1 })
        .unwrap();
    hub.message("group", c, ClientMessage::Team { epoch: 0, team: 0 })
        .unwrap();
    hub.leave("group", b);
    launch(&mut hub, c);
    assert_eq!(hub.rooms["group"].roster, [a as u16, c as u16]);
    assert_eq!(hub.rooms["group"].configuration.arena.blue_team, 1);
    hub.message("group", c, ClientMessage::Team { epoch: 1, team: 1 })
        .unwrap();
    assert_eq!(
        hub.rooms["group"].peers[c].as_ref().unwrap().team,
        0,
        "team changes cannot affect a loading or running match"
    );
}

#[test]
fn unicode_chat_round_trips_at_the_utf8_byte_boundary() {
    let mut hub = Hub::default();
    let (id, rx) = join(&mut hub, true, "忍者");
    rx.try_iter().for_each(drop);
    for message in [
        "x".repeat(1024),
        format!("{}a", "忍".repeat(341)),
        "にんじゃ 🥷 café e\u{301} 👨‍👩‍👧‍👦".into(),
    ] {
        hub.message("group", id, ClientMessage::Chat(message.clone()))
            .unwrap();
        let ServerMessage::Log(entry) = rx.recv().unwrap() else {
            panic!("expected chat");
        };
        let bytes = protocol::encode(&entry).unwrap();
        let decoded: protocol::LogEntry = protocol::decode(&bytes).unwrap();
        assert_eq!(decoded.text, message);
        assert_eq!(decoded.utc_ms, entry.utc_ms);
        assert_eq!(decoded.local_time().len(), 8);
        assert!(
            hub.message("group", id, ClientMessage::Chat("忍".repeat(342)))
                .is_err()
        );
    }
}

#[test]
fn paired_rooms_reject_cross_title_joins_and_need_both_slots() {
    use protocol::Title;
    for title in [Title::Tenchu2, Title::Darkness] {
        let mut hub = Hub::default();
        let join = |hub: &mut Hub, title, capacity: Option<u16>| {
            let (tx, rx) = mpsc::sync_channel(256);
            let (_, id, _) = hub.join(
                ClientMessage::Join {
                    version: protocol::VERSION,
                    title,
                    build: "test".into(),
                    name: "Ninja".into(),
                    room: "group".into(),
                    create: capacity.map(|players| Configuration {
                        players,
                        ..Default::default()
                    }),
                },
                tx,
            )?;
            Ok::<_, String>((id, rx))
        };
        assert!(join(&mut hub, title, Some(3)).is_err());
        let (a, _rx) = join(&mut hub, title, Some(2)).unwrap();
        launch(&mut hub, a);
        assert_eq!(hub.rooms["group"].phase, Phase::Lobby);
        for wrong in [Title::Tenchu2, Title::Darkness, Title::Gaisen] {
            if wrong != title {
                assert!(join(&mut hub, wrong, None).is_err());
            }
        }
        let (b, _rx) = join(&mut hub, title, None).unwrap();
        launch(&mut hub, b);
        ready(&mut hub, a, 1);
        ready(&mut hub, b, 2);
        assert_eq!(hub.rooms["group"].phase, Phase::Lobby);
        launch(&mut hub, a);
        ready(&mut hub, a, 2);
        ready(&mut hub, b, 2);
        assert_eq!(hub.rooms["group"].phase, Phase::Playing);
        hub.leave("group", a);
        assert_eq!(hub.rooms["group"].phase, Phase::Lobby);
        assert!(hub.rooms["group"].roster.is_empty());
    }
}
