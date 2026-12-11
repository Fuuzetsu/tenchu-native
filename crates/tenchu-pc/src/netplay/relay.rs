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
    ready: Option<[u8; 32]>,
}

struct Room {
    configuration: Configuration,
    build: String,
    peers: Vec<Option<Peer>>,
    started: bool,
}

impl Room {
    fn broadcast(&self, message: impl Fn() -> ServerMessage) {
        for peer in self.peers.iter().flatten() {
            let _ = peer.sender.try_send(message());
        }
    }

    fn waiting(&self) {
        let joined = self.peers.iter().flatten().count() as u16;
        let ready = self
            .peers
            .iter()
            .flatten()
            .filter(|p| p.ready.is_some())
            .count() as u16;
        self.broadcast(|| ServerMessage::Waiting { joined, ready });
    }
}

#[derive(Default)]
struct Hub {
    rooms: BTreeMap<String, Room>,
}

impl Hub {
    fn join(
        &mut self,
        message: ClientMessage,
        sender: SyncSender<ServerMessage>,
    ) -> Result<(String, usize)> {
        let ClientMessage::Join {
            version,
            build,
            room,
            create,
        } = message
        else {
            return Err("The first message must join a room".into());
        };
        if version != protocol::VERSION || build.len() > 128 {
            return Err("Multiplayer protocol version does not match this relay".into());
        }
        if !protocol::valid_room(&room) {
            return Err("Invalid room code".into());
        }
        if let Some(configuration) = create {
            configuration.validate()?;
            if self.rooms.contains_key(&room) {
                return Err("That room already exists; use Join".into());
            }
            if self.rooms.len() >= 128 {
                return Err("Relay room capacity reached".into());
            }
            self.rooms.insert(
                room.clone(),
                Room {
                    configuration,
                    build: build.clone(),
                    peers: (0..configuration.players).map(|_| None).collect(),
                    started: false,
                },
            );
        }
        let state = self
            .rooms
            .get_mut(&room)
            .ok_or("Room not found; create it first")?;
        if state.build != build {
            return Err("All players must use the same game build".into());
        }
        if state.started {
            return Err("This mission has already started".into());
        }
        let slot = state
            .peers
            .iter()
            .position(Option::is_none)
            .ok_or("Room is full")?;
        sender
            .try_send(ServerMessage::Welcome {
                slot: slot as u16,
                configuration: state.configuration,
            })
            .map_err(|e| e.to_string())?;
        state.peers[slot] = Some(Peer {
            sender,
            ready: None,
        });
        state.waiting();
        Ok((room, slot))
    }

    fn message(&mut self, room: &str, slot: usize, message: ClientMessage) -> Result<()> {
        let state = self.rooms.get_mut(room).ok_or("Room closed")?;
        match message {
            ClientMessage::Ready(checksum) => {
                if state.started || state.peers[slot].as_ref().unwrap().ready.is_some() {
                    return Err("Mission was already marked ready".into());
                }
                if state
                    .peers
                    .iter()
                    .flatten()
                    .filter_map(|p| p.ready)
                    .any(|h| h != checksum)
                {
                    return Err(
                        "Mission content differs: use the same disc, mission and game build".into(),
                    );
                }
                state.peers[slot].as_mut().unwrap().ready = Some(checksum);
                state.waiting();
                if state
                    .peers
                    .iter()
                    .all(|p| p.as_ref().is_some_and(|p| p.ready.is_some()))
                {
                    state.started = true;
                    state.broadcast(|| ServerMessage::Start);
                }
            }
            ClientMessage::Packet { to, bytes } => {
                if !state.started || usize::from(to) == slot {
                    return Err("Invalid packet destination".into());
                }
                let target = state
                    .peers
                    .get(usize::from(to))
                    .ok_or("Invalid player address")?;
                if let Some(peer) = target {
                    // A slow connection cannot hold up the room. GGRS retransmits
                    // unacknowledged inputs if a bounded delivery queue fills.
                    let _ = peer.sender.try_send(ServerMessage::Packet {
                        from: slot as u16,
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
        state.peers[slot] = None;
        if state.started {
            state.broadcast(|| ServerMessage::Left(slot as u16));
        } else {
            state.waiting();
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
        if faults.loss_percent > 100 || faults.jitter_ms > 10_000 || faults.latency_ms > 10_000 {
            return Err("Invalid relay test latency, jitter or loss".into());
        }
        let listener = TcpListener::bind(address).map_err(|e| e.to_string())?;
        let address = listener.local_addr().map_err(|e| e.to_string())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let hub = Arc::new(Mutex::new(Hub::default()));
        let worker = thread::Builder::new()
            .name("tenchu-room-relay".into())
            .spawn(move || {
                while !stopping.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let hub = hub.clone();
                            let stopping = stopping.clone();
                            let _ = thread::Builder::new()
                                .name("tenchu-room-peer".into())
                                .spawn(move || {
                                    let _ = connection(stream, hub, stopping, faults);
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
) -> Result<()> {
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
    let (tx, rx) = mpsc::sync_channel(256);
    let assignment = hub
        .lock()
        .map_err(|e| e.to_string())?
        .join(protocol::decode(&bytes)?, tx);
    let (room, slot) = match assignment {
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
        while !stop.load(Ordering::Relaxed) {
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
