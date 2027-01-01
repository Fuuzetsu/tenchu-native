use super::super::{Disc, Players, Settings, Storage, Store};
use super::*;
use crate::netplay::{protocol::Phase, relay::Faults, tests::pair};
use crate::rewind::Recorder;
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
    play_pair(false, None)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_network_shared_seed_advances_and_restores() -> Result<()> {
    play_pair(true, None)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_network_extra_modes() -> Result<()> {
    for episode in [23, 28, 32, 33, 34] {
        play_pair(false, Some(episode))?;
    }
    Ok(())
}

fn play_pair(seeded: bool, extra: Option<u8>) -> Result<()> {
    use crate::randomizer::{Document, Range, Run, Source};
    let mut games = [session(3, Players::Keyboard)?, session(7, Players::Solo)?];
    if seeded {
        let mut run = Run::new(Document::for_source(Source::Kurenai));
        run.document.seed = "jp-kurenai-room".into();
        run.document.rules.health = Some(Range::new(145, 145));
        run.document.rules.random_facing = true;
        let host = &mut games[0].campaign;
        *host = host.for_challenge(run.kurenai(&host.randomizer_catalog()?)?)?;
    }
    games[0].paused = true;
    games[0].settings.rewind_seconds = 1;
    games[0].record_state();
    assert_eq!(games[0].rewind.tick, 1);
    games[1].settings.retro = !games[0].settings.retro;
    games[0].settings.graphics.blood.retain_original = true;
    games[0].settings.graphics.weather.mode = crate::settings::WeatherMode::Snow;
    games[0].settings.graphics.effects.scatter = true;
    games[0].settings.kurenai_actions.repeat_jumps = true;
    let offline = games
        .each_ref()
        .map(|s| checksum(&s.campaign, &s.pads).unwrap());
    let mut config = Configuration {
        players: 2,
        randomizer: games[0]
            .campaign
            .challenge
            .as_ref()
            .map(|c| c.run.clone().into()),
        delay: 4,
        options: crate::session::Options {
            mission: 1,
            layout: 2,
            difficulty: Difficulty::Hard,
            ..Default::default()
        },
        ..Default::default()
    };
    if let Some(episode) = extra {
        config.options.mission = usize::from(episode) + 1;
        config.options.character = 2;
        config.options.layout = 1;
        config.options.difficulty = Difficulty::Normal;
    } else if !seeded {
        assert_eq!(request(&config)?.hero, Hero::Ayame);
        config.options.character = 1;
        config.inventory.fill(0);
        config.inventory[1] = 2;
        config.inventory[3] = 5;
        config.inventory[14] = 2;
        config.inventory[18] = 5;
    }
    if !seeded {
        let mut equipment = config.kurenai_equipment()?;
        equipment.outfits = [2, 4];
        if extra.is_none() {
            for _ in 0..3 {
                equipment.bags[0].remove(3);
                equipment.bags[0].add(Hero::Rin, 56)?;
                equipment.bags[1].remove(8);
                equipment.bags[1].add(Hero::Ayame, 61)?;
            }
        }
        config.set_kurenai_equipment(equipment);
    }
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
        assert_eq!(s.multiplayer.missions.len(), 37);
        assert!(s.multiplayer.missions.iter().any(|(id, _)| *id == 34));
        s.multiplayer.client = Some(client);
    }
    let first = if extra.is_some() { 560 } else { 155 };
    for (round, target) in [first, 35].into_iter().enumerate() {
        let epoch = games[0]
            .multiplayer
            .client
            .as_ref()
            .unwrap()
            .lobby
            .as_ref()
            .unwrap()
            .epoch;
        games[0].room_action(if seeded && round != 0 {
            Event::Next
        } else {
            Event::Retry
        });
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
                    let world = s.campaign.world().unwrap();
                    assert!(world.partner.is_some());
                    assert!(!world.mission.practice.actions.repeat_jumps);
                    let request = s.campaign.quick_request();
                    if !seeded {
                        let w = s.campaign.world().unwrap();
                        let p = w.partner.as_ref().unwrap();
                        let (rin, ayame) = if request.hero == Hero::Rin {
                            (&w.player, &p.player)
                        } else {
                            (&p.player, &w.player)
                        };
                        assert_eq!(s.campaign.practice_costumes(), [Some(2), Some(4)]);
                        assert_eq!(w.mission.costumes, [0, 3]);
                        let archives = if request.hero == Hero::Rin {
                            [2, 9]
                        } else {
                            [9, 2]
                        };
                        assert_eq!([w.display.player_archive, p.archive()], archives);
                        assert_eq!(rin.actor.status & 1, 1);
                        assert_eq!(ayame.actor.status & 1, 0);
                    }
                    if seeded {
                        let seed = s.campaign.challenge.as_ref().unwrap();
                        assert_eq!(seed.run.round, round as u32);
                        assert_eq!(request, seed.request);
                        let w = s.campaign.world().unwrap();
                        let p = w.partner.as_deref().unwrap();
                        assert_eq!(w.player.actor.maximum_life, 145.);
                        assert_eq!(p.player.actor.maximum_life, 145.);
                        assert_eq!(p.data.definition.hero, request.hero.other());
                    } else if let Some(episode) = extra {
                        assert_eq!(request, Request::quick(episode, 0, Some(Hero::Ayame))?);
                        let w = s.campaign.world().unwrap();
                        let p = w.partner.as_ref().unwrap();
                        assert_eq!(p.data.definition.hero, Hero::Rin);
                        if episode == 32 {
                            assert!(w.tutorial.is_some() && !p.visible);
                            if round == 0 {
                                assert!(!s.multiplayer.open);
                                assert!(s.selection_guide().is_none());
                                s.settings.kurenai_menu_guide = true;
                                let hint = s.selection_guide().unwrap();
                                assert!(hint.selection.contains("Basic controls"));
                                if slot == 0 {
                                    assert!(hint.controls.contains(&"Circle  Instructions"));
                                } else {
                                    assert_eq!(hint.controls, ["Player one chooses"]);
                                }
                                s.multiplayer.open = true;
                                assert!(s.selection_guide().is_none());
                                s.multiplayer.open = false;
                                s.settings.kurenai_menu_guide = false;
                            }
                        } else if round == 0 {
                            assert!(w.round.is_some() && p.visible);
                            assert_eq!(
                                w.player.actor.inventory.active(),
                                p.player.actor.inventory.active()
                            );
                            assert_eq!(p.player.actor.can_carry, episode < 32);
                        }
                    } else {
                        assert_eq!(
                            (request.episode, request.difficulty, request.layout),
                            (0, 2, 1)
                        );
                        assert_eq!(
                            (request.hero, request.mode),
                            (Hero::Rin, GameMode::AllMissions)
                        );
                        let w = s.campaign.world().unwrap();
                        let p = w.partner.as_deref().unwrap();
                        assert_eq!(p.data.definition.hero, Hero::Ayame);
                        for (bag, ids) in [
                            (&w.mission.selection.chosen, [10000, 10001, 10003, 10056]),
                            (&p.selection.chosen, [10000, 10004, 10008, 10061]),
                        ] {
                            assert_eq!(bag.map(|item| item.item)[..4], ids);
                            assert_eq!(bag.map(|item| item.count), [1, 2, 2, 3, 0, 0]);
                        }
                    }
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
        assert!(games[0].rewind.history.entries.is_empty());
        let states = games
            .each_ref()
            .map(|s| checksum(&s.campaign, &s.pads).unwrap());
        assert_eq!(states[0], states[1]);
        if !seeded && extra.is_none() && round == 0 {
            control_mission(&mut games)?;
            for (s, expected) in games.iter().zip(&offline) {
                assert!(s.multiplayer.open);
                assert!(s.recent.inputs.is_empty());
                assert_eq!(&checksum(&s.campaign, &s.pads)?, expected);
            }
        }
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
    assert_eq!(games[0].rewind.tick, 1);
    assert_eq!(games[0].rewind.history.entries.len(), 1);
    assert!(games[0].paused && games[0].controls.keyboard_first());
    assert!(!games[1].paused && !games[1].controls.keyboard_first());
    Ok(())
}

// Exercise the confirmed inputs on a live relay before requesting a new
// round. Use the host clock only for pacing, never to assert guest progress.
fn control_mission(games: &mut [Session; 2]) -> Result<()> {
    use super::super::KeyCode::*;
    let deadline = Instant::now() + Duration::from_secs(25);
    let advance = |games: &mut [Session; 2], frames| -> Result<()> {
        let end = games[0].network.stream.frame() + frames;
        while games.iter().any(|s| s.network.stream.frame() < end) {
            for s in &mut *games {
                let due = s.network.stream.frame() < end;
                s.network_tick(if due {
                    Duration::from_nanos(16_666_667)
                } else {
                    Duration::ZERO
                })?;
                assert!(s.network_view().is_some());
            }
            assert!(
                Instant::now() < deadline,
                "waiting for confirmed input at {end}"
            );
            thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    };
    let tap = |s: &mut Session, key| {
        s.key(key, true);
        s.key(key, false);
    };
    let pos = |s: &Session| {
        s.campaign
            .world()
            .unwrap()
            .partner
            .as_ref()
            .unwrap()
            .player
            .actor
            .position
    };
    let start = pos(&games[0]);
    tap(&mut games[1], KeyP);
    games[1].key(KeyD, true);
    advance(games, 25)?;
    for s in &*games {
        assert!(!s.campaign.world().unwrap().mission.game.paused);
        assert_eq!(s.pads.ports[1].level, 2);
        assert_ne!(pos(s), start);
    }
    for (slot, s) in games.iter().enumerate() {
        let report = crate::diagnostics::decode(&s.report()?)?;
        assert_eq!(report["runtime"]["online_slot"], slot);
        let last = report["recent_inputs"]["inputs"]
            .as_array()
            .unwrap()
            .last()
            .unwrap();
        assert!(last["pads"][1]["left"][0].as_u64().unwrap() > 127);
        assert_ne!(
            last["players"][1]["position"],
            serde_json::json!(start.to_array())
        );
        assert!(last["players"][0]["health"].is_number());
    }
    tap(&mut games[1], F1);
    games[1].key(KeyD, false);
    advance(games, 16)?;
    for s in &*games {
        assert_eq!(s.pads.ports[1].level, 0);
    }
    tap(&mut games[1], F1);
    let generation = games[0].campaign.generation;
    for s in &mut *games {
        s.settings.kurenai_menu_guide = true;
    }
    let select = |games: &mut [Session; 2], slot: usize, key, choice: &str| -> Result<()> {
        tap(&mut games[slot], key);
        advance(games, 16)?;
        for s in &*games {
            let hint = s.selection_guide().unwrap();
            assert_eq!(hint.selection, choice);
            if choice == "Resume" {
                assert!(hint.objective.unwrap().contains("mansion"));
            }
        }
        Ok(())
    };
    select(games, 0, KeyP, "Resume")?;
    select(games, 1, ArrowDown, "Resume")?;
    select(games, 0, ArrowDown, "Restart mission")?;
    // Only the sending side maps its own menu preference.
    games[1]
        .settings
        .set_menu_buttons(crate::settings::MenuButtons::CircleCross);
    select(games, 0, Space, "Restart mission?")?;
    tap(&mut games[0], Space);
    advance(games, 110)?;
    for s in &*games {
        assert_eq!(s.campaign.generation, generation + 1);
        assert!(!s.campaign.world().unwrap().mission.game.paused);
        assert_eq!(s.campaign.practice_costumes(), [Some(2), Some(4)]);
    }
    assert_eq!(
        checksum(&games[0].campaign, &games[0].pads)?,
        checksum(&games[1].campaign, &games[1].pads)?
    );

    select(games, 0, KeyP, "Resume")?;
    select(games, 0, ArrowDown, "Restart mission")?;
    select(games, 0, ArrowDown, "Return to lobby")?;
    games[0]
        .settings
        .set_menu_buttons(crate::settings::MenuButtons::CircleCross);
    select(games, 0, ShiftLeft, "Return to lobby?")?;
    tap(&mut games[0], ShiftLeft);
    while games.iter().any(|s| s.network.offline.is_some()) {
        for s in &mut *games {
            s.network_tick(Duration::from_nanos(16_666_667))?;
        }
        assert!(Instant::now() < deadline, "waiting for the mission exit");
        thread::sleep(Duration::from_millis(1));
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_network_exit_rewinds_during_fade_and_reloads_after_rack_return() -> Result<()> {
    use tenchu_kurenai::game::Exit;
    let s = session(0, Players::Solo)?;
    let mut peers = [
        s.campaign
            .for_network(Request::default(), Default::default())?,
        s.campaign
            .for_network(Request::default(), Default::default())?,
    ];
    let mut inputs = [Pads::default(), Pads::default()];
    for (campaign, pads) in peers.iter_mut().zip(&mut inputs) {
        for _ in 0..4 {
            campaign.tick(&mut pads.ports, &mut || 7)?;
        }
        let w = campaign.world_mut().unwrap();
        assert!(w.player.actor.inventory.add(10008, 1));
        w.mission.game.end = Some(Exit::Results);
        campaign.tick(&mut pads.ports, &mut || 7)?;
        let w = campaign.world_mut().unwrap();
        let p = w.partner.as_mut().unwrap();
        p.player.actor.poison_duration = 180;
        p.player.actor.poison_flags = 3;
        p.player_life.status |= 0x20;
    }
    for field in 1..=66 {
        for (campaign, pads) in peers.iter_mut().zip(&mut inputs) {
            campaign.tick(&mut pads.ports, &mut || 7)?;
        }
        if field == 66 {
            assert!(peers.iter().all(|p| p.world().is_none()));
            break;
        }
        if matches!(field, 1 | 30 | 62 | 63 | 65) {
            let w = peers[0].world().unwrap();
            let p = w.partner.as_ref().unwrap();
            assert_eq!(
                (p.player.actor.poison_duration, p.player_life.status & 0x20),
                (0, 0)
            );
            assert_eq!(w.player.actor.inventory.count(10008), u8::from(field < 63));
            assert_eq!(
                checksum(&peers[0], &inputs[0])?,
                checksum(&peers[1], &inputs[1])?
            );
        }
        if field == 30 || field == 63 {
            let point =
                peers[1].checkpoint(&inputs[1], &Settings::default(), &mut Recorder::default())?;
            peers[1].tick(&mut inputs[1].ports, &mut || 7)?;
            peers[1].restore(point.decode()?, false, field == 30)?;
            assert_eq!(
                checksum(&peers[0], &inputs[0])?,
                checksum(&peers[1], &inputs[1])?
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_network_local_effects() -> Result<()> {
    let s = session(3, Players::Solo)?;
    let request = Request::quick(3, 0, Some(Hero::Ayame))?;
    let mut peers = [
        s.campaign.for_network(request, Default::default())?,
        s.campaign.for_network(request, Default::default())?,
    ];
    let mut inputs = [Pads::default(), Pads::default()];
    let mut settings = [Settings::default(), Settings::default()];
    settings[0].graphics.blood.retain_original = true;
    settings[1].graphics.blood.retain_original = false;
    let digest = |peers: &[Campaign; 2], inputs: &[Pads; 2]| -> Result<_> {
        Ok([
            checksum(&peers[0], &inputs[0])?,
            checksum(&peers[1], &inputs[1])?,
        ])
    };
    for field in 1..=150 {
        for ((c, pads), local) in peers.iter_mut().zip(&mut inputs).zip(&settings) {
            if field == 91 {
                let w = c.world_mut().unwrap();
                w.mission.particles.no_blood = false;
                let victim = &mut w.partner.as_mut().unwrap().player.actor;
                victim.life = 0.;
                victim.change_action(0x20);
            }
            c.tick(&mut pads.ports, &mut || 7)?;
            c.advance_tracks(&local.graphics, &Default::default());
        }
        if field % 30 == 0 {
            let [a, b] = digest(&peers, &inputs)?;
            assert_eq!(a, b, "network check on field {field}");
        }
    }
    let snapshot = |c: &Campaign| {
        c.checkpoint(&inputs[0], &settings[0], &mut Recorder::default())?
            .bytes()
    };
    let stains = snapshot(&peers[0])?;
    assert!(stains != snapshot(&peers[1])?);
    // Disabling retention drops the local paint and the source identities
    // used to avoid duplicating a mark after Clear blood.
    peers[0].advance_tracks(&settings[1].graphics, &Default::default());
    assert!(snapshot(&peers[0])? == snapshot(&peers[1])?);
    peers[0].world_mut().unwrap().player.actor.life -= 1.;
    let [a, b] = digest(&peers, &inputs)?;
    assert_ne!(a, b);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_network_bags_from_practice() -> Result<()> {
    use tenchu_kurenai::practice::SupplyBag;
    let mut s = session(3, Players::Solo)?;
    let mut bags = [SupplyBag::default(); 2];
    for _ in 0..2 {
        bags[1].add(Hero::Ayame, 61)?;
    }
    bags[0].add(Hero::Rin, 56)?;
    let request = Request::quick(3, 0, Some(Hero::Ayame))?;
    s.campaign
        .launch_practice(request, false, [None; 2], bags)?;
    let w = s.campaign.world_mut().unwrap();
    assert!(w.partner.is_none());
    w.player.actor.inventory.scatter(10061);
    assert_eq!(w.player.actor.inventory.count(10061), 1);
    s.open_room();
    let mut config = s.multiplayer.configuration.clone();
    let id = config.options.mission;
    let (_, name) = s
        .multiplayer
        .missions
        .iter()
        .find(|(m, _)| *m == id)
        .unwrap();
    assert_eq!(id, 4);
    assert_eq!(config.kurenai_request()?.episode, 3);
    assert!(name.starts_with("Episode 03 · Mission 3A ·"));
    assert!(
        s.campaign
            .caption(s.settings.menu_buttons())
            .contains("Episode 03 · Mission 3A")
    );
    config.options.character = 1;
    let equipment = config.kurenai_equipment()?;
    assert!(equipment.bags[0].items().is_empty());
    assert_eq!(equipment.bags[1].items(), &[61, 61]);
    let room = s
        .campaign
        .for_network(config.kurenai_request()?, equipment)?;
    let w = room.world().unwrap();
    assert_eq!(w.data.definition.hero, Hero::Rin);
    assert_eq!(w.player.actor.inventory.count(10056), 0);
    let other = &w.partner.as_ref().unwrap().player.actor;
    assert_eq!(other.inventory.count(10061), 2);
    s.room_action(Event::Close);
    assert_eq!(
        s.campaign
            .world()
            .unwrap()
            .player
            .actor
            .inventory
            .count(10061),
        1
    );
    s.campaign.retry()?;
    assert_eq!(
        s.campaign
            .world()
            .unwrap()
            .player
            .actor
            .inventory
            .count(10061),
        2
    );
    s.campaign.main_menu()?;
    s.open_room();
    assert_eq!(
        s.multiplayer.configuration.kurenai_equipment()?,
        Default::default()
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_network_room_lamps() -> Result<()> {
    use tenchu_kurenai::world::ActorEdit;
    let s = session(3, Players::Solo)?;
    let request = Request::quick(3, 0, None)?;
    let mut peers = [
        s.campaign.for_network(request, Default::default())?,
        s.campaign.for_network(request, Default::default())?,
    ];
    let mut inputs = [Pads::default(), Pads::default()];
    for field in 0..56 {
        for (campaign, pads) in peers.iter_mut().zip(&mut inputs) {
            if field == 9 {
                // The partner reaches two lanterns outside the lead's 71
                // candidates. Their flicker must consume no new COUNT samples.
                campaign
                    .world_mut()
                    .unwrap()
                    .edit_actor(1, ActorEdit::Move(glam::Vec3::new(4425., -947., -2770.)))?;
            }
            campaign.tick(&mut pads.ports, &mut || field * 31)?;
        }
        if matches!(field, 18 | 36) {
            let before =
                peers[1].checkpoint(&inputs[1], &Settings::default(), &mut Recorder::default())?;
            peers[1].tick(&mut inputs[1].ports, &mut || 93)?;
            peers[1].restore(before.decode()?, false, field == 18)?;
        }
        if matches!(field, 9 | 18 | 36 | 55) {
            let lamps = |c: &Campaign| {
                let w = c.world().unwrap();
                let p = w.partner.as_ref().unwrap();
                assert_eq!(w.display.lights.len(), 71);
                assert_eq!(p.room_lights().unwrap().len(), 24);
                p.player
                    .model
                    .nearest_lights
                    .map(|id| w.light_slot(id).unwrap())
            };
            let a = lamps(&peers[0]);
            assert!(a.iter().all(|l| l.flags == 0x200));
            assert_eq!(a, lamps(&peers[1]));
            assert_eq!(
                checksum(&peers[0], &inputs[0])?,
                checksum(&peers[1], &inputs[1])?,
                "network check on field {field}"
            );
        }
    }
    Ok(())
}
