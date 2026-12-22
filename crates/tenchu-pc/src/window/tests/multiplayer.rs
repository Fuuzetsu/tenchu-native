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
    departure_lifecycle(tenchu_core::game::arena::Mode::Coop);
}

#[test]
#[ignore = "requires TENCHU_DISC; arena creator departure across checkpoint and disconnect correction boundaries"]
fn arena_creator_departure_corrects_shared_state_and_keeps_checksums_agreed() {
    departure_lifecycle(tenchu_core::game::arena::Mode::CaptureTheFlag);
}

fn departure_lifecycle(mode: tenchu_core::game::arena::Mode) {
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
    let configuration = Configuration {
        arena: tenchu_core::game::arena::Settings {
            mode,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut apps: Vec<_> = (0..4).map(|_| application(configuration.options)).collect();
    let previous: Vec<_> = apps
        .iter()
        .map(|app| postcard::to_allocvec(&app.campaign.game).unwrap())
        .collect();
    apps[0].start_multiplayer(Launch {
        name: None,
        auto_start: true,
        relay: url.clone(),
        room: "lifecycle".into(),
        create: Some(configuration),
    });
    let deadline = Instant::now() + Duration::from_secs(120);
    while apps[0].multiplayer.client.as_ref().unwrap().lobby.is_none() {
        apps[0].advance_multiplayer();
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
    for app in &mut apps[1..] {
        app.start_multiplayer(Launch {
            name: None,
            auto_start: true,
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
            agree(&apps[1..], 700);
            let leader = apps[1..]
                .iter_mut()
                .min_by_key(|app| {
                    app.multiplayer
                        .client
                        .as_ref()
                        .unwrap()
                        .assignment
                        .as_ref()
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

fn pump_until(apps: &mut [Application], label: &str, done: impl Fn(&[Application]) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while !done(apps) {
        for app in apps
            .iter_mut()
            .filter(|app| app.multiplayer.client.is_some())
        {
            app.advance_multiplayer();
        }
        assert!(
            apps.iter().all(|app| app.multiplayer.error.is_none()),
            "{label}: {:?}",
            apps.iter()
                .map(|app| app.multiplayer.status())
                .collect::<Vec<_>>()
        );
        assert!(
            Instant::now() < deadline,
            "{label}: {:?}",
            apps.iter()
                .map(|app| app.multiplayer.status())
                .collect::<Vec<_>>()
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}
fn in_lobby(apps: &[Application], count: usize) -> bool {
    apps.iter().all(|app| {
        app.multiplayer
            .client
            .as_ref()
            .and_then(|c| c.lobby.as_ref())
            .is_some_and(|l| {
                l.phase == crate::netplay::protocol::Phase::Lobby && l.members.len() == count
            })
    })
}
fn running(apps: &[Application], frame: i32) -> bool {
    apps.iter().all(|app| {
        app.multiplayer
            .client
            .as_ref()
            .and_then(|c| c.rollback.as_ref())
            .is_some_and(|r| r.session.confirmed_frame() > frame)
    })
}

#[test]
#[ignore = "requires TENCHU_DISC; menu lobby, shared nondefault rules, stages, cancellation, name change and rejoin under jitter"]
fn persistent_lobby_stages_settings_and_names_survive_transitions() {
    use super::super::multiplayer::Event;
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
    let mut apps: Vec<_> = (0..3).map(|_| application(Options::default())).collect();
    for app in &mut apps {
        app.campaign.screen = Screen::Launcher;
    }
    apps[0].settings.sight_percent = 125;
    apps[0].settings.walking.enabled = true;
    apps[0].settings.sheathing.enabled = true;
    apps[0].settings.bleeding.enabled = true;
    apps[1].settings.sight_percent = 20;
    apps[2].settings.sight_percent = 200;
    let previous: Vec<_> = apps
        .iter()
        .map(|app| postcard::to_allocvec(&app.campaign.game).unwrap())
        .collect();
    apps[0].start_multiplayer(Launch {
        relay: url.clone(),
        room: "stages".into(),
        name: Some("Host".into()),
        auto_start: false,
        create: Some(Configuration {
            players: 8,
            ..Default::default()
        }),
    });
    pump_until(&mut apps[..1], "create lobby", |apps| in_lobby(apps, 1));
    for (index, app) in apps[1..].iter_mut().enumerate() {
        app.start_multiplayer(Launch {
            relay: url.clone(),
            room: "stages".into(),
            name: Some(format!("Guest {}", index + 1)),
            auto_start: false,
            create: None,
        });
    }
    pump_until(&mut apps, "join in menu", |apps| in_lobby(apps, 3));
    for (index, app) in apps.iter().enumerate() {
        assert_eq!(
            postcard::to_allocvec(&app.campaign.game).unwrap(),
            previous[index]
        );
        assert!(matches!(app.campaign.screen, Screen::Launcher));
    }
    apps[2].multiplayer_action(Event::Start);
    pump_until(&mut apps, "first stage", |apps| running(apps, 120));
    agree(&apps, 60);
    for app in &apps {
        assert_eq!(
            app.campaign.game.player_count(),
            3,
            "capacity 8 starts the three present players"
        );
        assert_eq!(app.campaign.game.intelligence.sight_percent, 125);
        assert!(app.campaign.game.walking.is_some());
        assert!(app.campaign.game.player().sheathing.is_some());
        assert!(app.campaign.game.player().bleeding.is_some());
    }
    apps[1].multiplayer.name = "忍者 guest".into();
    apps[1].multiplayer_action(Event::Name);
    apps[1].controls.key(KeyCode::KeyH, true);
    apps[2].focused = false;
    pump_until(&mut apps, "shared optional input", |apps| {
        running(apps, 160)
    });
    apps[1].controls.key(KeyCode::KeyH, false);
    pump_until(&mut apps, "settled optional input", |apps| {
        running(apps, 230)
    });
    agree(&apps, 180);
    for app in &apps {
        let guest_slot = app
            .multiplayer
            .client
            .as_ref()
            .unwrap()
            .names
            .iter()
            .position(|name| name == "忍者 guest")
            .unwrap();
        let actor = app
            .campaign
            .game
            .roster
            .get(app.campaign.game.player_actor(guest_slot).unwrap());
        assert_eq!(
            actor.attribute & tenchu_core::ids::ATTR_WEAPON_DRAWN,
            0,
            "sheathe input is replicated"
        );
    }
    assert_eq!(apps[1].settings.sight_percent, 20);
    assert_eq!(apps[2].settings.sight_percent, 200);
    apps[1].multiplayer_action(Event::Next);
    pump_until(&mut apps, "second stage", |apps| {
        apps.iter().all(|app| app.campaign.options.mission == 2) && running(apps, 120)
    });
    agree(&apps, 60);
    apps[0].multiplayer_action(Event::Leave);
    assert_eq!(
        postcard::to_allocvec(&apps[0].campaign.game).unwrap(),
        previous[0]
    );
    apps[2].multiplayer_action(Event::Lobby);
    pump_until(&mut apps[1..], "hostless lobby", |apps| in_lobby(apps, 2));
    apps[0].start_multiplayer(Launch {
        relay: url,
        room: "stages".into(),
        name: Some("Returned".into()),
        auto_start: false,
        create: None,
    });
    pump_until(&mut apps, "rejoin between stages", |apps| in_lobby(apps, 3));
    // One device loads first, then cancels before the other devices acknowledge.
    apps[0].multiplayer_action(Event::Start);
    pump_until(&mut apps[..1], "partially loaded", |apps| {
        apps[0]
            .multiplayer
            .client
            .as_ref()
            .unwrap()
            .assignment
            .is_some()
    });
    apps[0].multiplayer_action(Event::Lobby);
    pump_until(&mut apps, "cancelled loading", |apps| in_lobby(apps, 3));
    apps[1].multiplayer.configuration.options.mission = 3;
    apps[1].multiplayer.configuration.simulation.sight_percent = 150;
    apps[1].multiplayer.configuration.coop.projectiles = true;
    apps[1].multiplayer.configuration.coop.self_damage = false;
    apps[1].multiplayer.configuration.inventory[4] = 8;
    apps[1].multiplayer_action(Event::Start);
    pump_until(&mut apps, "third stage", |apps| {
        apps.iter().all(|app| app.campaign.options.mission == 3) && running(apps, 120)
    });
    agree(&apps, 60);
    pump_until(&mut apps, "latency reports after rejoin", |apps| {
        apps.iter().all(|app| {
            app.multiplayer
                .client
                .as_ref()
                .unwrap()
                .lobby
                .as_ref()
                .unwrap()
                .members
                .iter()
                .all(|m| m.ping_ms.is_some())
        })
    });
    for app in &apps {
        assert_eq!(app.campaign.game.intelligence.sight_percent, 150);
        assert_eq!(app.campaign.game.player().inventory[4], 8);
        assert!(
            app.campaign
                .game
                .roster
                .coop_rules
                .as_ref()
                .unwrap()
                .projectiles
        );
        assert!(
            !app.campaign
                .game
                .roster
                .coop_rules
                .as_ref()
                .unwrap()
                .self_damage
        );
        assert!(
            app.multiplayer
                .client
                .as_ref()
                .unwrap()
                .names
                .iter()
                .any(|n| n == "Returned")
        );
        assert!(
            app.multiplayer
                .client
                .as_ref()
                .unwrap()
                .lobby
                .as_ref()
                .unwrap()
                .members
                .iter()
                .all(|m| m.ping_ms.is_some())
        );
    }
    for (index, app) in apps.iter_mut().enumerate() {
        app.multiplayer_action(Event::Leave);
        assert_eq!(
            postcard::to_allocvec(&app.campaign.game).unwrap(),
            previous[index]
        );
        assert!(matches!(app.campaign.screen, Screen::Launcher));
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; spectating keeps the dead player's input neutral and canonical state unchanged"]
fn arena_spectator_follows_living_teammates_without_controlling_them() {
    use tenchu_core::game::arena::{Mode, Settings};
    let mut app = application(Options::default());
    app.campaign.game.enable_coop(4).unwrap();
    app.campaign
        .game
        .configure_arena(Settings {
            mode: Mode::TeamDeathmatch,
            respawn: false,
            ..Default::default()
        })
        .unwrap();
    let local = app.campaign.game.player_actor(0).unwrap();
    app.campaign.game.roster.get_mut(local).health = 0;
    app.campaign
        .game
        .roster
        .arena
        .as_mut()
        .unwrap()
        .summary
        .players[0]
        .alive = false;
    app.campaign.game.select_coop_player(0).unwrap();
    let original = postcard::to_allocvec(&app.campaign.game).unwrap();
    app.multiplayer_spectate(0).unwrap();
    assert_eq!(app.campaign.game.selected_player(), 2);
    app.campaign.game.select_coop_player(0).unwrap();
    assert_eq!(postcard::to_allocvec(&app.campaign.game).unwrap(), original);
    app.controls.key(KeyCode::KeyJ, true);
    app.focused = true;
    assert_eq!(
        app.multiplayer_input(Default::default()),
        crate::netplay::rollback::Input::default()
    );
    app.campaign
        .game
        .roster
        .arena
        .as_mut()
        .unwrap()
        .summary
        .settings
        .spectate = false;
    app.multiplayer_spectate(0).unwrap();
    assert_eq!(app.campaign.game.selected_player(), 0);
}

#[test]
#[ignore = "requires TENCHU_DISC; all modes, team choices, chat and direct transitions over delayed WebSockets"]
fn arena_modes_share_teams_chat_scores_and_direct_mission_switches() {
    use super::super::multiplayer::Event;
    use tenchu_core::game::arena::Mode;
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
    let mut apps: Vec<_> = (0..3).map(|_| application(Options::default())).collect();
    apps[0].start_multiplayer(Launch {
        name: Some("Host".into()),
        auto_start: false,
        relay: url.clone(),
        room: "modes".into(),
        create: Some(Configuration::default()),
    });
    pump_until(&mut apps[..1], "create modes room", |apps| {
        in_lobby(apps, 1)
    });
    for (i, app) in apps[1..].iter_mut().enumerate() {
        app.start_multiplayer(Launch {
            name: Some(format!("Guest {i}")),
            auto_start: false,
            relay: url.clone(),
            room: "modes".into(),
            create: None,
        });
    }
    pump_until(&mut apps, "join modes room", |apps| in_lobby(apps, 3));
    apps[0].multiplayer.configuration.arena.mode = Mode::TeamDeathmatch;
    apps[0].multiplayer_action(Event::Configure);
    apps[0].multiplayer_action(Event::Team(1));
    apps[1].multiplayer_action(Event::Team(0));
    apps[2].multiplayer_action(Event::Team(0));
    apps[1]
        .multiplayer
        .client
        .as_mut()
        .unwrap()
        .chat("Let's try the next arena".into())
        .unwrap();
    pump_until(&mut apps, "teams and chat", |apps| {
        apps.iter().all(|app| {
            let client = app.multiplayer.client.as_ref().unwrap();
            client
                .lobby
                .as_ref()
                .unwrap()
                .members
                .iter()
                .all(|m| m.team == u8::from(m.name == "Host"))
                && client
                    .history
                    .iter()
                    .any(|e| e.text == "Let's try the next arena")
        })
    });
    for mode in [
        Mode::TeamDeathmatch,
        Mode::Deathmatch,
        Mode::CaptureTheFlag,
        Mode::Tag,
        Mode::KingOfTheHill,
        Mode::TeamKingOfTheHill,
        Mode::Escort,
        Mode::Coop,
    ] {
        let epoch = apps[2]
            .multiplayer
            .client
            .as_ref()
            .unwrap()
            .lobby
            .as_ref()
            .unwrap()
            .epoch;
        apps[2].multiplayer.configuration.arena.mode = mode;
        apps[2].multiplayer.configuration.arena.score_limit = 999;
        apps[2].multiplayer.configuration.arena.tag_rule =
            tenchu_core::game::arena::TagRule::AnyDamage;
        apps[2].multiplayer.configuration.arena.enemy_health = false;
        apps[2].multiplayer.configuration.arena.enemy_names = false;
        apps[2].multiplayer.configuration.arena.escort_route = 1;
        apps[2].multiplayer.configuration.arena.escort_reverse = true;
        apps[2].multiplayer.configuration.options.mission = 0;
        apps[2].multiplayer_action(Event::Start);
        pump_until(&mut apps, "direct mode switch", |apps| {
            apps.iter().all(|app| {
                app.multiplayer
                    .client
                    .as_ref()
                    .unwrap()
                    .lobby
                    .as_ref()
                    .unwrap()
                    .epoch
                    > epoch
            }) && running(apps, 100)
        });
        agree(&apps, 60);
        if mode == Mode::CaptureTheFlag {
            apps[1].multiplayer_action(Event::ResetFlags);
            pump_until(&mut apps, "synchronized flag reset", |apps| {
                running(apps, 160)
            });
            agree(&apps, 120);
        }
        for app in &apps {
            let client = app.multiplayer.client.as_ref().unwrap();
            assert_eq!(client.assignment.as_ref().unwrap().1.arena.mode, mode);
            if mode != Mode::Coop {
                let state = &app.campaign.game.roster.arena.as_ref().unwrap().summary;
                for (slot, name) in client.names.iter().enumerate() {
                    assert_eq!(state.players[slot].team, u8::from(name == "Host"));
                }
                assert_eq!(
                    app.campaign.game.roster.order.len(),
                    if mode == Mode::Escort { 4 } else { 3 }
                );
            } else {
                assert!(app.campaign.game.roster.arena.is_none());
            }
        }
    }
    for app in &mut apps {
        app.multiplayer_action(Event::Leave);
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; in-game LAN host, invite, rollback, guest rejoin and host shutdown"]
fn direct_invite_carries_the_group_between_missions_and_closes_with_the_host() {
    use super::super::multiplayer::{Connection, Event};
    let mut apps = [
        application(Options::default()),
        application(Options::default()),
    ];
    let offline = apps
        .each_ref()
        .map(|a| postcard::to_allocvec(&a.campaign.game).unwrap());
    apps[0].multiplayer.host_ip = Some(std::net::Ipv4Addr::LOCALHOST);
    apps[0].multiplayer.port = 0;
    apps[0].multiplayer_action(Event::Connect(Connection::Host { online: false }));
    pump_until(&mut apps[..1], "host", |a| in_lobby(a, 1));
    let invite = apps[0].multiplayer.host.as_ref().unwrap().local;
    apps[1].multiplayer.invite = invite.code().to_lowercase();
    apps[1].multiplayer_action(Event::Connect(Connection::Invite));
    pump_until(&mut apps, "invite", |a| in_lobby(a, 2));
    apps[0].multiplayer_action(Event::Start);
    pump_until(&mut apps, "mission", |a| running(a, 90));
    agree(&apps, 30);
    apps[1].multiplayer_action(Event::Lobby);
    pump_until(&mut apps, "return", |a| in_lobby(a, 2));
    apps[1].multiplayer_action(Event::Leave);
    pump_until(&mut apps[..1], "guest departure", |a| in_lobby(a, 1));
    apps[1].multiplayer.invite = invite.code();
    apps[1].multiplayer_action(Event::Connect(Connection::Invite));
    pump_until(&mut apps, "same invite", |a| in_lobby(a, 2));
    apps[0].multiplayer.configuration.options.mission = 2;
    apps[0].multiplayer_action(Event::Start);
    pump_until(&mut apps, "another mission", |a| running(a, 90));
    agree(&apps, 30);
    assert_eq!(apps[1].campaign.options.mission, 2);
    apps[0].multiplayer_action(Event::Leave);
    assert!(apps[0].multiplayer.host.is_none());
    assert!(std::net::TcpStream::connect(invite.address).is_err());
    let deadline = Instant::now() + Duration::from_secs(5);
    while apps[1].multiplayer.client.is_some() {
        apps[1].advance_multiplayer();
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(apps[1].multiplayer.error.is_some());
    for (app, original) in apps.iter().zip(offline) {
        assert_eq!(postcard::to_allocvec(&app.campaign.game).unwrap(), original);
    }
}

#[test]
#[ignore = "requires Gaisen, Japanese T2 and Xbox resource discs"]
fn mixed_sources_lobby_retries_advances_and_restores_offline_games() -> tenchu_assets::Result<()> {
    use super::super::multiplayer::Event;
    use crate::randomizer::{Catalog, Document, Origin::*, Run, Sources, Stages};
    let relay = Relay::start("127.0.0.1:0", Faults::default())?;
    let mut apps = [
        application(Options::default()),
        application(Options::default()),
    ];
    let host = &mut apps[0];
    let library = crate::visuals::appearance::library::Library::load(&host.assets)?;
    let catalog = Catalog::new(&library, &host.assets.stages()?);
    let mut run = Run::new(Document::default());
    run.document.sources = Sources {
        stages: Some([T2, T3].into()),
        enemies: Some([T3].into()),
        items: Some([T1, T2].into()),
    };
    run.document.rules.stages = Stages::Tour;
    run.document.rules.blocked_stages = catalog
        .stages
        .iter()
        .map(|s| s.0)
        .filter(|&id| !matches!(id, 209 | 1000))
        .collect();
    host.campaign
        .start_randomizer(run.clone(), &host.assets, &library)?;
    let original = apps
        .each_ref()
        .map(|app| postcard::to_allocvec(&app.campaign.game).unwrap());
    let join = |host: bool| Launch {
        relay: format!("ws://{}", relay.address),
        room: "mixed".into(),
        name: Some(if host { "Host" } else { "Guest" }.into()),
        auto_start: false,
        create: host.then(|| Configuration {
            players: 2,
            ..Default::default()
        }),
    };
    apps[0].start_multiplayer(join(true));
    pump_until(&mut apps[..1], "create randomized room", |a| in_lobby(a, 1));
    apps[1].start_multiplayer(join(false));
    pump_until(&mut apps, "join randomized room", |a| in_lobby(a, 2));
    let mut epoch = 0;
    for (event, expected) in [
        (Event::Start, &run),
        (Event::Retry, &run),
        (Event::Next, &run.next()?),
    ] {
        apps[0].multiplayer_action(event);
        pump_until(&mut apps, "roll transition", |a| {
            running(a, 8)
                && a.iter().all(|app| {
                    app.multiplayer
                        .client
                        .as_ref()
                        .unwrap()
                        .lobby
                        .as_ref()
                        .unwrap()
                        .epoch
                        > epoch
                })
        });
        let plan = expected.plan(&catalog)?;
        for app in &apps {
            let client = app.multiplayer.client.as_ref().unwrap();
            assert_eq!(client.plan.as_ref(), Some(&plan));
            assert_eq!(app.campaign.options.mission, plan.mission);
            assert_eq!(
                client.assignment.as_ref().unwrap().1.randomizer.as_deref(),
                Some(expected)
            );
            epoch = client.lobby.as_ref().unwrap().epoch;
        }
    }
    for (app, original) in apps.iter_mut().zip(original) {
        app.multiplayer_action(Event::Leave);
        assert!(postcard::to_allocvec(&app.campaign.game).unwrap() == original);
    }
    Ok(())
}
