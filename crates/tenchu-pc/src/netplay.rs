pub mod protocol;
#[cfg(not(target_arch = "wasm32"))]
pub mod relay;
pub mod rollback;
pub mod simulation;
mod transport;

use protocol::{ClientMessage, Configuration, Lobby, Phase, ServerMessage};
use tenchu_assets::{Result, game::GameAssets};
use tenchu_core::game::Game;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

pub struct Launch {
    pub relay: String,
    pub room: String,
    pub create: Option<Configuration>,
    pub name: Option<String>,
    pub auto_start: bool,
}

pub struct Client {
    link: transport::SharedLink,
    pub id: Option<u16>,
    pub lobby: Option<Lobby>,
    pub names: Vec<String>,
    pub history: std::collections::VecDeque<protocol::LogEntry>,
    failed_load: Option<u32>,
    pub assignment: Option<(u16, Configuration)>,
    pub waiting: (u16, u16),
    pub rollback: Option<rollback::Rollback>,
}

impl Client {
    pub fn status(&self) -> serde_json::Value {
        let session = self.rollback.as_ref().map(|r| {
            let checksums: std::collections::BTreeMap<_, _> = r
                .metrics
                .checksums
                .iter()
                .filter(|(frame, _)| **frame <= r.session.confirmed_frame())
                .map(|(frame, hash)| (*frame, format!("{hash:032x}")))
                .collect();
            serde_json::json!({
                "running": r.session.current_state() == ggrs::SessionState::Running,
                "frame": r.session.current_frame(), "confirmed": r.session.confirmed_frame(),
                "ping_ms": r.session.remote_player_handles().into_iter()
                    .filter_map(|id| r.session.network_stats(id).ok()).map(|s| s.ping).max(),
                "disconnected": r.disconnected, "interrupted": r.interrupted, "checksums": checksums,
                "rollbacks": r.metrics.rollbacks, "replayed_ticks": r.metrics.replayed_ticks,
                "prediction_stalls": r.metrics.prediction_stalls,
                "longest_rollback": r.metrics.longest_rollback,
                "maximum_update_ms": r.metrics.maximum_update_ms,
                "maximum_restore_ms": r.metrics.maximum_restore_ms,
                "maximum_save_ms": r.metrics.maximum_save_ms,
            })
        });
        serde_json::json!({"slot": self.assignment.map(|(s, _)| s),
            "players": self.assignment.map(|(_, c)| c.players), "joined": self.waiting.0,
            "ready": self.waiting.1, "session": session,
            "id": self.id, "lobby": self.lobby, "names": self.names, "history": self.history})
    }

    pub fn connect(
        url: &str,
        room: String,
        name: String,
        create: Option<Configuration>,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self> {
        Ok(Self {
            link: transport::Link::connect(url, room, name, create, wake)?,
            id: None,
            lobby: None,
            names: Vec::new(),
            history: Default::default(),
            failed_load: None,
            assignment: None,
            waiting: (0, 0),
            rollback: None,
        })
    }

    pub fn configure(&mut self, configuration: Configuration) -> Result<()> {
        configuration.validate()?;
        let epoch = self
            .lobby
            .as_ref()
            .ok_or("Still connecting to the room")?
            .epoch;
        self.link.borrow_mut().send(&ClientMessage::Configure {
            epoch,
            configuration,
        })
    }

    pub fn launch(&mut self, configuration: Option<Configuration>) -> Result<()> {
        let epoch = self
            .lobby
            .as_ref()
            .ok_or("Still connecting to the room")?
            .epoch;
        self.link.borrow_mut().send(&ClientMessage::Launch {
            epoch,
            configuration,
        })
    }

    pub fn return_to_lobby(&mut self) -> Result<()> {
        let epoch = self
            .lobby
            .as_ref()
            .ok_or("Still connecting to the room")?
            .epoch;
        self.link
            .borrow_mut()
            .send(&ClientMessage::Return { epoch })
    }

    pub fn team(&mut self, team: u8) -> Result<()> {
        let epoch = self.lobby.as_ref().ok_or("Not joined yet")?.epoch;
        self.link
            .borrow_mut()
            .send(&ClientMessage::Team { epoch, team })
    }

    pub fn chat(&mut self, message: String) -> Result<()> {
        if !protocol::valid_chat(&message) {
            return Err("Chat messages must be 1–240 characters".into());
        }
        self.link.borrow_mut().send(&ClientMessage::Chat(message))
    }

    pub fn rename(&mut self, name: String) -> Result<()> {
        if !protocol::valid_name(&name) {
            return Err("Use a player name of 1–24 characters".into());
        }
        self.link.borrow_mut().send(&ClientMessage::Rename(name))
    }

    /// Every mission has a fresh input epoch and a complete initial-state check.
    pub fn poll(
        &mut self,
        assets: &GameAssets<crate::source::DiscSource>,
        game: &mut Game,
    ) -> Result<Option<Game>> {
        let events: Vec<_> = {
            let mut link = self.link.borrow_mut();
            link.poll()?;
            link.events.drain(..).collect()
        };
        for event in events {
            match event {
                ServerMessage::Welcome { id, history } => {
                    self.id = Some(id);
                    self.history = history.into();
                }
                ServerMessage::Log(entry) => {
                    if self
                        .history
                        .back()
                        .is_none_or(|old| old.sequence < entry.sequence)
                    {
                        self.history.push_back(entry);
                    }
                    while self.history.len() > 100 {
                        self.history.pop_front();
                    }
                }
                ServerMessage::Lobby(lobby) => {
                    if self
                        .lobby
                        .as_ref()
                        .is_none_or(|old| old.epoch != lobby.epoch)
                    {
                        self.rollback = None;
                        self.assignment = None;
                    }
                    self.waiting = (
                        lobby.members.len() as u16,
                        lobby.members.iter().filter(|m| m.ready).count() as u16,
                    );
                    for (slot, id) in lobby.roster.iter().enumerate() {
                        if let Some(member) = lobby.members.iter().find(|m| m.id == *id)
                            && slot < self.names.len()
                        {
                            self.names[slot] = member.name.clone();
                        }
                    }
                    self.lobby = Some(lobby);
                }
                ServerMessage::Start { epoch } => {
                    if self.lobby.as_ref().is_none_or(|l| l.epoch != epoch) {
                        continue;
                    }
                    let (slot, configuration) =
                        self.assignment.ok_or("Relay started an unloaded mission")?;
                    if self.rollback.is_some() {
                        return Err("Relay started a session twice".into());
                    }
                    self.rollback = Some(rollback::Rollback::new(
                        configuration,
                        slot,
                        transport::Socket(self.link.clone(), epoch),
                        game,
                    )?);
                    game.select_coop_player(usize::from(slot))?;
                }
                ServerMessage::Left { epoch, slot } => {
                    if self.lobby.as_ref().is_some_and(|l| l.epoch == epoch)
                        && let Some(session) = &mut self.rollback
                    {
                        session.disconnect(slot)?;
                    }
                }
                ServerMessage::Rejected(reason) => return Err(reason),
                ServerMessage::Packet { .. } | ServerMessage::Pulse | ServerMessage::Pong(_) => {}
            }
        }
        let mut loaded = None;
        if let Some(lobby) = &self.lobby
            && lobby.phase == Phase::Loading
            && self.assignment.is_none()
            && self.failed_load != Some(lobby.epoch)
        {
            let configuration = lobby.configuration;
            let slot = lobby
                .roster
                .iter()
                .position(|id| Some(*id) == self.id)
                .ok_or("Mission roster is missing this player")? as u16;
            #[cfg(target_arch = "wasm32")]
            crate::web::prepare_language(
                assets,
                configuration.options.language.unwrap_or_default(),
            );
            #[cfg(target_arch = "wasm32")]
            if !crate::web::mission_ready(configuration.options.language.unwrap_or_default())? {
                return Ok(None);
            }
            let mission = (|| -> Result<Game> {
                let mut mission = configuration.options.load_equipped(
                    assets,
                    configuration.seed,
                    configuration.inventory,
                )?;
                configuration.simulation.apply(&mut mission, assets)?;
                mission.enable_coop(usize::from(configuration.players))?;
                mission.roster.coop_rules = Some(configuration.coop);
                mission.configure_arena(configuration.arena)?;
                let snapshot =
                    rollback::capture(&mut mission, &mut crate::rewind::Recorder::default())?;
                self.link.borrow_mut().send(&ClientMessage::Ready {
                    epoch: lobby.epoch,
                    checksum: rollback::fingerprint(&snapshot)?,
                })?;
                mission.select_coop_player(usize::from(slot))?;
                Ok(mission)
            })();
            match mission {
                Ok(mission) => {
                    self.names = lobby
                        .roster
                        .iter()
                        .map(|id| {
                            lobby
                                .members
                                .iter()
                                .find(|m| m.id == *id)
                                .map_or_else(|| "Ninja".into(), |m| m.name.clone())
                        })
                        .collect();
                    loaded = Some(std::mem::replace(game, mission));
                    self.assignment = Some((slot, configuration));
                }
                Err(reason) => {
                    self.failed_load = Some(lobby.epoch);
                    self.link.borrow_mut().send(&ClientMessage::LoadFailed {
                        epoch: lobby.epoch,
                        reason,
                    })?;
                }
            }
        }
        if let Some(session) = &mut self.rollback {
            session.poll()?;
        }
        Ok(loaded)
    }

    pub fn close(&mut self) {
        self.link.borrow_mut().close();
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.close();
    }
}
