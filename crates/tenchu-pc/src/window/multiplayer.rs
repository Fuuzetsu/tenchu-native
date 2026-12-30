pub(super) mod hud;
mod menu;
pub(super) mod waves;
use super::*;
#[cfg(not(target_arch = "wasm32"))]
use crate::netplay::direct::{self, Host};
use crate::netplay::protocol::{Phase, Title};
use crate::netplay::{Client, invite::Invite, protocol::Configuration, rollback::Input};

struct Previous {
    game: Box<Game>,
    options: Options,
    screen: Screen,
    paused: bool,
}

pub(super) struct Multiplayer {
    pub open: bool,
    title: Title,
    pub(super) missions: Vec<(usize, String)>,
    pub client: Option<Client>,
    pub wake: Option<winit::event_loop::EventLoopProxy<()>>,
    pub(super) invite: String,
    direct_since: Option<Instant>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) host: Option<Host>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) host_ip: Option<std::net::Ipv4Addr>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) port: u16,
    url: String,
    pub(super) name: String,
    auto_start: bool,
    outcome: tenchu_core::game::events::Outcome,
    pub names: Vec<String>,
    pub summary: String,
    pub local: usize,
    pub feed: Vec<String>,
    last_log: u64,
    feed_time: Instant,
    pub(super) match_info: Option<tenchu_core::game::arena::Summary>,
    spectating: Option<usize>,
    chat: String,
    pub(super) chat_focus: bool,
    room: String,
    pub(super) configuration: Configuration,
    pub(super) wave_draft: Option<tenchu_assets::darkness::waves::Mission>,
    previous: Option<Previous>,
    pub(super) error: Option<String>,
    restart: u32,
    reset_flags: u32,
    #[cfg(not(target_arch = "wasm32"))]
    reported: Instant,
}

impl Default for Multiplayer {
    fn default() -> Self {
        Self {
            open: false,
            title: Title::Gaisen,
            missions: Vec::new(),
            client: None,
            wake: None,
            invite: String::new(),
            direct_since: None,
            #[cfg(not(target_arch = "wasm32"))]
            host: None,
            #[cfg(not(target_arch = "wasm32"))]
            host_ip: None,
            #[cfg(not(target_arch = "wasm32"))]
            port: 9099,
            url: "ws://127.0.0.1:9099".into(),
            name: "Ninja".into(),
            auto_start: false,
            outcome: Default::default(),
            names: Vec::new(),
            summary: String::new(),
            local: 0,
            feed: Vec::new(),
            last_log: 0,
            feed_time: Instant::now(),
            match_info: None,
            spectating: None,
            chat: String::new(),
            chat_focus: false,
            room: "ninja-party".into(),
            configuration: Configuration::default(),
            wave_draft: None,
            previous: None,
            error: None,
            restart: 0,
            reset_flags: 0,
            #[cfg(not(target_arch = "wasm32"))]
            reported: Instant::now(),
        }
    }
}

pub(super) enum Connection {
    RelayCreate,
    RelayJoin,
    Invite,
    #[cfg(not(target_arch = "wasm32"))]
    Host {
        online: bool,
    },
}

pub(super) enum Event {
    Connect(Connection),
    Leave,
    Close,
    Restart,
    ResetFlags,
    Name,
    Chat,
    Team(u8),
    Spectate(usize),
    Configure,
    Settings,
    Start,
    Lobby,
    Retry,
    Next,
}

impl Multiplayer {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn two_player(title: Title, settings: &crate::settings::Settings) -> Self {
        Self {
            title,
            name: settings.network_name.clone(),
            configuration: Configuration {
                players: 2,
                delay: if matches!(title, Title::Darkness | Title::Kurenai) {
                    4
                } else {
                    2
                },
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn active(&self) -> bool {
        self.open || self.client.is_some()
    }

    pub(super) fn leave(&mut self) {
        self.client = None;
        self.direct_since = None;
        #[cfg(not(target_arch = "wasm32"))]
        self.host.take();
        self.error = None;
        self.names.clear();
        self.summary.clear();
        self.match_info = None;
        self.feed.clear();
        self.last_log = 0;
        self.auto_start = false;
        self.restart = 0;
        self.reset_flags = 0;
        self.open = true;
    }

    pub(super) fn action(
        &mut self,
        event: Event,
        settings: &mut crate::settings::Settings,
        store: &crate::settings::Store,
    ) -> Result<()> {
        match event {
            Event::Team(team) => {
                if let Some(client) = &mut self.client {
                    client.team(team)?;
                }
            }
            Event::Spectate(slot) => {
                self.spectating = Some(slot);
            }
            Event::Chat => {
                if let Some(client) = &mut self.client {
                    client.chat(self.chat.trim().to_owned())?;
                    self.chat.clear();
                    self.chat_focus = true;
                }
            }
            Event::Name => {
                let name = self.name.trim().to_owned();
                if !crate::netplay::protocol::valid_name(&name) {
                    return Err("Use a player name of 1–24 characters".into());
                }
                if let Some(client) = &mut self.client {
                    client.rename(name.clone())?;
                }
                self.name = name.clone();
                settings.network_name = name;
                store.write(settings)?;
            }
            Event::Configure | Event::Settings => {
                if matches!(event, Event::Settings) {
                    self.configuration.simulation =
                        crate::netplay::simulation::Simulation::from_settings(
                            settings,
                            self.configuration.options.character as usize,
                        );
                }
                if let Some(client) = &mut self.client {
                    client.configure(self.configuration.clone())?;
                }
            }
            Event::Start | Event::Retry | Event::Next => {
                if let Some(client) = &mut self.client {
                    let configuration = match event {
                        Event::Start => Some(self.configuration.clone()),
                        Event::Next => {
                            let Some(configuration) = client
                                .lobby
                                .as_ref()
                                .ok_or("Still connecting")?
                                .configuration
                                .next_mission()?
                            else {
                                return client.return_to_lobby();
                            };
                            Some(configuration)
                        }
                        _ => None,
                    };
                    client.launch(configuration)?;
                    self.auto_start = false;
                }
            }
            Event::Lobby => {
                self.auto_start = false;
                if let Some(client) = &mut self.client {
                    client.return_to_lobby()?;
                }
            }
            Event::Close => self.open = false,
            Event::Leave => self.leave(),
            Event::Connect(connection) => {
                if self.client.is_some() {
                    return Ok(());
                }
                self.action(Event::Name, settings, store)?;
                #[cfg(not(target_arch = "wasm32"))]
                let mut host = None;
                let (invite, create) = match connection {
                    Connection::RelayCreate => (None, true),
                    Connection::RelayJoin => (None, false),
                    Connection::Invite => (Some(Invite::parse(&self.invite)?), false),
                    #[cfg(not(target_arch = "wasm32"))]
                    Connection::Host { online } => {
                        let server = Host::start(self.host_ip, self.port, online)?;
                        let invite = server.local;
                        host = Some(server);
                        (Some(invite), true)
                    }
                };
                let (url, room) = match invite {
                    Some(invite) => (invite.url(), invite.room()),
                    None => (self.url.clone(), self.room.trim().to_owned()),
                };
                let proxy = self.wake.clone();
                self.client = Some(Client::connect_for(
                    self.title,
                    &url,
                    room,
                    self.name.clone(),
                    create.then_some(self.configuration.clone()),
                    move || {
                        if let Some(proxy) = &proxy {
                            let _ = proxy.send_event(());
                        }
                    },
                )?);
                self.direct_since = invite.map(|_| Instant::now());
                #[cfg(not(target_arch = "wasm32"))]
                {
                    self.host = host;
                }
                self.error = None;
            }
            Event::Restart | Event::ResetFlags => return Err("Unsupported room command".into()),
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn poll_pair<T>(
        &mut self,
        load: impl FnOnce(Configuration, u16) -> Result<(T, [u8; 32])>,
    ) -> Result<Option<T>> {
        let Some(client) = &mut self.client else {
            return Ok(None);
        };
        if let Some(host) = &mut self.host {
            host.poll();
        }
        if client.lobby.is_none()
            && self
                .direct_since
                .is_some_and(|at| at.elapsed() >= std::time::Duration::from_secs(12))
        {
            return Err(
                "Host did not respond. Check the code and firewall, or try a virtual LAN or relay."
                    .into(),
            );
        }
        let started = client.running();
        let old = client
            .lobby
            .as_ref()
            .map(|l| (l.epoch, l.configuration.clone()));
        let game = client.poll_pair(load)?;
        if game.is_some() {
            self.summary.clear();
            self.open = true;
        }
        if let Some(lobby) = &client.lobby {
            if old.as_ref().is_none_or(|(_, c)| *c != lobby.configuration) {
                self.configuration = lobby.configuration.clone();
            }
            if lobby.phase == Phase::Lobby && old.is_none_or(|(epoch, _)| epoch != lobby.epoch) {
                self.summary.clear();
                self.open = true;
            }
        }
        if !client.running() {
            self.open = true;
        } else if !started {
            self.open = false;
        }
        Ok(game)
    }

    pub fn status(&self) -> serde_json::Value {
        serde_json::json!({"open": self.open, "error": self.error,
            "client": self.client.as_ref().map(Client::status), "arena": self.match_info})
    }
}

impl Application {
    pub(super) fn start_multiplayer(&mut self, launch: crate::netplay::Launch) {
        self.multiplayer.url = launch.relay;
        self.multiplayer.name = launch
            .name
            .unwrap_or_else(|| self.settings.network_name.clone());
        self.multiplayer.auto_start = launch.auto_start;
        self.multiplayer.room = launch.room;
        self.multiplayer.open = true;
        let event = if let Some(configuration) = launch.create {
            self.multiplayer.configuration = configuration;
            Event::Connect(Connection::RelayCreate)
        } else {
            Event::Connect(Connection::RelayJoin)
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
            Event::Restart => {
                self.multiplayer.restart = self.multiplayer.restart.wrapping_add(1).max(1);
                self.multiplayer.open = false;
            }
            Event::ResetFlags => {
                self.multiplayer.reset_flags = self.multiplayer.reset_flags.wrapping_add(1).max(1);
            }
            Event::Leave => {
                self.multiplayer.leave();
                if let Some(previous) = self.multiplayer.previous.take() {
                    self.campaign.game = *previous.game;
                    self.campaign.options = previous.options;
                    self.campaign.screen = previous.screen;
                    self.paused = previous.paused;
                    if let Some(view) = &mut self.view {
                        view.randomizer_player = self
                            .campaign
                            .randomized
                            .as_ref()
                            .map(|r| r.plan.player_model.clone().unwrap_or_default());
                    }
                    self.refresh_multiplayer_view()?;
                }
                self.multiplayer.open = true;
            }
            Event::Connect(connection) => {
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
                if !matches!(connection, Connection::RelayJoin | Connection::Invite) {
                    let config = &mut self.multiplayer.configuration;
                    config.options = self.campaign.options;
                    config.randomizer = self
                        .campaign
                        .randomized
                        .as_ref()
                        .map(|r| r.run.clone().into());
                    if config.randomizer.is_some() {
                        config.arena = Default::default();
                    }
                    self.multiplayer.configuration.simulation =
                        crate::netplay::simulation::Simulation::from_settings(
                            &self.settings,
                            self.campaign.options.character as usize,
                        );
                }
                self.multiplayer.action(
                    Event::Connect(connection),
                    &mut self.settings,
                    &self.settings_store,
                )?;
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
            event => self
                .multiplayer
                .action(event, &mut self.settings, &self.settings_store)?,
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
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(host) = &mut self.multiplayer.host {
                host.poll();
            }
            if client.lobby.is_none()
                && self
                    .multiplayer
                    .direct_since
                    .is_some_and(|at| at.elapsed() >= std::time::Duration::from_secs(12))
            {
                return Err("Host did not respond. Check the code and firewall, or try a virtual LAN or relay.".into());
            }
            let starting = client.rollback.is_none();
            let old_lobby = client.lobby.clone();
            if let Some(previous) = client.poll(&self.assets, &mut self.campaign.game)? {
                if self.multiplayer.previous.is_none() {
                    self.multiplayer.previous = Some(Previous {
                        game: Box::new(previous),
                        options: self.campaign.options,
                        screen: std::mem::replace(&mut self.campaign.screen, Screen::Playing),
                        paused: self.paused,
                    });
                }
                self.multiplayer.restart = 0;
                self.multiplayer.reset_flags = 0;
                self.multiplayer.outcome = Default::default();
                self.multiplayer.spectating = None;
                self.multiplayer.match_info = None;
                self.campaign.screen = Screen::Playing;
                let config = &client.assignment.as_ref().unwrap().1;
                self.campaign.options = match (&config.randomizer, &client.plan) {
                    (Some(run), Some(plan)) => plan.options(run.document.rules.language.game()),
                    _ => config.options,
                };
                if let Some(view) = &mut self.view {
                    view.randomizer_player = client
                        .plan
                        .as_ref()
                        .map(|p| p.player_model.clone().unwrap_or_default());
                }
                self.paused = false;
                self.faulted = false;
                self.fault = None;
                if let Some(frontend) = &mut self.frontend {
                    frontend.leave();
                }
                self.refresh_multiplayer_view()?;
            }
            if let Some(lobby) = &client.lobby {
                if old_lobby
                    .as_ref()
                    .is_none_or(|old| old.configuration != lobby.configuration)
                {
                    self.multiplayer.configuration = lobby.configuration.clone();
                }
                if old_lobby
                    .as_ref()
                    .is_none_or(|old| old.epoch != lobby.epoch || old.phase != lobby.phase)
                    && lobby.phase == Phase::Lobby
                {
                    self.multiplayer.open = true;
                    if self.multiplayer.previous.is_some() {
                        self.campaign.screen = Screen::Launcher;
                        self.campaign.options = lobby.configuration.options;
                        self.controls.clear();
                        if let Some(audio) = &mut self.audio {
                            audio.screen(&self.campaign.screen);
                        }
                    }
                }
                if self.multiplayer.auto_start
                    && lobby.phase == Phase::Lobby
                    && lobby.members.len() == usize::from(lobby.capacity)
                {
                    client.launch(None)?;
                    self.multiplayer.auto_start = false;
                }
            }
            self.multiplayer.names.clone_from(&client.names);
            if let Some(last) = client.history.back()
                && last.sequence != self.multiplayer.last_log
            {
                self.multiplayer.last_log = last.sequence;
                self.multiplayer.feed_time = Instant::now();
                self.multiplayer.feed = client
                    .history
                    .iter()
                    .rev()
                    .take(3)
                    .rev()
                    .map(|entry| {
                        let text = entry.local_label();
                        if text.chars().count() > 90 {
                            format!("{}…", text.chars().take(90).collect::<String>())
                        } else {
                            text
                        }
                    })
                    .collect();
            }
            if self.multiplayer.feed_time.elapsed().as_secs() > 12 {
                self.multiplayer.feed.clear();
            }
            if let Some((slot, _)) = client.assignment {
                self.multiplayer.local = usize::from(slot);
            }
            self.multiplayer.summary = if let Some(r) = &client.rollback {
                let name = client.names.get(r.local).map_or("Ninja", String::as_str);
                let ping = r
                    .session
                    .remote_player_handles()
                    .into_iter()
                    .filter_map(|id| r.session.network_stats(id).ok())
                    .map(|s| s.ping)
                    .max();
                format!(
                    "{} · {name}{}",
                    client.assignment.as_ref().unwrap().1.arena.mode.name(),
                    ping.map_or_else(String::new, |ms| format!(" · {ms} ms"))
                )
            } else {
                "Network lobby · F1 to open".into()
            };
            if starting && client.rollback.is_some() {
                self.multiplayer.open = false;
            }
            if let Some(session) = &mut client.rollback {
                let deadline = Instant::now() + std::time::Duration::from_millis(8);
                for _ in 0..4 {
                    if !session.due()? {
                        break;
                    }
                    self.campaign.game.select_coop_player(session.local)?;
                    let mut input = self.multiplayer_input(
                        client.assignment.as_ref().unwrap().1.simulation.walking,
                    );
                    input.restart = self.multiplayer.restart;
                    input.reset_flags = self.multiplayer.reset_flags;
                    if session.advance(&mut self.campaign.game, input)? {
                        self.multiplayer_spectate(session.local)?;
                        self.present_game_tick();
                    }
                    if Instant::now() >= deadline {
                        break;
                    }
                }
                self.multiplayer_spectate(session.local)?;
                self.multiplayer.match_info = self
                    .campaign
                    .game
                    .roster
                    .arena
                    .as_ref()
                    .map(|s| s.summary.clone());
                let outcome = session.outcome();
                if outcome != self.multiplayer.outcome {
                    self.multiplayer.outcome = outcome;
                    if outcome != tenchu_core::game::events::Outcome::Running {
                        self.multiplayer.open = true;
                        self.controls.clear();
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

    pub(super) fn multiplayer_spectate(&mut self, local: usize) -> Result<()> {
        let game = &mut self.campaign.game;
        let dead = game.roster.get(game.player_actor(local).unwrap()).health <= 0;
        if dead
            && let Some(state) = &game.roster.arena
            && state.summary.settings.spectate
        {
            let valid = |slot: usize| {
                state
                    .summary
                    .players
                    .get(slot)
                    .is_some_and(|p| p.connected && p.alive)
                    && (!state.summary.settings.mode.teams()
                        || state.summary.teammates(local, slot))
            };
            let target = self
                .multiplayer
                .spectating
                .filter(|&slot| valid(slot))
                .or_else(|| (0..game.player_count()).find(|&slot| valid(slot)));
            self.multiplayer.spectating = target;
            if let Some(slot) = target {
                game.select_coop_player(slot)?;
            }
        } else {
            self.multiplayer.spectating = None;
            game.select_coop_player(local)?;
        }
        Ok(())
    }

    pub(super) fn multiplayer_input(&mut self, walking: crate::settings::Walking) -> Input {
        self.controls.take_style_switch();
        if !self.focused
            || self.multiplayer.open
            || self.backgrounded()
            || self.campaign.game.player().health <= 0
        {
            return Input::default();
        }
        let (buttons, magnitude) = if self.navigation_enabled() {
            let buttons = self.controls.relative_buttons();
            let magnitude = if buttons
                & (tenchu_core::input::UP
                    | tenchu_core::input::DOWN
                    | tenchu_core::input::LEFT
                    | tenchu_core::input::RIGHT)
                != 0
            {
                1.0
            } else {
                crate::navigation::stick(
                    self.controls.sticks()[0],
                    self.settings.navigation.deadzone,
                )
                .length()
            };
            (buttons, magnitude)
        } else if walking.enabled {
            self.controls
                .walking_buttons(self.settings.navigation.deadzone)
        } else {
            (self.controls.buttons(), 1.0)
        };
        let walk = walking.enabled
            && crate::walking::requested(
                buttons,
                magnitude,
                walking.threshold,
                self.campaign.game.walking.as_ref().is_some_and(|w| w.held),
            );
        let sheathe = buttons & crate::controls::SHEATHE != 0;
        let bandage = self.controls.bandage();
        let buttons =
            self.navigation_input(buttons) & !(crate::controls::WALK | crate::controls::SHEATHE);
        Input::from(tenchu_core::game::coop::Command {
            buttons,
            navigation: std::mem::take(&mut self.campaign.game.navigation),
            walking: walk,
            sheathe,
            bandage,
            disconnected: false,
        })
    }
}
