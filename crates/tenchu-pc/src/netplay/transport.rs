use super::protocol::{self, ClientMessage, Configuration, ServerMessage};
use ewebsock::{WsEvent, WsMessage};
use std::{cell::RefCell, collections::VecDeque, rc::Rc, time::Duration};
use tenchu_assets::Result;
use web_time::Instant;

pub type SharedLink = Rc<RefCell<Link>>;

pub struct Link {
    title: protocol::Title,
    sender: ewebsock::WsSender,
    receiver: ewebsock::WsReceiver,
    join: Option<ClientMessage>,
    pub events: VecDeque<ServerMessage>,
    packets: Vec<(u16, ggrs::Message)>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) kurenai: Vec<(u16, super::kurenai::Packet)>,
    pub error: Option<String>,
    epoch: u32,
    last_ping: Instant,
    pending_ping: Option<(u64, Instant)>,
    next_ping: u64,
    ping_ms: Option<u64>,
}

impl Link {
    pub fn connect(
        title: protocol::Title,
        url: &str,
        room: String,
        name: String,
        create: Option<Configuration>,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<SharedLink> {
        if !protocol::valid_room(&room) {
            return Err("Use 3–48 letters, digits, - or _ for the room code".into());
        }
        if !protocol::valid_name(&name) {
            return Err("Use a player name of 1–24 characters".into());
        }
        if let Some(config) = &create {
            title.validate(config)?;
        }
        if !(url.starts_with("ws://") || url.starts_with("wss://")) {
            return Err("Relay address must start with ws:// or wss://".into());
        }
        let (sender, receiver) = ewebsock::connect_with_wakeup(
            url,
            ewebsock::Options {
                max_incoming_frame_size: protocol::PACKET_LIMIT,
                read_timeout: Some(Duration::from_millis(1)),
                ..Default::default()
            },
            wake,
        )?;
        Ok(Rc::new(RefCell::new(Self {
            title,
            sender,
            receiver,
            join: Some(ClientMessage::Join {
                version: protocol::VERSION,
                title,
                build: format!(
                    "{}:{}",
                    env!("CARGO_PKG_VERSION"),
                    env!("TENCHU_BUILD_REVISION")
                ),
                room,
                name,
                create,
            }),
            events: VecDeque::new(),
            packets: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            kurenai: Vec::new(),
            error: None,
            epoch: 0,
            last_ping: Instant::now(),
            pending_ping: None,
            next_ping: 0,
            ping_ms: None,
        })))
    }

    pub fn send(&mut self, message: &ClientMessage) -> Result<()> {
        self.sender
            .send(WsMessage::Binary(protocol::encode(message)?));
        Ok(())
    }

    pub fn poll(&mut self) -> Result<()> {
        for _ in 0..1024 {
            let Some(event) = self.receiver.try_recv() else {
                break;
            };
            match event {
                WsEvent::Opened => {
                    if let Some(join) = self.join.take() {
                        self.send(&join)?;
                    }
                }
                WsEvent::Message(WsMessage::Binary(bytes)) => {
                    let message: ServerMessage = protocol::decode(&bytes)?;
                    match message {
                        ServerMessage::Packet { epoch, from, bytes } => {
                            if epoch == self.epoch {
                                #[cfg(not(target_arch = "wasm32"))]
                                if self.title == protocol::Title::Kurenai {
                                    match protocol::decode(&bytes)? {
                                        super::kurenai::Packet::Session(packet) => {
                                            self.packets.push((from, packet))
                                        }
                                        clock => {
                                            if self.kurenai.len() >= 512 {
                                                return Err("Kurenai timer queue overflow".into());
                                            }
                                            self.kurenai.push((from, clock));
                                        }
                                    }
                                    continue;
                                }
                                self.packets.push((from, protocol::decode(&bytes)?));
                            }
                        }
                        ServerMessage::Lobby(lobby) => {
                            self.title.validate(&lobby.configuration)?;
                            if self.title != protocol::Title::Gaisen {
                                let count = usize::from(lobby.configuration.players);
                                let unique: std::collections::BTreeSet<_> =
                                    lobby.roster.iter().copied().collect();
                                if usize::from(lobby.capacity) != count
                                    || lobby.members.len() > count
                                    || lobby
                                        .members
                                        .iter()
                                        .any(|member| member.id >= lobby.capacity)
                                    || (lobby.phase != protocol::Phase::Lobby
                                        && (lobby.roster.len() != count
                                            || unique.len() != count
                                            || unique.iter().any(|&id| id >= lobby.capacity)))
                                {
                                    return Err("Invalid multiplayer roster".into());
                                }
                            }
                            if self.epoch != lobby.epoch {
                                self.epoch = lobby.epoch;
                                self.packets.clear();
                                #[cfg(not(target_arch = "wasm32"))]
                                self.kurenai.clear();
                            }
                            self.events.push_back(ServerMessage::Lobby(lobby));
                        }
                        ServerMessage::Pong(nonce) => {
                            if let Some((pending, sent)) = self.pending_ping
                                && pending == nonce
                            {
                                self.ping_ms = Some(sent.elapsed().as_millis() as u64);
                                self.pending_ping = None;
                            }
                        }
                        ServerMessage::Rejected(reason) => return Err(reason),
                        ServerMessage::Pulse => {}
                        event => self.events.push_back(event),
                    }
                }
                WsEvent::Error(error) => return Err(format!("Room connection: {error}")),
                WsEvent::Closed => return Err("Disconnected from the room".into()),
                _ => {}
            }
        }
        if self.join.is_none() && self.last_ping.elapsed() >= Duration::from_secs(2) {
            self.last_ping = Instant::now();
            self.next_ping = self.next_ping.wrapping_add(1);
            self.pending_ping = Some((self.next_ping, self.last_ping));
            self.send(&ClientMessage::Ping {
                nonce: self.next_ping,
                previous_ms: self.ping_ms,
            })?;
        }
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        Ok(())
    }

    pub fn close(&mut self) {
        self.sender.close();
    }
}

pub struct Socket(pub SharedLink, pub u32);

impl ggrs::NonBlockingSocket<u16> for Socket {
    fn send_to(&mut self, message: &ggrs::Message, to: &u16) {
        let mut link = self.0.borrow_mut();
        #[cfg(not(target_arch = "wasm32"))]
        let packet = if link.title == protocol::Title::Kurenai {
            protocol::encode(&super::kurenai::Packet::Session(message.clone()))
        } else {
            protocol::encode(message)
        };
        #[cfg(target_arch = "wasm32")]
        let packet = protocol::encode(message);
        let result = packet.and_then(|bytes| {
            link.send(&ClientMessage::Packet {
                epoch: self.1,
                to: *to,
                bytes,
            })
        });
        if let Err(error) = result {
            link.error = Some(error);
        }
    }

    fn receive_all_messages(&mut self) -> Vec<(u16, ggrs::Message)> {
        let mut link = self.0.borrow_mut();
        if let Err(error) = link.poll() {
            link.error = Some(error);
        }
        if link.epoch == self.1 {
            std::mem::take(&mut link.packets)
        } else {
            Vec::new()
        }
    }
}
