//! Source-task games exchange confirmed controller inputs during loading, menus
//! and gameplay. Unlike the Gaisen mission runner, these can cross boundaries
//! where a full rewind snapshot is unavailable.
use super::{
    Client,
    protocol::{Configuration, Title},
    transport::Socket,
};
use ggrs::{GgrsEvent, GgrsRequest, InputStatus, PlayerType, SessionBuilder, SessionState};
use std::time::Duration;
use tenchu_assets::Result;

#[derive(Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Input {
    pad: tenchu_rfd::Pad,
    check: u64,
}

struct Config;
impl ggrs::InputPredictor<Input> for Config {
    fn predict(previous: Input) -> Input {
        previous
    }
}
impl ggrs::Config for Config {
    type Input = Input;
    type InputPredictor = Config;
    type Address = u16;
    type State = ();
}

pub struct Pair {
    session: ggrs::P2PSession<Config>,
    local: usize,
    queued: Option<u16>,
    presses: u16,
}

impl Client {
    pub fn poll_pair<T>(
        &mut self,
        load: impl FnOnce(Configuration, u16) -> Result<(T, [u8; 32])>,
    ) -> Result<Option<T>> {
        self.poll_room(|client, epoch| {
            let (slot, configuration) = client
                .assignment
                .clone()
                .ok_or("Relay started an unloaded game")?;
            if client.pair.is_some() {
                return Err("Relay started a session twice".into());
            }
            client.pair = Some(Pair::new(
                client.title,
                slot,
                configuration,
                Socket(client.link.clone(), epoch),
            )?);
            Ok(())
        })?;
        if let Some(pair) = &mut self.pair {
            pair.session.poll_remote_clients();
            if pair
                .session
                .events()
                .any(|event| matches!(event, GgrsEvent::Disconnected { .. }))
            {
                return Err("Lost connection to another player".into());
            }
        }
        self.prepare(|config, slot| load(config, slot).map(Some))
    }
}

impl Pair {
    fn new(title: Title, slot: u16, configuration: Configuration, socket: Socket) -> Result<Self> {
        let rate = match title {
            Title::Darkness | Title::Kurenai => 60,
            Title::Tenchu2 | Title::Taizen => 30,
            Title::Gaisen => return Err("Gaisen uses rollback sessions".into()),
        };
        let mut builder = SessionBuilder::<Config>::new()
            .with_num_players(usize::from(configuration.players))
            .map_err(|e| e.to_string())?
            .with_fps(rate)
            .map_err(|e| e.to_string())?
            .with_input_delay(usize::from(configuration.delay))
            .with_max_prediction_window(0)
            .with_disconnect_notify_delay(Duration::from_secs(2))
            .with_disconnect_timeout(Duration::from_secs(15));
        for player in 0..configuration.players {
            let kind = if player == slot {
                PlayerType::Local
            } else {
                PlayerType::Remote(player)
            };
            builder = builder
                .add_player(kind, usize::from(player))
                .map_err(|e| e.to_string())?;
        }
        Ok(Self {
            session: builder
                .start_p2p_session(socket)
                .map_err(|e| e.to_string())?,
            local: usize::from(slot),
            queued: None,
            presses: 0,
        })
    }

    pub fn running(&self) -> bool {
        self.session.current_state() == SessionState::Running
    }

    pub fn frame(&self) -> i32 {
        self.session.current_frame()
    }

    pub fn advance(
        &mut self,
        pad: tenchu_rfd::Pad,
        check: impl FnOnce() -> Result<[u8; 32]>,
    ) -> Result<Option<[tenchu_rfd::Pad; 2]>> {
        self.advance_players(pad, check)?
            .map(|pads| {
                pads.try_into()
                    .map_err(|_| "Expected a two-player room".into())
            })
            .transpose()
    }

    pub fn advance_players(
        &mut self,
        mut pad: tenchu_rfd::Pad,
        check: impl FnOnce() -> Result<[u8; 32]>,
    ) -> Result<Option<Vec<tenchu_rfd::Pad>>> {
        if !self.running() {
            return Ok(None);
        }
        let frame = self.frame();
        if let Some(sent) = self.queued {
            // Preserve new taps during a stall without stretching a sent one
            // over an extra tick when the player releases the button.
            self.presses |= pad.buttons & !sent;
        } else {
            pad.buttons |= std::mem::take(&mut self.presses);
            let check = if frame % 30 == 0 {
                u64::from_le_bytes(check()?[..8].try_into().unwrap())
            } else {
                0
            };
            self.session
                .add_local_input(self.local, Input { pad, check })
                .map_err(|e| e.to_string())?;
            self.queued = Some(pad.buttons);
        }
        let requests = self.session.advance_frame().map_err(|e| e.to_string())?;
        if requests.is_empty() {
            return Ok(None);
        }
        let [GgrsRequest::AdvanceFrame { inputs }] = requests.as_slice() else {
            return Err("Unexpected rewind request during lockstep play".into());
        };
        if inputs
            .iter()
            .any(|(_, status)| *status != InputStatus::Confirmed)
        {
            return Err("A player disconnected".into());
        }
        if inputs
            .iter()
            .any(|(input, _)| input.check != inputs[0].0.check)
        {
            return Err(format!(
                "Game states differ at network frame {frame}. Return to the lobby and check that all discs match."
            ));
        }
        self.queued = None;
        Ok(Some(inputs.iter().map(|(input, _)| input.pad).collect()))
    }
}
