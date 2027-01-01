use super::*;
use crate::{
    netplay::protocol::Title,
    window::multiplayer::{Event, Multiplayer},
};
use sha2::{Digest, Sha256};
use tenchu_rfd::Pad;

pub(super) struct Offline {
    game: Game,
    environment: weather::Environment,
    debug: Debug,
    inspection: inspection::Inspection,
    paused: bool,
}

fn checksum(game: &Game) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(bytemuck::bytes_of(game.state()));
    hash.update(bytemuck::cast_slice(game.actors()));
    if let Some(players) = game.arena_players() {
        hash.update(bytemuck::cast_slice(players));
    }
    hash.finalize().into()
}

fn load(
    path: &Path,
    configuration: &crate::netplay::protocol::Configuration,
) -> Result<(Game, [u8; 32])> {
    let disc = crate::source::open_disc(path)?;
    let mut hash = Sha256::new();
    for entry in disc.entries(&disc.find("/")?)? {
        hash.update(entry.name);
        hash.update(entry.size.to_le_bytes());
    }
    let mut game = Game::open(disc, None, Box::<tenchu_rfd::Xmv>::default())?;
    Title::Darkness.validate(configuration)?;
    if let Some(mission) = &configuration.rfd_waves {
        hash.update(b"rfd-waves");
        hash.update(crate::netplay::protocol::encode(mission)?);
        game.start_waves(mission.clone(), None)?;
    } else if let Some(arena) = &configuration.rfd_arena {
        if arena.mission.is_some() {
            game.prepare_arena(arena.clone())?;
        } else {
            game.start_arena(arena.clone())?;
        }
    } else if let Some(stage) = configuration.rfd_coop_stage()? {
        game.advance_to_coop(stage)?;
        // The suggested row is menu state, outside the gameplay checksum.
        hash.update([stage]);
    } else {
        game.advance_to_multiplayer()?;
    }
    hash.update(checksum(&game));
    Ok((game, hash.finalize().into()))
}

impl Session {
    pub(super) fn network_view(&self) -> Option<usize> {
        let client = self.multiplayer.client.as_ref()?;
        if !client.running() {
            return None;
        }
        // The introduction, round changes and verdict can all draw both
        // worlds outside gameplay. Leave shared menus and movies intact.
        if self.game.state().mode != 3
            && !(self.game.frame().primary_view()?.viewport[2] == 320
                && self.game.frame().world_view(320).is_some())
        {
            return None;
        }
        client
            .assignment
            .as_ref()
            .map(|(slot, _)| usize::from(*slot))
    }

    pub(super) fn network_hud(&self, ctx: &egui::Context) {
        if self.game.state().mode != 3 {
            return;
        }
        let Some(slot) = self.network_view() else {
            return;
        };
        if self.multiplayer.open || !self.settings.show_hud || self.debug.photo_mode {
            return;
        }
        let players = self
            .game
            .arena_players()
            .unwrap_or(&self.game.state().players);
        let Some(player) = players.get(slot) else {
            return;
        };
        let rect = ctx.screen_rect();
        let [x, y, ..] = view::viewport(
            [rect.width() as u32, rect.height() as u32],
            view::widescreen(&self.game, &self.settings),
        );
        egui::Area::new(egui::Id::new("rfd-network-hud"))
            .anchor(egui::Align2::LEFT_BOTTOM, [x + 18., -y - 18.])
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(egui::Color32::from_black_alpha(170))
                    .inner_margin(10.)
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(format!("Player {}", slot + 1))
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                        ui.add(
                            egui::ProgressBar::new(
                                (player.health / player.maximum.max(1.)).clamp(0., 1.),
                            )
                            .desired_width(180.)
                            .text(format!(
                                "{} / {}",
                                player.health.ceil() as i32,
                                player.maximum as i32
                            )),
                        );
                        if let Some(&(id, name)) = tenchu_rfd::EQUIPMENT
                            .iter()
                            .find(|&&(id, _)| id == player.selected as usize)
                        {
                            let count = player.items[id];
                            ui.label(
                                egui::RichText::new(format!(
                                    "{name} · {}",
                                    if count == 255 {
                                        "∞".into()
                                    } else {
                                        count.to_string()
                                    }
                                ))
                                .color(egui::Color32::WHITE),
                            );
                        }
                    });
            });
    }

    pub(super) fn open_room(&mut self) {
        self.panel.open = false;
        self.multiplayer = Multiplayer::two_player(Title::Darkness, &self.settings);
        self.multiplayer.wave_draft = self.quick.draft().cloned();
        self.multiplayer.open = true;
        self.reset_input();
    }

    pub(super) fn room_action(&mut self, event: Event) {
        if let Err(error) = self
            .multiplayer
            .action(event, &mut self.settings, &self.store)
        {
            self.multiplayer.error = Some(error);
        }
        if self.multiplayer.client.is_none() {
            self.restore_offline();
        }
        self.reset_input();
    }

    fn restore_offline(&mut self) {
        if let Some(offline) = self.offline.take() {
            self.game = offline.game;
            self.environment = offline.environment;
            self.debug = offline.debug;
            self.inspection = offline.inspection;
            self.paused = offline.paused;
            self.controls
                .reserve_keyboard(self.settings.rfd_keyboard_first);
            self.reset_drawing = true;
            self.reset_input();
        }
    }

    pub(super) fn update_room(&mut self, elapsed: Duration) {
        let pad = self.controls.xbox_pads()[0].unwrap_or_default();
        if let Err(error) = self.network_tick(elapsed, pad) {
            self.room_action(Event::Leave);
            self.multiplayer.error = Some(error);
        }
    }

    fn network_tick(&mut self, elapsed: Duration, pad: Pad) -> Result<()> {
        let was_open = self.multiplayer.open;
        if let Some(game) = self
            .multiplayer
            .poll_pair(|config, _| load(&self.path, &config))?
        {
            self.restore_offline();
            self.offline = Some(Box::new(Offline {
                game: std::mem::replace(&mut self.game, game),
                environment: std::mem::take(&mut self.environment),
                debug: std::mem::take(&mut self.debug),
                inspection: std::mem::take(&mut self.inspection),
                paused: std::mem::take(&mut self.paused),
            }));
            self.game.set_extra_voices(self.settings.rfd_extra_voices);
            self.controls.reserve_keyboard(false);
            self.reset_drawing = true;
            self.reset_input();
        }
        if was_open != self.multiplayer.open {
            self.reset_input();
        }
        if self
            .multiplayer
            .client
            .as_ref()
            .is_none_or(|client| client.assignment.is_none())
        {
            self.restore_offline();
            return Ok(());
        }
        let Some(client) = &mut self.multiplayer.client else {
            return Ok(());
        };
        if !client.running() {
            return Ok(());
        }
        let slot = usize::from(client.assignment.as_ref().unwrap().0);
        let blocked = self.multiplayer.open || !self.focused;
        if let Some(audio) = &mut self.audio {
            audio.configure(PcmMode::Game, self.settings.volume);
        }
        self.clock.elapse(elapsed.min(Duration::from_millis(100)));
        while self
            .clock
            .step_at_rate(tenchu_rfd::TICKS_PER_SECOND)
            .is_some()
        {
            let mut pad = if blocked { Pad::default() } else { pad };
            if self.game.state().playing() {
                self.settings.navigation.xbox_camera(&mut pad);
            }
            let Some(pads) = client
                .pair
                .as_mut()
                .unwrap()
                .advance_players(pad, || Ok(checksum(&self.game)))?
            else {
                self.clock.discard_host_backlog();
                break;
            };
            if self.game.arena_players().is_some() {
                self.game.tick_arena(&pads)?;
                if self.multiplayer.summary.is_empty() {
                    self.multiplayer.summary = match self.game.arena_outcome() {
                        Some(tenchu_rfd::arena::Outcome::Winner(slot)) => {
                            format!("Player {} wins", slot + 1)
                        }
                        Some(tenchu_rfd::arena::Outcome::Draw) => "Draw".into(),
                        Some(tenchu_rfd::arena::Outcome::Complete) => "Mission complete".into(),
                        Some(tenchu_rfd::arena::Outcome::Failed) => "Mission failed".into(),
                        _ => String::new(),
                    };
                    if !self.multiplayer.summary.is_empty() {
                        self.multiplayer.open = true;
                    }
                }
                if matches!(
                    self.game.arena_outcome(),
                    Some(tenchu_rfd::arena::Outcome::Complete | tenchu_rfd::arena::Outcome::Failed)
                ) {
                    client.return_to_lobby()?;
                    break;
                }
            } else {
                let waves = self.game.wave_progress().is_some();
                self.game.tick([Some(pads[0]), Some(pads[1]), None, None])?;
                if waves && self.game.wave_progress().is_none() {
                    client.return_to_lobby()?;
                    break;
                }
            }
            self.environment
                .advance(&self.game, &self.settings, &self.artwork);
            if let Some(audio) = &self.audio {
                audio.write(self.game.samples());
            }
            let state = self.game.state();
            if self.game.exited() || (state.mode == 1 && matches!(state.title_phase, 1 | 4)) {
                client.return_to_lobby()?;
                break;
            }
        }
        self.environment.poses.alpha = self
            .clock
            .interpolation_at_rate(tenchu_rfd::TICKS_PER_SECOND);
        let mut motors = [[0; 2]; 4];
        let mut gains = [0.; 4];
        if !blocked && self.settings.frontend.rumble {
            motors[0] = self.game.motors().get(slot).copied().unwrap_or_default();
            gains[0] = self
                .game
                .pulses()
                .get(slot)
                .map_or(0., |&pulse| self.settings.vibration.xbox_gain(pulse));
        }
        self.controls.xbox_feedback(motors, gains);
        Ok(())
    }
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn two_devices_share_both_split_screen_modes_and_restore_solo_games() -> Result<()> {
    use crate::netplay::{protocol::Configuration, tests::pair};
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let new = || Session::new(path.clone(), crate::source::open_disc(&path)?, false, true);
    let mut sessions = [new()?, new()?];
    let solo = sessions.each_ref().map(|s| checksum(&s.game));
    let (_relay, clients) = pair(
        Title::Darkness,
        Configuration {
            players: 2,
            delay: 4,
            ..Default::default()
        },
        crate::netplay::relay::Faults {
            latency_ms: 2,
            jitter_ms: 1,
            loss_percent: 0,
        },
    )?;
    for (session, client) in sessions.iter_mut().zip(clients) {
        session.toggle();
        session.edit(crate::settings::overlay::Edit::Multiplayer);
        assert!(session.multiplayer.open && !session.panel.open);
        session.multiplayer.client = Some(client);
    }
    use tenchu_rfd::waves::{Enemy, Mission};
    let mut custom = Mission::default();
    custom.waves.truncate(2);
    custom.waves[0].enemies = vec![Enemy::new(46); 3];
    sessions[1].settings.rfd_extra_voices = false;
    custom.waves[0].enemies[0] = Enemy::new(31);
    custom.waves[0].enemies[2].hp = Some(345);
    custom.waves[0].scale.hp = 200;
    custom.waves[1].enemies = vec![Enemy::new(70)];
    for (stage, direct, waves) in [(23, false, None), (13, false, None)]
        .into_iter()
        .chain(tenchu_rfd::campaign::MULTIPLAYER_STAGES[0].map(|id| (id, true, None)))
        .chain([(21, true, Some(custom))])
    {
        let mut config = sessions[0].multiplayer.configuration.clone();
        if direct {
            config.options.mission = usize::from(stage);
        }
        config.rfd_waves = waves.clone();
        let coop = stage >= 20;
        sessions[0]
            .multiplayer
            .client
            .as_mut()
            .unwrap()
            .launch(Some(config))?;
        let deadline = Instant::now() + Duration::from_secs(100);
        let mut ticks = [0usize; 2];
        let mut intro = [false; 2];
        while sessions.iter().any(|s| {
            s.offline.is_none() || !s.game.state().playing() || s.game.state().mission_time < 336
        }) {
            assert!(
                Instant::now() < deadline,
                "{ticks:?} {:?}",
                sessions[0].game.state()
            );
            for (slot, session) in sessions.iter_mut().enumerate() {
                let s = *session.game.state();
                let pad = if session.offline.is_none() || s.mode == 2 {
                    Pad::default()
                } else if waves.is_some() && s.mode == 7 {
                    // Pick two campaign fighters using only the pad on each device.
                    let mut pad = Pad::default();
                    if ticks[slot].is_multiple_of(20) {
                        pad.buttons = match session.game.fighter_picker() {
                            None if slot == 1 => Pad::START,
                            None => 0,
                            Some(p) => match p.cursor[slot] {
                                None => Pad::Y,
                                Some(i) if p.choices[i].id != [42, 43][slot] => Pad::LEFT,
                                _ => Pad::A,
                            },
                        };
                    }
                    pad
                } else {
                    tenchu_rfd::fixtures::split_pads(&s, ticks[slot], coop)[slot]
                };
                if s.mode == 2
                    && session.game.frame().world_view(320).is_some()
                    && session
                        .game
                        .frame()
                        .primary_view()
                        .is_some_and(|v| v.viewport[2] == 320)
                {
                    assert_eq!(session.network_view(), Some(slot));
                    intro[slot] = true;
                }
                if matches!(s.mode, 7 | 9) {
                    assert_eq!(session.network_view(), None);
                }
                let done = s.playing() && s.mission_time >= 336;
                let elapsed = if done {
                    Duration::ZERO
                } else {
                    Duration::from_nanos(16_666_667)
                };
                session.network_tick(elapsed, pad).map_err(|e| {
                    format!("Stage {stage} start, player {slot}, frames {ticks:?}: {e}")
                })?;
                if let Some(pair) = &session.multiplayer.client.as_ref().unwrap().pair {
                    ticks[slot] = pair.frame() as usize;
                    assert!(ticks[slot] < 2900, "{:?}", session.game.state());
                }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        if stage == 23 {
            assert_eq!(intro, [true; 2]);
        }
        let [a, b] = sessions.each_ref().map(|s| checksum(&s.game));
        assert_eq!(a, b);
        assert_eq!(
            sessions.each_ref().map(|s| s.network_view()),
            [Some(0), Some(1)]
        );
        let s = sessions[0].game.state();
        assert_eq!(
            (s.mode, s.stage, s.player_ports),
            (3, i32::from(stage), [0, 1])
        );
        assert_eq!(s.players.map(|p| p.buttons), [1, 8]);
        assert_eq!(s.players.map(|p| p.stick_speed), [2, 2]);
        if stage == 21 {
            if let Some(mission) = &waves {
                assert_eq!(s.players.map(|p| p.model), [14, 13]);
                for session in &sessions {
                    assert_eq!(session.game.wave_progress(), Some((mission, 1)));
                    assert!(!session.game.sound_clip(3381)?.frames.is_empty());
                    assert_eq!(session.game.actors()[2].maximum, 690.);
                }
            }
            check_wave_and_verdict(&mut sessions, deadline, waves.is_some()).map_err(|e| {
                format!("Stage {stage} verdict (custom = {}): {e}", waves.is_some())
            })?;
        } else {
            sessions[1].room_action(Event::Lobby);
        }
        let mut result_ticks = 0;
        while sessions.iter().any(|s| s.offline.is_some()) {
            assert!(Instant::now() < deadline);
            for (slot, session) in sessions.iter_mut().enumerate() {
                let mut pad = Pad::default();
                let elapsed = if stage == 21 && session.offline.is_some() {
                    if slot == 0 {
                        pad.buttons = match result_ticks {
                            75..=79 => Pad::Y,
                            125..=129 => Pad::A,
                            _ => 0,
                        };
                    }
                    Duration::from_nanos(16_666_667)
                } else {
                    Duration::ZERO
                };
                session.network_tick(elapsed, pad).map_err(|e| {
                    format!("Stage {stage} exit, player {slot}, tick {result_ticks}: {e}")
                })?;
            }
            result_ticks += 1;
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(sessions.each_ref().map(|s| checksum(&s.game)), solo);
        assert!(sessions.iter().all(|s| s.network_view().is_none()));
    }
    Ok(())
}

#[cfg(test)]
fn check_wave_and_verdict(
    sessions: &mut [Session; 2],
    deadline: Instant,
    custom: bool,
) -> Result<()> {
    for session in sessions.iter_mut() {
        session.game.kill_actor(0)?;
        session.game.kill_actor(1)?;
        if custom {
            session.game.kill_actor(2)?;
        }
    }
    let mut reloaded = [false; 2];
    let mut defeated = [false; 2];
    while sessions.iter().any(|s| s.game.state().mode != 11) {
        assert!(Instant::now() < deadline);
        for (slot, session) in sessions.iter_mut().enumerate() {
            let state = session.game.state();
            if state.mode == 11 {
                // Keep exchanging packets while the second client reaches the result.
                session.network_tick(Duration::ZERO, Pad::default())?;
                continue;
            }
            if state.mode == 5
                || custom
                    && session
                        .game
                        .wave_progress()
                        .is_some_and(|(_, wave)| wave == 2)
            {
                reloaded[slot] = true;
            }
            if reloaded[slot] && state.playing() && state.actors == 4 && !defeated[slot] {
                session.game.defeat_player()?;
                defeated[slot] = true;
            }
            session.network_tick(Duration::from_nanos(16_666_667), Pad::default())?;
            assert_eq!(
                session.network_view(),
                Some(slot),
                "mode {}",
                session.game.state().mode
            );
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(defeated, [true; 2]);
    assert_eq!(checksum(&sessions[0].game), checksum(&sessions[1].game));
    Ok(())
}

#[test]
#[ignore = "requires an Xbox disc; nine real relay clients with independent RFD games"]
fn nine_clients_share_arena_inputs_restart_and_restore_offline_games() -> Result<()> {
    room_clients_restart_and_restore_offline_games(None)
}

#[test]
#[ignore = "requires an Xbox disc; room loading must retain the story opening"]
fn story_room_load_starts_before_the_opening() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let config = crate::netplay::protocol::Configuration {
        players: 2,
        rfd_arena: Some(tenchu_rfd::arena::Arena {
            fighters: vec![0, 1],
            mission: Some(Default::default()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let (game, _) = load(&path, &config)?;
    eprintln!(
        "Story room loaded at mode {}, mission time {}",
        game.state().mode,
        game.state().mission_time
    );
    assert_eq!(
        game.state().mode,
        2,
        "The room must start at mission loading, before the opening"
    );
    Ok(())
}

#[test]
#[ignore = "requires an Xbox disc; real relay clients on a normal story stage"]
fn story_room_clients_restart_and_restore_offline_games() -> Result<()> {
    room_clients_restart_and_restore_offline_games(Some(Default::default()))
}

#[cfg(test)]
fn room_clients_restart_and_restore_offline_games(
    mission: Option<tenchu_rfd::campaign::Mission>,
) -> Result<()> {
    use crate::netplay::{protocol::Configuration, tests::group};
    let path = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let count = if mission.is_some() { 2 } else { 9 };
    let mut sessions: Vec<_> = (0..count)
        .map(|_| Session::new(path.clone(), crate::source::open_disc(&path)?, false, true))
        .collect::<Result<_>>()?;
    let solo: Vec<_> = sessions.iter().map(|s| checksum(&s.game)).collect();
    let (_relay, clients) = group(
        Title::Darkness,
        Configuration {
            players: count as u16,
            delay: 4,
            rfd_arena: Some(tenchu_rfd::arena::Arena {
                fighters: [0, 88, 89, 23, 42, 43, 35, 54, 80][..count].to_vec(),
                mission,
                ..Default::default()
            }),
            ..Default::default()
        },
        crate::netplay::relay::Faults {
            latency_ms: 5,
            jitter_ms: 2,
            loss_percent: 1,
        },
    )?;
    for (session, client) in sessions.iter_mut().zip(clients) {
        session.open_room();
        session.multiplayer.client = Some(client);
    }
    for round in 0..2 {
        sessions[0]
            .multiplayer
            .client
            .as_mut()
            .unwrap()
            .launch(None)?;
        let deadline = Instant::now() + Duration::from_secs(300);
        let mut frames = vec![0; count];
        let mut opening = vec![0; count];
        let mut finish = if mission.is_none() { Some(240) } else { None };
        while finish.is_none_or(|end| frames.iter().any(|&frame| frame < end)) {
            assert!(Instant::now() < deadline, "round {round}: {frames:?}");
            for (slot, session) in sessions.iter_mut().enumerate() {
                let elapsed = if finish.is_some_and(|end| frames[slot] >= end) {
                    Duration::ZERO
                } else {
                    Duration::from_nanos(16_666_667)
                };
                let state = *session.game.state();
                let pad = if finish.is_some() {
                    Pad {
                        left: [8000 + slot as i16 * 1000, 24000],
                        right: [slot as i16 * 1000, 0],
                        ..Default::default()
                    }
                } else {
                    Pad {
                        buttons: if slot == 0
                            && state.mode == 5
                            && state.mission_flags & 0x20 != 0
                            && frames[slot] % 20 == 0
                        {
                            Pad::A
                        } else {
                            0
                        },
                        ..Default::default()
                    }
                };
                session.network_tick(elapsed, pad)?;
                if let Some(pair) = &session.multiplayer.client.as_ref().unwrap().pair {
                    if pair.frame() != frames[slot]
                        && state.mode == 5
                        && state.mission_flags & 0x20 == 0
                    {
                        opening[slot] += 1;
                    }
                    frames[slot] = pair.frame();
                }
            }
            if finish.is_none()
                && sessions
                    .iter()
                    .all(|s| s.game.state().mode == 3 && s.game.state().mission_time >= 150)
            {
                finish = Some(frames.iter().max().unwrap() + 240);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        if mission.is_some() {
            assert!(
                opening.iter().all(|&ticks| ticks > 60),
                "opening ticks {opening:?}"
            );
            eprintln!("Story room round {round}: opening ticks {opening:?}, matched at {frames:?}");
        }
        let reference = checksum(&sessions[0].game);
        for (slot, session) in sessions.iter().enumerate() {
            assert_eq!(session.network_view(), Some(slot));
            assert_eq!(checksum(&session.game), reference, "client {slot}");
            let players = session.game.arena_players().unwrap();
            assert_eq!(players.len(), count);
            assert!(players.iter().all(|p| p.stick_speed > 0));
        }
        sessions[count / 2].room_action(Event::Lobby);
        while sessions.iter().any(|s| s.offline.is_some()) {
            assert!(Instant::now() < deadline);
            for session in &mut sessions {
                session.network_tick(Duration::ZERO, Pad::default())?;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        for (session, expected) in sessions.iter().zip(&solo) {
            assert_eq!(&checksum(&session.game), expected);
        }
    }
    sessions[0]
        .multiplayer
        .client
        .as_mut()
        .unwrap()
        .launch(None)?;
    let deadline = Instant::now() + Duration::from_secs(90);
    while sessions.iter().any(|s| {
        s.multiplayer
            .client
            .as_ref()
            .and_then(|c| c.pair.as_ref())
            .is_none_or(|p| p.frame() < 60)
    }) {
        assert!(Instant::now() < deadline);
        for session in &mut sessions {
            session.network_tick(Duration::from_nanos(16_666_667), Pad::default())?;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    sessions[count - 1].room_action(Event::Leave);
    assert!(sessions[count - 1].multiplayer.client.is_none());
    while sessions.iter().any(|s| s.offline.is_some()) {
        assert!(Instant::now() < deadline);
        for session in &mut sessions {
            session.update_room(Duration::ZERO);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    for (session, expected) in sessions.iter().zip(&solo) {
        assert_eq!(&checksum(&session.game), expected);
    }

    Ok(())
}
