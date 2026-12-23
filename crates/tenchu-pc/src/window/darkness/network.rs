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
    hash.finalize().into()
}

fn load(path: &Path) -> Result<(Game, [u8; 32])> {
    let disc = crate::source::open_disc(path)?;
    let mut hash = Sha256::new();
    for entry in disc.entries(&disc.find("/")?)? {
        hash.update(entry.name);
        hash.update(entry.size.to_le_bytes());
    }
    let mut game = Game::open(disc, None, Box::<tenchu_rfd::Xmv>::default())?;
    game.advance_to_multiplayer()?;
    hash.update(checksum(&game));
    Ok((game, hash.finalize().into()))
}

impl Session {
    pub(super) fn network_view(&self) -> Option<usize> {
        let client = self.multiplayer.client.as_ref()?;
        if !client.running() || self.game.state().mode != 3 {
            return None;
        }
        client
            .assignment
            .as_ref()
            .map(|(slot, _)| usize::from(*slot))
    }

    pub(super) fn network_hud(&self, ctx: &egui::Context) {
        let Some(slot) = self.network_view() else {
            return;
        };
        if self.multiplayer.open || !self.settings.show_hud || self.debug.photo_mode {
            return;
        }
        let player = self.game.state().players[slot];
        let rect = ctx.screen_rect();
        let [x, y, ..] = view::viewport([rect.width() as u32, rect.height() as u32]);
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
        if let Some(game) = self.multiplayer.poll_pair(|_, _| load(&self.path))? {
            self.restore_offline();
            self.offline = Some(Box::new(Offline {
                game: std::mem::replace(&mut self.game, game),
                environment: std::mem::take(&mut self.environment),
                debug: std::mem::take(&mut self.debug),
                inspection: std::mem::take(&mut self.inspection),
                paused: std::mem::take(&mut self.paused),
            }));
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
            let pad = if blocked { Pad::default() } else { pad };
            let Some([one, two]) = client
                .pair
                .as_mut()
                .unwrap()
                .advance(pad, || Ok(checksum(&self.game)))?
            else {
                self.clock.discard_host_backlog();
                break;
            };
            self.game.tick([Some(one), Some(two), None, None])?;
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
            motors[0] = self.game.motors()[slot];
            gains[0] = self.settings.vibration.xbox_gain(self.game.pulses()[slot]);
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
    for coop in [true, false] {
        sessions[0]
            .multiplayer
            .client
            .as_mut()
            .unwrap()
            .launch(None)?;
        let deadline = Instant::now() + Duration::from_secs(100);
        let mut ticks = [0; 2];
        while sessions.iter().any(|s| {
            s.offline.is_none() || s.game.state().mode != 3 || s.game.state().mission_time < 336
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
                } else {
                    tenchu_rfd::fixtures::split_pads(&s, ticks[slot], coop)[slot]
                };
                let done = s.mode == 3 && s.mission_time >= 336;
                let elapsed = if done {
                    Duration::ZERO
                } else {
                    Duration::from_nanos(16_666_667)
                };
                session.network_tick(elapsed, pad)?;
                if let Some(pair) = &session.multiplayer.client.as_ref().unwrap().pair {
                    ticks[slot] = pair.frame() as usize;
                    assert!(ticks[slot] < 2900, "{:?}", session.game.state());
                }
            }
            std::thread::sleep(Duration::from_millis(1));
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
            (3, if coop { 23 } else { 13 }, [0, 1])
        );
        assert_eq!(s.players.map(|p| p.buttons), [1, 8]);
        assert_eq!(s.players.map(|p| p.stick_speed), [2, 2]);
        sessions[1].room_action(Event::Lobby);
        while sessions.iter().any(|s| s.offline.is_some()) {
            assert!(Instant::now() < deadline);
            for session in &mut sessions {
                session.network_tick(Duration::ZERO, Pad::default())?;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(sessions.each_ref().map(|s| checksum(&s.game)), solo);
    }
    Ok(())
}
