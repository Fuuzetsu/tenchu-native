pub mod protocol;
#[cfg(not(target_arch = "wasm32"))]
pub mod relay;
pub mod rollback;
mod transport;

use protocol::{ClientMessage, Configuration, ServerMessage};
use tenchu_assets::{Result, game::GameAssets};
use tenchu_core::game::Game;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

pub struct Launch {
    pub relay: String,
    pub room: String,
    pub create: Option<Configuration>,
}

pub struct Client {
    link: transport::SharedLink,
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
                "disconnected": r.disconnected, "checksums": checksums,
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
            "ready": self.waiting.1, "session": session})
    }

    pub fn connect(
        url: &str,
        room: String,
        create: Option<Configuration>,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self> {
        Ok(Self {
            link: transport::Link::connect(url, room, create, wake)?,
            assignment: None,
            waiting: (0, 0),
            rollback: None,
        })
    }

    /// Loads the same mission locally on each platform, then verifies its complete
    /// initial state before any peer begins transmitting game inputs.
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
        let mut loaded = None;
        for event in events {
            match event {
                ServerMessage::Welcome {
                    slot,
                    configuration,
                } => {
                    #[cfg(target_arch = "wasm32")]
                    crate::web::prepare_language(
                        assets,
                        configuration.options.language.unwrap_or_default(),
                    );
                    #[cfg(target_arch = "wasm32")]
                    if !crate::web::mission_ready(
                        configuration.options.language.unwrap_or_default(),
                    )? {
                        self.assignment = Some((slot, configuration));
                        self.link
                            .borrow_mut()
                            .events
                            .push_front(ServerMessage::Welcome {
                                slot,
                                configuration,
                            });
                        continue;
                    }
                    let mut inventory = [0; 20];
                    inventory[..4].copy_from_slice(&[255, 10, 5, 2]);
                    let mut mission = configuration.options.load_equipped(
                        assets,
                        configuration.seed,
                        inventory,
                    )?;
                    mission.enable_coop(usize::from(configuration.players))?;
                    let snapshot =
                        rollback::capture(&mut mission, &mut crate::rewind::Recorder::default())?;
                    self.link
                        .borrow_mut()
                        .send(&ClientMessage::Ready(rollback::fingerprint(&snapshot)?))?;
                    mission.select_coop_player(usize::from(slot))?;
                    loaded = Some(std::mem::replace(game, mission));
                    self.assignment = Some((slot, configuration));
                }
                ServerMessage::Waiting { joined, ready } => self.waiting = (joined, ready),
                ServerMessage::Start => {
                    let (slot, configuration) = self
                        .assignment
                        .ok_or("Relay started an unassigned session")?;
                    if self.rollback.is_some() {
                        return Err("Relay started a session twice".into());
                    }
                    self.rollback = Some(rollback::Rollback::new(
                        configuration,
                        slot,
                        transport::Socket(self.link.clone()),
                        game,
                    )?);
                    game.select_coop_player(usize::from(slot))?;
                }
                ServerMessage::Left(slot) => {
                    if let Some(session) = &mut self.rollback {
                        session.disconnect(slot)?;
                    }
                }
                ServerMessage::Rejected(reason) => return Err(reason),
                ServerMessage::Packet { .. } | ServerMessage::Pulse => {}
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
