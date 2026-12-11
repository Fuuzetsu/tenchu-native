use super::protocol::Configuration;
use crate::rewind::{Recorder, Snapshot};
use ggrs::{GgrsRequest, InputStatus, PlayerType, SessionBuilder, SessionState};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::Arc, time::Duration};
use tenchu_assets::Result;
use tenchu_core::{
    game::{
        Game,
        coop::Command,
        navigation::{Navigation, Viewpoint},
    },
    math::Position,
};
use web_time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Input {
    pub buttons: u16,
    pub heading: Option<i16>,
    pub aim: Option<i16>,
    pub camera: Option<[i32; 6]>,
    pub walking: bool,
    pub sheathe: bool,
    pub bandage: bool,
    pub restart: u32,
    pub reset_flags: u32,
}

impl Input {
    pub fn command(self) -> Result<Command> {
        if self
            .camera
            .is_some_and(|v| v.iter().any(|n| n.unsigned_abs() > 10_000_000))
        {
            return Err("Invalid network camera position".into());
        }
        Ok(Command {
            buttons: self.buttons,
            navigation: Navigation {
                heading: self.heading,
                aim_pitch: self.aim,
                camera: self.camera.map(|v| Viewpoint {
                    position: Position::new(v[0], v[1], v[2]),
                    target: Position::new(v[3], v[4], v[5]),
                }),
            },
            walking: self.walking,
            sheathe: self.sheathe,
            bandage: self.bandage,
            disconnected: false,
        })
    }
}

impl From<Command> for Input {
    fn from(command: Command) -> Self {
        let camera = command.navigation.camera.map(|v| {
            [
                v.position.x,
                v.position.y,
                v.position.z,
                v.target.x,
                v.target.y,
                v.target.z,
            ]
        });
        Self {
            buttons: command.buttons,
            heading: command.navigation.heading,
            aim: command.navigation.aim_pitch,
            camera,
            walking: command.walking,
            sheathe: command.sheathe,
            bandage: command.bandage,
            restart: 0,
            reset_flags: 0,
        }
    }
}

pub struct Predictor;
impl ggrs::InputPredictor<Input> for Predictor {
    fn predict(previous: Input) -> Input {
        previous
    }
}

pub struct Checkpoint {
    game: Arc<Snapshot>,
    restarts: Vec<u32>,
    flag_resets: Vec<u32>,
}

pub struct Config;
impl ggrs::Config for Config {
    type Input = Input;
    type InputPredictor = Predictor;
    type State = Arc<Checkpoint>;
    type Address = u16;
}

#[derive(Default, Clone, Debug, Serialize)]
pub struct Metrics {
    pub frames: u64,
    pub rollbacks: u64,
    pub replayed_ticks: u64,
    pub prediction_stalls: u64,
    pub longest_rollback: u32,
    pub maximum_update_ms: f64,
    pub maximum_restore_ms: f64,
    pub maximum_save_ms: f64,
    pub checksums: BTreeMap<i32, u128>,
}

pub struct Rollback {
    pub session: ggrs::P2PSession<Config>,
    pub local: usize,
    #[cfg(not(target_arch = "wasm32"))]
    capture: Option<crate::recording::network::Capture>,
    pub metrics: Metrics,
    recorder: Recorder,
    initial: Arc<Snapshot>,
    restarts: Vec<u32>,
    flag_resets: Vec<u32>,
    accumulator: Duration,
    last_update: Instant,
    wait: u32,
    pub disconnected: Vec<u16>,
    pub interrupted: Vec<u16>,
    outcomes: BTreeMap<i32, tenchu_core::game::events::Outcome>,
}

pub fn capture(game: &mut Game, recorder: &mut Recorder) -> Result<Snapshot> {
    game.select_coop_player(0)?;
    recorder.begin();
    game.capture(recorder)?;
    recorder.finish()
}

pub fn fingerprint(snapshot: &Snapshot) -> Result<[u8; 32]> {
    Ok(Sha256::digest(snapshot.bytes()?).into())
}

impl Rollback {
    pub fn new(
        configuration: Configuration,
        local: u16,
        socket: impl ggrs::NonBlockingSocket<u16> + 'static,
        game: &mut Game,
    ) -> Result<Self> {
        configuration.validate()?;
        if usize::from(configuration.players) != game.player_count()
            || local >= configuration.players
        {
            return Err("Rollback player count does not match the shared mission".into());
        }
        let mut builder = SessionBuilder::<Config>::new()
            .with_num_players(usize::from(configuration.players))
            .map_err(|e| e.to_string())?
            .with_fps(30)
            .map_err(|e| e.to_string())?
            .with_input_delay(usize::from(configuration.delay))
            .with_max_prediction_window(usize::from(configuration.prediction))
            .with_disconnect_notify_delay(Duration::from_secs(2))
            .with_disconnect_timeout(Duration::from_secs(10))
            .with_desync_detection_mode(ggrs::DesyncDetection::On { interval: 30 });
        for slot in 0..configuration.players {
            let kind = if slot == local {
                PlayerType::Local
            } else {
                PlayerType::Remote(slot)
            };
            builder = builder
                .add_player(kind, usize::from(slot))
                .map_err(|e| e.to_string())?;
        }
        let mut recorder = Recorder::default();
        let initial = Arc::new(capture(game, &mut recorder)?);
        Ok(Self {
            session: builder
                .start_p2p_session(socket)
                .map_err(|e| e.to_string())?,
            local: usize::from(local),
            #[cfg(not(target_arch = "wasm32"))]
            capture: None,
            recorder,
            initial,
            metrics: Metrics::default(),
            restarts: vec![0; usize::from(configuration.players)],
            flag_resets: vec![0; usize::from(configuration.players)],
            accumulator: Duration::ZERO,
            last_update: Instant::now(),
            wait: 0,
            disconnected: Vec::new(),
            interrupted: Vec::new(),
            outcomes: BTreeMap::new(),
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_recording(
        &mut self,
        configuration: Configuration,
        names: &[String],
    ) -> Result<()> {
        self.capture = crate::recording::network::Capture::new(configuration, names)?;
        Ok(())
    }

    pub fn outcome(&self) -> tenchu_core::game::events::Outcome {
        self.outcomes
            .range(..=self.session.confirmed_frame())
            .next_back()
            .map_or(Default::default(), |(_, outcome)| *outcome)
    }

    pub fn poll(&mut self) -> Result<()> {
        self.session.poll_remote_clients();
        for event in self.session.events() {
            match event {
                ggrs::GgrsEvent::DesyncDetected { frame, addr, .. } => {
                    return Err(format!(
                        "Multiplayer state mismatch at tick {frame} with player {}",
                        addr + 1
                    ));
                }
                ggrs::GgrsEvent::WaitRecommendation { skip_frames } => {
                    self.wait = self.wait.max(skip_frames.min(3));
                }
                ggrs::GgrsEvent::NetworkInterrupted { addr, .. } => {
                    if !self.interrupted.contains(&addr) {
                        self.interrupted.push(addr);
                    }
                }
                ggrs::GgrsEvent::NetworkResumed { addr } => {
                    self.interrupted.retain(|id| *id != addr)
                }
                ggrs::GgrsEvent::Disconnected { addr } if !self.disconnected.contains(&addr) => {
                    self.disconnected.push(addr);
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn due(&mut self) -> Result<bool> {
        self.poll()?;
        let now = Instant::now();
        self.accumulator = (self.accumulator + now.duration_since(self.last_update))
            .min(Duration::from_millis(250));
        self.last_update = now;
        if self.session.current_state() != SessionState::Running {
            self.accumulator = Duration::ZERO;
            return Ok(false);
        }
        let seconds = if self.session.frames_ahead() > 0 {
            1.1 / 30.0
        } else {
            1.0 / 30.0
        };
        let tick = Duration::from_secs_f64(seconds);
        if self.accumulator < tick {
            return Ok(false);
        }
        self.accumulator -= tick;
        if self.wait > 0 {
            self.wait -= 1;
            return Ok(false);
        }
        Ok(true)
    }

    pub fn fraction(&self) -> f32 {
        (self.accumulator.as_secs_f32() * 30.0).clamp(0.0, 1.0)
    }

    pub fn advance(&mut self, game: &mut Game, input: Input) -> Result<bool> {
        self.poll()?;
        if self.session.current_state() != SessionState::Running {
            return Ok(false);
        }
        self.session
            .add_local_input(self.local, input)
            .map_err(|e| e.to_string())?;
        let before = self.session.current_frame();
        let requests = match self.session.advance_frame() {
            Ok(requests) => requests,
            Err(ggrs::GgrsError::PredictionThreshold) => {
                self.metrics.prediction_stalls += 1;
                self.accumulator = Duration::ZERO;
                return Ok(false);
            }
            Err(error) => return Err(error.to_string()),
        };
        let start = Instant::now();
        let present = self.session.current_frame();
        let mut replaying = 0;
        #[cfg(not(target_arch = "wasm32"))]
        let mut recording_frame = before;
        for request in requests {
            match request {
                GgrsRequest::SaveGameState { cell, frame } => {
                    self.outcomes.insert(frame, game.events.outcome);
                    while self.outcomes.len() > 120 {
                        self.outcomes.pop_first();
                    }
                    let begin = Instant::now();
                    let snapshot = Arc::new(capture(game, &mut self.recorder)?);
                    let checksum = if frame % 30 == 0 {
                        let hash = fingerprint(&snapshot)?;
                        #[cfg(not(target_arch = "wasm32"))]
                        if let Some(capture) = &mut self.capture {
                            capture.checksum(frame as usize, hash);
                        }
                        let checksum = u128::from_le_bytes(hash[..16].try_into().unwrap());
                        self.metrics.checksums.insert(frame, checksum);
                        while self.metrics.checksums.len() > 64 {
                            self.metrics.checksums.pop_first();
                        }
                        Some(checksum)
                    } else {
                        None
                    };
                    cell.save(
                        frame,
                        Some(Arc::new(Checkpoint {
                            game: snapshot,
                            restarts: self.restarts.clone(),
                            flag_resets: self.flag_resets.clone(),
                        })),
                        checksum,
                    );
                    self.metrics.maximum_save_ms = self
                        .metrics
                        .maximum_save_ms
                        .max(begin.elapsed().as_secs_f64() * 1000.0);
                }
                GgrsRequest::LoadGameState { cell, frame } => {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        recording_frame = frame;
                    }
                    self.outcomes.retain(|&tick, _| tick <= frame);
                    let begin = Instant::now();
                    let checkpoint = cell.load().ok_or("Missing rollback checkpoint")?;
                    self.restarts.clone_from(&checkpoint.restarts);
                    self.flag_resets.clone_from(&checkpoint.flag_resets);
                    let mut restored: Game = checkpoint.game.decode()?;
                    restored.reuse_scene(game);
                    *game = restored;
                    self.metrics.maximum_restore_ms = self
                        .metrics
                        .maximum_restore_ms
                        .max(begin.elapsed().as_secs_f64() * 1000.0);
                    self.metrics.rollbacks += 1;
                    self.metrics.longest_rollback = self
                        .metrics
                        .longest_rollback
                        .max(present.saturating_sub(frame + 1) as u32);
                    replaying = present.saturating_sub(frame + 1);
                }
                GgrsRequest::AdvanceFrame { inputs } => {
                    let restart = inputs.iter().enumerate().any(|(slot, (input, status))| {
                        *status != InputStatus::Disconnected
                            && input.restart != 0
                            && input.restart != self.restarts[slot]
                    });
                    let reset_flags = inputs.iter().enumerate().any(|(slot, (input, status))| {
                        *status != InputStatus::Disconnected
                            && input.reset_flags != 0
                            && input.reset_flags != self.flag_resets[slot]
                    });
                    for (slot, (input, _)) in inputs.iter().enumerate() {
                        self.restarts[slot] = input.restart;
                        self.flag_resets[slot] = input.reset_flags;
                    }
                    if restart {
                        *game = self.initial.decode()?;
                    }
                    if reset_flags {
                        game.reset_arena_flags();
                    }
                    let commands = inputs
                        .into_iter()
                        .map(|(input, status)| {
                            if status == InputStatus::Disconnected {
                                Ok(Command {
                                    disconnected: true,
                                    ..Default::default()
                                })
                            } else {
                                input.command()
                            }
                        })
                        .collect::<Result<Vec<_>>>()?;
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        if let Some(capture) = &mut self.capture {
                            capture.frame(
                                recording_frame as usize,
                                crate::recording::network::Frame {
                                    commands: commands.clone(),
                                    restart,
                                    reset_flags,
                                },
                            );
                        }
                        recording_frame += 1;
                    }
                    game.step_coop(&commands)?;
                    if replaying > 0 {
                        self.metrics.replayed_ticks += 1;
                        replaying -= 1;
                    }
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(capture) = &mut self.capture {
            capture.flush(self.session.confirmed_frame())?;
        }
        game.select_coop_player(self.local)?;
        let advanced = self.session.current_frame() > before;
        if advanced {
            self.metrics.frames += 1;
        } else {
            self.metrics.prediction_stalls += 1;
            self.accumulator = Duration::ZERO;
        }
        self.metrics.maximum_update_ms = self
            .metrics
            .maximum_update_ms
            .max(start.elapsed().as_secs_f64() * 1000.0);
        Ok(advanced)
    }

    pub fn disconnect(&mut self, slot: u16) -> Result<()> {
        if !self.disconnected.contains(&slot) {
            self.session
                .disconnect_player(usize::from(slot))
                .map_err(|e| e.to_string())?;
            self.disconnected.push(slot);
        }
        Ok(())
    }
}
