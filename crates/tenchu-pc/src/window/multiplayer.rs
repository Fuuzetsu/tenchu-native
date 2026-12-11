use super::*;
use crate::netplay::{Client, protocol::Configuration, rollback::Input};

struct Previous {
    game: Box<Game>,
    options: Options,
    screen: Screen,
    paused: bool,
}

pub(super) struct Multiplayer {
    pub open: bool,
    pub client: Option<Client>,
    pub wake: Option<winit::event_loop::EventLoopProxy<()>>,
    url: String,
    room: String,
    configuration: Configuration,
    previous: Option<Previous>,
    error: Option<String>,
    restart: u32,
    #[cfg(not(target_arch = "wasm32"))]
    reported: Instant,
}

impl Default for Multiplayer {
    fn default() -> Self {
        Self {
            open: false,
            client: None,
            wake: None,
            url: "ws://127.0.0.1:9099".into(),
            room: "ninja-party".into(),
            configuration: Configuration::default(),
            previous: None,
            error: None,
            restart: 0,
            #[cfg(not(target_arch = "wasm32"))]
            reported: Instant::now(),
        }
    }
}

pub(super) enum Event {
    Create,
    Join,
    Leave,
    Close,
    Restart,
}

impl Multiplayer {
    pub fn status(&self) -> serde_json::Value {
        serde_json::json!({"open": self.open, "error": self.error,
            "client": self.client.as_ref().map(Client::status)})
    }

    pub fn show(&mut self, context: &egui::Context) -> Option<Event> {
        if !self.open {
            return None;
        }
        let mut event = None;
        let mut open = true;
        egui::Window::new("Network co-op")
            .id(egui::Id::new("network-coop"))
            .open(&mut open).collapsible(false).resizable(false)
            .default_width(420.0).show(context, |ui| {
                ui.label("Tenchu 1 · one player per device");
                if let Some(client) = &self.client {
                    ui.label(format!("Room: {}", self.room));
                    if let Some((slot, configuration)) = client.assignment {
                        ui.label(format!("You are Player {} · {} players", slot + 1, configuration.players));
                        if let Some(rollback) = &client.rollback {
                            if rollback.session.current_state() == ggrs::SessionState::Running {
                                let ping = rollback.session.remote_player_handles().into_iter()
                                    .filter_map(|id| rollback.session.network_stats(id).ok()).map(|s| s.ping).max();
                                ui.label(ping.map_or_else(|| "Connected".into(), |ms| format!("Connected · {ms} ms ping")));
                                ui.weak("The mission continues while this panel is open.");
                                if !rollback.disconnected.is_empty() {
                                    ui.label(format!("Disconnected players: {}", rollback.disconnected.iter()
                                        .map(|id| (id + 1).to_string()).collect::<Vec<_>>().join(", ")));
                                }
                                let leader = (0..configuration.players).find(|id| !rollback.disconnected.contains(id));
                                if leader == Some(slot) && ui.button("Restart mission for everyone").clicked() {
                                    event = Some(Event::Restart);
                                }
                            } else { ui.label("Synchronizing players…"); }
                        } else {
                            ui.label(format!("Waiting: {} / {} joined · {} ready", client.waiting.0, configuration.players, client.waiting.1));
                            ui.weak("The mission starts when everyone has joined and loaded it.");
                        }
                    } else { ui.label("Connecting to relay…"); }
                    ui.horizontal(|ui| {
                        if ui.button("Return to game").clicked() { event = Some(Event::Close); }
                        if ui.button("Leave room").clicked() { event = Some(Event::Leave); }
                    });
                } else {
                    ui.label("Create a room, then share the relay address and room code.");
                    ui.add_space(6.0);
                    ui.label("Relay address");
                    ui.text_edit_singleline(&mut self.url);
                    ui.label("Room code");
                    ui.text_edit_singleline(&mut self.room);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Players");
                        ui.add(egui::DragValue::new(&mut self.configuration.players).range(2..=crate::netplay::protocol::PLAYER_LIMIT));
                        ui.label("Mission");
                        egui::ComboBox::from_id_salt("coop-mission")
                            .selected_text(if self.configuration.options.mission == 0 { "Training".into() } else { self.configuration.options.mission.to_string() })
                            .show_ui(ui, |ui| {
                                for mission in 0..=10 {
                                    ui.selectable_value(&mut self.configuration.options.mission, mission,
                                        if mission == 0 { "Training".into() } else { format!("Mission {mission}") });
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.label("Character");
                        ui.selectable_value(&mut self.configuration.options.character, 0, "Rikimaru");
                        ui.selectable_value(&mut self.configuration.options.character, 1, "Ayame");
                    });
                    ui.weak("Original T1 combat and items, shared mission, no campaign cinematics. Graphics and camera controls use each device's settings.");
                    ui.horizontal(|ui| {
                        if ui.button("Create room").clicked() { event = Some(Event::Create); }
                        if ui.button("Join room").clicked() { event = Some(Event::Join); }
                    });
                }
                if let Some(error) = &self.error { ui.colored_label(egui::Color32::LIGHT_RED, error); }
            });
        if !open {
            event = Some(Event::Close);
        }
        event
    }
}

impl Application {
    pub(super) fn start_multiplayer(&mut self, launch: crate::netplay::Launch) {
        self.multiplayer.url = launch.relay;
        self.multiplayer.room = launch.room;
        self.multiplayer.open = true;
        let event = if let Some(configuration) = launch.create {
            self.multiplayer.configuration = configuration;
            Event::Create
        } else {
            Event::Join
        };
        self.multiplayer_action(event);
    }

    pub(super) fn multiplayer_action(&mut self, event: Event) {
        let result = self.apply_multiplayer(event);
        if let Err(error) = result {
            self.multiplayer.error = Some(error);
            self.multiplayer.open = true;
        }
        self.controls.clear();
        self.release_pointer();
        self.sync_pause();
        self.update_view();
    }

    fn apply_multiplayer(&mut self, event: Event) -> Result<()> {
        match event {
            Event::Close => self.multiplayer.open = false,
            Event::Restart => {
                self.multiplayer.restart = self.multiplayer.restart.wrapping_add(1).max(1);
                self.multiplayer.open = false;
            }
            Event::Leave => {
                self.multiplayer.client = None;
                self.multiplayer.restart = 0;
                if let Some(previous) = self.multiplayer.previous.take() {
                    self.campaign.game = *previous.game;
                    self.campaign.options = previous.options;
                    self.campaign.screen = previous.screen;
                    self.paused = previous.paused;
                    self.refresh_multiplayer_view()?;
                }
                self.multiplayer.open = true;
            }
            Event::Create | Event::Join => {
                if self.multiplayer.client.is_some() {
                    return Ok(());
                }
                if self.demo.is_some()
                    || self.studio.open
                    || self.studio.testing
                    || self.benchmarks.run.is_some()
                    || self.benchmarks.pending.is_some()
                {
                    return Err("Exit the demo, Studio or benchmark before joining a room".into());
                }
                let proxy = self.multiplayer.wake.clone();
                self.multiplayer.client = Some(Client::connect(
                    &self.multiplayer.url,
                    self.multiplayer.room.trim().to_owned(),
                    matches!(event, Event::Create).then_some(self.multiplayer.configuration),
                    move || {
                        if let Some(proxy) = &proxy {
                            let _ = proxy.send_event(());
                        }
                    },
                )?);
                self.multiplayer.error = None;
                self.menu.open = false;
                self.controls.editor.open = false;
                self.presets.open = false;
                self.randomizer.open = false;
                self.tenchu2.open = false;
                self.trial.open = false;
                self.menu.combat_sounds.open = false;
                self.menu.campaigns.open = false;
                self.finish_recording();
                self.clear_rewind();
            }
        }
        Ok(())
    }

    fn refresh_multiplayer_view(&mut self) -> Result<()> {
        self.debug = crate::debug::Debug::new(&self.campaign.game)?;
        self.orbit = Default::default();
        if let Some(view) = &mut self.view {
            view.reload(&self.campaign.game, &self.settings)?;
        }
        if let Some(audio) = &mut self.audio {
            audio.reload(&self.assets, &self.campaign)?;
            audio.screen(&self.campaign.screen);
        }
        Ok(())
    }

    pub(super) fn advance_multiplayer(&mut self) {
        let Some(mut client) = self.multiplayer.client.take() else {
            return;
        };
        let result = (|| -> Result<()> {
            let starting = client.rollback.is_none();
            if let Some(previous) = client.poll(&self.assets, &mut self.campaign.game)? {
                self.multiplayer.previous = Some(Previous {
                    game: Box::new(previous),
                    options: self.campaign.options,
                    screen: std::mem::replace(&mut self.campaign.screen, Screen::Playing),
                    paused: self.paused,
                });
                self.campaign.options = client.assignment.unwrap().1.options;
                self.paused = false;
                self.faulted = false;
                self.fault = None;
                if let Some(frontend) = &mut self.frontend {
                    frontend.leave();
                }
                self.refresh_multiplayer_view()?;
            }
            if starting && client.rollback.is_some() {
                self.multiplayer.open = false;
            }
            if let Some(session) = &mut client.rollback {
                let deadline = Instant::now() + std::time::Duration::from_millis(8);
                for _ in 0..4 {
                    if !session.due()? {
                        break;
                    }
                    let mut input = self.multiplayer_input();
                    input.restart = self.multiplayer.restart;
                    if session.advance(&mut self.campaign.game, input)? {
                        self.present_game_tick();
                    }
                    if Instant::now() >= deadline {
                        break;
                    }
                }
            }
            Ok(())
        })();
        self.multiplayer.client = Some(client);
        if let Err(error) = result {
            let _ = self.apply_multiplayer(Event::Leave);
            self.multiplayer.error = Some(error);
            self.multiplayer.open = true;
            self.sync_pause();
        }
        #[cfg(target_arch = "wasm32")]
        crate::web::update_snapshot(
            &self.campaign,
            self.is_suspended(),
            self.fault.as_deref().unwrap_or(""),
            self.multiplayer.status(),
        );
        #[cfg(not(target_arch = "wasm32"))]
        if self.multiplayer.reported.elapsed() >= std::time::Duration::from_secs(1) {
            self.multiplayer.reported = Instant::now();
            #[cfg(target_os = "android")]
            let path = crate::android::data_dir()
                .ok()
                .map(|p| p.join("network-status.json"));
            #[cfg(not(target_os = "android"))]
            let path = std::env::var_os("TENCHU_NETWORK_STATUS").map(std::path::PathBuf::from);
            if let Some(path) = path {
                let status = serde_json::json!({"network": self.multiplayer.status(),
                    "tick": self.campaign.game.tick, "focused": self.focused,
                    "player": self.campaign.game.selected_player(),
                    "position": self.campaign.game.player().position.to_array()});
                if let Ok(bytes) = serde_json::to_vec(&status) {
                    let _ = crate::storage::atomic_write(&path, &bytes);
                }
            }
        }
    }

    fn multiplayer_input(&mut self) -> Input {
        self.controls.take_style_switch();
        if !self.focused || self.multiplayer.open || self.backgrounded() {
            return Input::default();
        }
        let buttons = if self.navigation_enabled() {
            self.controls.relative_buttons()
        } else {
            self.controls.buttons()
        };
        let buttons =
            self.navigation_input(buttons) & !(crate::controls::WALK | crate::controls::SHEATHE);
        Input::from(tenchu_core::game::coop::Command {
            buttons,
            navigation: std::mem::take(&mut self.campaign.game.navigation),
            walking: false,
        })
    }
}
