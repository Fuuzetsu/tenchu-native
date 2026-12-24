#[cfg(test)]
mod tests;

use super::protocol::{self, ClientMessage, Configuration, ServerMessage};
use std::{
    collections::BTreeMap,
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};
use tenchu_assets::Result;
use tungstenite::{Message, WebSocket};

#[derive(Clone, Copy, Default)]
pub struct Faults {
    /// Delay for each relayed packet, so 100 ms gives about 200 ms peer RTT.
    pub latency_ms: u32,
    pub jitter_ms: u32,
    pub loss_percent: u32,
}

struct Peer {
    sender: SyncSender<ServerMessage>,
    failed: Arc<AtomicBool>,
    name: String,
    team: u8,
    ready: Option<[u8; 32]>,
    ping_ms: Option<u64>,
}

struct Room {
    title: protocol::Title,
    configuration: Configuration,
    build: String,
    peers: Vec<Option<Peer>>,
    phase: protocol::Phase,
    epoch: u32,
    roster: Vec<u16>,
    notice: Option<String>,
    changed: Instant,
    reported: Instant,
    history: std::collections::VecDeque<protocol::LogEntry>,
    sequence: u64,
}

impl Room {
    fn log(&mut self, name: Option<String>, text: String) {
        self.sequence += 1;
        let entry = protocol::LogEntry {
            sequence: self.sequence,
            utc_ms: chrono::Utc::now().timestamp_millis(),
            name,
            text,
        };
        self.history.push_back(entry.clone());
        while self.history.len() > 48 {
            self.history.pop_front();
        }
        self.broadcast(|| ServerMessage::Log(entry.clone()));
    }

    fn broadcast(&self, message: impl Fn() -> ServerMessage) {
        for peer in self.peers.iter().flatten() {
            if peer.sender.try_send(message()).is_err() {
                // Losing a lobby transition is unsafe: disconnect a stalled
                // recipient instead of silently leaving it in a different stage.
                peer.failed.store(true, Ordering::Relaxed);
            }
        }
    }

    fn snapshot(&self) -> protocol::Lobby {
        protocol::Lobby {
            epoch: self.epoch,
            phase: self.phase,
            capacity: self.peers.len() as u16,
            configuration: self.configuration.clone(),
            members: self
                .peers
                .iter()
                .enumerate()
                .filter_map(|(id, p)| {
                    p.as_ref().map(|p| protocol::Member {
                        id: id as u16,
                        name: p.name.clone(),
                        team: p.team,
                        ready: p.ready.is_some(),
                        ping_ms: p.ping_ms,
                    })
                })
                .collect(),
            roster: self.roster.clone(),
            notice: self.notice.clone(),
        }
    }

    fn publish(&self) {
        self.broadcast(|| ServerMessage::Lobby(Box::new(self.snapshot())));
    }

    fn lobby(&mut self, notice: Option<String>) {
        self.epoch = self.epoch.wrapping_add(1);
        self.phase = protocol::Phase::Lobby;
        self.roster.clear();
        self.notice = notice;
        self.changed = Instant::now();
        for peer in self.peers.iter_mut().flatten() {
            peer.ready = None;
        }
        self.publish();
    }
}

#[derive(Default)]
struct Hub {
    private_room: Option<String>,
    rooms: BTreeMap<String, Room>,
}

impl Hub {
    fn join(
        &mut self,
        message: ClientMessage,
        sender: SyncSender<ServerMessage>,
    ) -> Result<(String, usize, Arc<AtomicBool>)> {
        let ClientMessage::Join {
            version,
            title,
            build,
            room,
            name,
            create,
        } = message
        else {
            return Err("The first message must join a room".into());
        };
        if version != protocol::VERSION || build.len() > 128 {
            return Err("Multiplayer protocol version does not match this relay".into());
        }
        if self.private_room.as_ref().is_some_and(|key| key != &room) {
            return Err("This invite has expired. Ask the host for a new code.".into());
        }
        if !protocol::valid_room(&room) {
            return Err("Invalid room code".into());
        }
        if !protocol::valid_name(&name) {
            return Err("Use a player name of 1–24 characters".into());
        }
        if let Some(configuration) = create {
            title.validate(&configuration)?;
            if configuration.players < 2 {
                return Err("Lobby capacity must be at least two".into());
            }
            if self.rooms.contains_key(&room) {
                return Err("That room already exists; use Join".into());
            }
            if self.rooms.len() >= 128 {
                return Err("Relay room capacity reached".into());
            }
            self.rooms.insert(
                room.clone(),
                Room {
                    title,
                    configuration: configuration.clone(),
                    build: build.clone(),
                    peers: (0..configuration.players).map(|_| None).collect(),
                    phase: protocol::Phase::Lobby,
                    epoch: 0,
                    roster: Vec::new(),
                    notice: None,
                    changed: Instant::now(),
                    reported: Instant::now(),
                    history: Default::default(),
                    sequence: 0,
                },
            );
        }
        let state = self
            .rooms
            .get_mut(&room)
            .ok_or("Room not found; create it first")?;
        if state.title != title {
            return Err(format!(
                "This room is for {}. Open that game to join.",
                state.title.name()
            ));
        }
        if state.build != build {
            return Err("All players must use the same game build".into());
        }
        if state.phase != protocol::Phase::Lobby {
            return Err("This group is in a mission. Ask a player to return everyone to the lobby, then join".into());
        }
        let slot = state
            .peers
            .iter()
            .position(Option::is_none)
            .ok_or("Room is full")?;
        sender
            .try_send(ServerMessage::Welcome {
                id: slot as u16,
                history: state.history.iter().cloned().collect(),
            })
            .map_err(|e| e.to_string())?;
        let failed = Arc::new(AtomicBool::new(false));
        state.peers[slot] = Some(Peer {
            sender,
            failed: failed.clone(),
            name: name.clone(),
            team: (slot % 2) as u8,
            ready: None,
            ping_ms: None,
        });
        state.log(None, format!("{name} joined the room"));
        state.publish();
        Ok((room, slot, failed))
    }

    fn message(&mut self, room: &str, slot: usize, message: ClientMessage) -> Result<()> {
        use protocol::Phase;
        let state = self.rooms.get_mut(room).ok_or("Room closed")?;
        match message {
            ClientMessage::Rename(name) => {
                if !protocol::valid_name(&name) {
                    return Err("Use a player name of 1–24 characters".into());
                }
                let old =
                    std::mem::replace(&mut state.peers[slot].as_mut().unwrap().name, name.clone());
                if old != name {
                    state.log(None, format!("{old} is now {name}"));
                }
                state.publish();
            }
            ClientMessage::Chat(message) => {
                if !protocol::valid_chat(&message) {
                    return Err(
                        "Chat messages must contain text and fit within 1 KiB of UTF-8".into(),
                    );
                }
                state.log(
                    Some(state.peers[slot].as_ref().unwrap().name.clone()),
                    message,
                );
            }
            ClientMessage::Team { epoch, team } => {
                if epoch != state.epoch || state.phase != Phase::Lobby {
                    return Ok(());
                }
                if state.title != protocol::Title::Gaisen || team > 1 {
                    return Err("Invalid team".into());
                }
                state.peers[slot].as_mut().unwrap().team = team;
                state.publish();
            }
            ClientMessage::Configure {
                epoch,
                configuration,
            } => {
                if epoch != state.epoch || state.phase != Phase::Lobby {
                    return Ok(());
                }
                state.title.validate(&configuration)?;
                if state.title != protocol::Title::Gaisen
                    && usize::from(configuration.players) != state.peers.len()
                {
                    return Err("Create a new room to change its capacity".into());
                }
                state.configuration = configuration;
                state.notice = None;
                state.publish();
            }
            ClientMessage::Launch {
                epoch,
                configuration,
            } => {
                if epoch != state.epoch || state.phase == Phase::Loading {
                    return Ok(());
                }
                if state.title != protocol::Title::Gaisen && state.peers.iter().any(Option::is_none)
                {
                    state.notice = Some("Waiting for every player to join".into());
                    state.publish();
                    return Ok(());
                }
                if let Some(configuration) = configuration {
                    state.title.validate(&configuration)?;
                    if state.title != protocol::Title::Gaisen
                        && usize::from(configuration.players) != state.peers.len()
                    {
                        return Err("Create a new room to change its capacity".into());
                    }
                    state.configuration = configuration;
                }
                for peer in state.peers.iter_mut().flatten() {
                    peer.ready = None;
                }
                state.epoch = state.epoch.wrapping_add(1);
                state.roster = state
                    .peers
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.is_some())
                    .map(|(id, _)| id as u16)
                    .collect();
                state.configuration.players = state.roster.len() as u16;
                let name = &state.peers[slot].as_ref().unwrap().name;
                let message = if state.title == protocol::Title::Gaisen {
                    state.configuration.arena.blue_team =
                        state
                            .roster
                            .iter()
                            .enumerate()
                            .fold(0u64, |mask, (dense, id)| {
                                mask | (u64::from(
                                    state.peers[usize::from(*id)].as_ref().unwrap().team,
                                ) << dense)
                            });
                    format!(
                        "{name} started {} · {}",
                        state.configuration.arena.mode.name(),
                        state.configuration.mission_label()
                    )
                } else if state.configuration.randomizer.is_some() {
                    format!("{name} started {}", state.configuration.mission_label())
                } else {
                    format!("{name} started {}", state.title.name())
                };
                state.phase = Phase::Loading;
                state.log(None, message);
                state.notice = None;
                state.changed = Instant::now();
                state.publish();
            }
            ClientMessage::Return { epoch } => {
                if epoch == state.epoch {
                    state.lobby(None);
                }
            }
            ClientMessage::Ready { epoch, checksum } => {
                if epoch != state.epoch || state.phase != Phase::Loading {
                    return Ok(());
                }
                if state
                    .peers
                    .iter()
                    .flatten()
                    .filter_map(|p| p.ready)
                    .any(|h| h != checksum)
                {
                    state.lobby(Some("Mission content differs. Use matching discs and game builds; nobody started the mission".into()));
                    return Ok(());
                }
                state.peers[slot].as_mut().unwrap().ready = Some(checksum);
                if state.peers.iter().flatten().all(|p| p.ready.is_some()) {
                    state.phase = Phase::Playing;
                    state.publish();
                    state.broadcast(|| ServerMessage::Start { epoch });
                } else {
                    state.publish();
                }
            }
            ClientMessage::LoadFailed { epoch, reason } => {
                if epoch == state.epoch && state.phase == Phase::Loading {
                    let name = &state.peers[slot].as_ref().unwrap().name;
                    state.lobby(Some(format!(
                        "{name} could not load the mission: {}",
                        reason.chars().take(300).collect::<String>()
                    )));
                }
            }
            ClientMessage::Ping { nonce, previous_ms } => {
                let peer = state.peers[slot].as_mut().unwrap();
                peer.ping_ms = previous_ms;
                if peer.sender.try_send(ServerMessage::Pong(nonce)).is_err() {
                    peer.failed.store(true, Ordering::Relaxed);
                }
                if state.phase == Phase::Loading
                    && state.changed.elapsed() > Duration::from_secs(120)
                {
                    state.lobby(Some("Mission loading timed out. Everyone is back in the lobby; retry when all devices are ready".into()));
                } else if state.reported.elapsed() > Duration::from_secs(1) {
                    state.reported = Instant::now();
                    state.publish();
                }
            }
            ClientMessage::Packet { epoch, to, bytes } => {
                // Packets already in flight from an earlier mission must never
                // reach the new rollback session, even with reordered delivery.
                if epoch != state.epoch || state.phase != Phase::Playing {
                    return Ok(());
                }
                let Some(from) = state.roster.iter().position(|&id| usize::from(id) == slot) else {
                    return Ok(());
                };
                if usize::from(to) == from {
                    return Err("Invalid packet destination".into());
                }
                let id = *state
                    .roster
                    .get(usize::from(to))
                    .ok_or("Invalid player address")?;
                if let Some(peer) = &state.peers[usize::from(id)] {
                    // Game packets are retransmitted by GGRS.
                    let _ = peer.sender.try_send(ServerMessage::Packet {
                        epoch,
                        from: from as u16,
                        bytes,
                    });
                }
            }
            ClientMessage::Join { .. } => return Err("Already joined a room".into()),
        }
        Ok(())
    }

    fn leave(&mut self, room: &str, slot: usize) {
        let Some(state) = self.rooms.get_mut(room) else {
            return;
        };
        if let Some(peer) = state.peers[slot].take() {
            state.log(None, format!("{} left the room", peer.name));
        }
        match state.phase {
            protocol::Phase::Playing if state.title != protocol::Title::Gaisen => {
                state.lobby(Some(
                    "The other player left. Invite someone to start again.".into(),
                ));
            }
            protocol::Phase::Playing => {
                if let Some(index) = state.roster.iter().position(|&id| usize::from(id) == slot) {
                    state.broadcast(|| ServerMessage::Left {
                        epoch: state.epoch,
                        slot: index as u16,
                    });
                }
                state.publish();
            }
            protocol::Phase::Loading => state.lobby(Some(
                "A player left while loading. Choose Start when the group is ready".into(),
            )),
            protocol::Phase::Lobby => state.publish(),
        }
        if state.peers.iter().all(Option::is_none) {
            self.rooms.remove(room);
        }
    }
}

pub struct Relay {
    pub address: SocketAddr,
    stop: Arc<AtomicBool>,
    listener: Option<thread::JoinHandle<()>>,
}

impl Relay {
    pub fn start(address: &str, faults: Faults) -> Result<Self> {
        Self::listen(address, faults, None)
    }

    pub(super) fn private(address: std::net::SocketAddrV4, room: String) -> Result<Self> {
        Self::listen(address, Faults::default(), Some(room))
    }

    fn listen(
        address: impl std::net::ToSocketAddrs,
        faults: Faults,
        private_room: Option<String>,
    ) -> Result<Self> {
        if faults.loss_percent > 100 || faults.jitter_ms > 10_000 || faults.latency_ms > 10_000 {
            return Err("Invalid relay test latency, jitter or loss".into());
        }
        let listener = TcpListener::bind(address).map_err(|e| e.to_string())?;
        let address = listener.local_addr().map_err(|e| e.to_string())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let private = private_room.is_some();
        let hub = Arc::new(Mutex::new(Hub {
            private_room,
            ..Default::default()
        }));
        let worker = thread::Builder::new()
            .name("tenchu-room-relay".into())
            .spawn(move || {
                while !stopping.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, peer)) => {
                            // Bound in-flight handshakes as well as admitted players.
                            if private
                                && Arc::strong_count(&hub) > usize::from(protocol::PLAYER_LIMIT) + 8
                            {
                                continue;
                            }
                            let allow_create = !private || peer.ip() == address.ip();
                            let hub = hub.clone();
                            let stopping = stopping.clone();
                            let _ = thread::Builder::new()
                                .name("tenchu-room-peer".into())
                                .spawn(move || {
                                    let _ = connection(stream, hub, stopping, faults, allow_create);
                                });
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(2));
                        }
                        Err(_) => break,
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            address,
            stop,
            listener: Some(worker),
        })
    }
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.listener.take() {
            let _ = worker.join();
        }
    }
}

fn send(socket: &mut WebSocket<TcpStream>, message: &ServerMessage) -> Result<()> {
    socket
        .send(Message::Binary(protocol::encode(message)?))
        .map_err(|e| e.to_string())
}

fn connection(
    stream: TcpStream,
    hub: Arc<Mutex<Hub>>,
    stop: Arc<AtomicBool>,
    faults: Faults,
    allow_create: bool,
) -> Result<()> {
    // Winsock inherits the listener's nonblocking mode. Wait for the
    // WebSocket handshake and first room message under the timeouts below.
    stream.set_nonblocking(false).map_err(|e| e.to_string())?;
    stream.set_nodelay(true).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .map_err(|e| e.to_string())?;
    let mut socket = tungstenite::accept_with_config(
        stream,
        Some(tungstenite::protocol::WebSocketConfig {
            max_message_size: Some(protocol::PACKET_LIMIT),
            max_frame_size: Some(protocol::PACKET_LIMIT),
            ..Default::default()
        }),
    )
    .map_err(|e| e.to_string())?;
    let Message::Binary(bytes) = socket.read().map_err(|e| e.to_string())? else {
        return Err("Expected a binary room request".into());
    };
    let request = protocol::decode(&bytes)?;
    if !allow_create
        && matches!(
            request,
            ClientMessage::Join {
                create: Some(_),
                ..
            }
        )
    {
        return send(
            &mut socket,
            &ServerMessage::Rejected("Only the host can create this room.".into()),
        );
    }
    let (tx, rx) = mpsc::sync_channel(256);
    let assignment = hub.lock().map_err(|e| e.to_string())?.join(request, tx);
    let (room, slot, failed) = match assignment {
        Ok(assignment) => assignment,
        Err(error) => {
            send(&mut socket, &ServerMessage::Rejected(error))?;
            return Ok(());
        }
    };
    let result = (|| {
        socket
            .get_ref()
            .set_read_timeout(Some(Duration::from_millis(1)))
            .map_err(|e| e.to_string())?;
        let mut random = 0x1234_5678u32.wrapping_add(slot as u32);
        let mut queued = Vec::<(Instant, ServerMessage)>::new();
        let mut pulse = Instant::now();
        while !stop.load(Ordering::Relaxed) && !failed.load(Ordering::Relaxed) {
            if pulse.elapsed() >= Duration::from_millis(33) {
                send(&mut socket, &ServerMessage::Pulse)?;
                pulse = Instant::now();
            }
            for _ in 0..256 {
                let Ok(message) = rx.try_recv() else { break };
                let delayed = matches!(message, ServerMessage::Packet { .. });
                random ^= random << 13;
                random ^= random >> 17;
                random ^= random << 5;
                if delayed && random % 100 < faults.loss_percent {
                    continue;
                }
                let jitter =
                    i64::from(random % (faults.jitter_ms * 2 + 1)) - i64::from(faults.jitter_ms);
                let delay = if delayed {
                    (i64::from(faults.latency_ms) + jitter).max(0) as u64
                } else {
                    0
                };
                if queued.len() >= 4096 {
                    return Err("Relay delivery backlog exceeded".into());
                }
                queued.push((Instant::now() + Duration::from_millis(delay), message));
            }
            let now = Instant::now();
            let mut index = 0;
            while index < queued.len() {
                if queued[index].0 <= now {
                    let (_, message) = queued.remove(index);
                    send(&mut socket, &message)?;
                } else {
                    index += 1;
                }
            }
            match socket.read() {
                Ok(Message::Binary(bytes)) => {
                    let message = protocol::decode(&bytes)?;
                    hub.lock()
                        .map_err(|e| e.to_string())?
                        .message(&room, slot, message)?;
                }
                Ok(Message::Close(_)) => break,
                Ok(Message::Ping(_)) | Ok(Message::Pong(_)) => {
                    socket.flush().map_err(|e| e.to_string())?;
                }
                Ok(_) => return Err("Expected binary multiplayer packets".into()),
                Err(tungstenite::Error::Io(error))
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(error) => return Err(error.to_string()),
            }
        }
        Ok(())
    })();
    if let Err(error) = &result {
        let _ = send(&mut socket, &ServerMessage::Rejected(error.clone()));
    }
    hub.lock().map_err(|e| e.to_string())?.leave(&room, slot);
    let _ = socket.close(None);
    result
}

pub fn command(args: &[std::ffi::OsString]) -> Result<()> {
    if args.len() == 1 && args[0] == "--help" {
        println!(
            "tenchu-native net-relay [--bind HOST:PORT] [--latency-ms N] [--jitter-ms N] [--loss-percent N]\nDefault: 127.0.0.1:9099. Fault options affect relayed game messages for local testing."
        );
        return Ok(());
    }
    let mut address = "127.0.0.1:9099".to_owned();
    let mut faults = Faults::default();
    for pair in args.chunks(2) {
        if pair.len() != 2 {
            return Err("Relay options require a value".into());
        }
        let value = pair[1].to_str().ok_or("Invalid relay option")?;
        match pair[0].to_str() {
            Some("--bind") => address = value.to_owned(),
            Some("--latency-ms") => {
                faults.latency_ms = value.parse::<u32>().map_err(|e| e.to_string())?
            }
            Some("--jitter-ms") => {
                faults.jitter_ms = value.parse::<u32>().map_err(|e| e.to_string())?
            }
            Some("--loss-percent") => {
                faults.loss_percent = value.parse::<u32>().map_err(|e| e.to_string())?
            }
            _ => {
                return Err(
                    "Relay options: --bind HOST:PORT --latency-ms N --jitter-ms N --loss-percent N"
                        .into(),
                );
            }
        }
    }
    let relay = Relay::start(&address, faults)?;
    println!("Tenchu room relay: ws://{} (Ctrl+C to stop)", relay.address);
    loop {
        thread::park();
    }
}
