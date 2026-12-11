use super::protocol::{self, ClientMessage, Configuration, ServerMessage};
use ewebsock::{WsEvent, WsMessage};
use std::{cell::RefCell, collections::VecDeque, rc::Rc, time::Duration};
use tenchu_assets::Result;

pub type SharedLink = Rc<RefCell<Link>>;

pub struct Link {
    sender: ewebsock::WsSender,
    receiver: ewebsock::WsReceiver,
    join: Option<ClientMessage>,
    pub events: VecDeque<ServerMessage>,
    packets: Vec<(u16, ggrs::Message)>,
    pub error: Option<String>,
    slot: Option<u16>,
    players: u16,
}

impl Link {
    pub fn connect(
        url: &str,
        room: String,
        create: Option<Configuration>,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<SharedLink> {
        if !protocol::valid_room(&room) {
            return Err("Use 3–48 letters, digits, - or _ for the room code".into());
        }
        if let Some(config) = create {
            config.validate()?;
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
            sender,
            receiver,
            join: Some(ClientMessage::Join {
                version: protocol::VERSION,
                build: format!(
                    "{}:{}",
                    env!("CARGO_PKG_VERSION"),
                    env!("TENCHU_BUILD_REVISION")
                ),
                room,
                create,
            }),
            events: VecDeque::new(),
            packets: Vec::new(),
            error: None,
            slot: None,
            players: 0,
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
                        ServerMessage::Packet { from, bytes } => {
                            if from >= self.players || Some(from) == self.slot {
                                return Err("Relay sent an invalid player address".into());
                            }
                            self.packets.push((from, protocol::decode(&bytes)?));
                        }
                        ServerMessage::Welcome {
                            slot,
                            configuration,
                        } => {
                            configuration.validate()?;
                            if self.slot.is_some() || slot >= configuration.players {
                                return Err("Relay sent an invalid room assignment".into());
                            }
                            self.slot = Some(slot);
                            self.players = configuration.players;
                            self.events.push_back(ServerMessage::Welcome {
                                slot,
                                configuration,
                            });
                        }
                        ServerMessage::Rejected(reason) => return Err(reason),
                        ServerMessage::Pulse => {}
                        event => self.events.push_back(event),
                    }
                }
                WsEvent::Error(error) => return Err(format!("Relay connection: {error}")),
                WsEvent::Closed => return Err("Disconnected from the room relay".into()),
                _ => {}
            }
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

pub struct Socket(pub SharedLink);

impl ggrs::NonBlockingSocket<u16> for Socket {
    fn send_to(&mut self, message: &ggrs::Message, to: &u16) {
        let mut link = self.0.borrow_mut();
        let result = protocol::encode(message)
            .and_then(|bytes| link.send(&ClientMessage::Packet { to: *to, bytes }));
        if let Err(error) = result {
            link.error = Some(error);
        }
    }

    fn receive_all_messages(&mut self) -> Vec<(u16, ggrs::Message)> {
        let mut link = self.0.borrow_mut();
        if let Err(error) = link.poll() {
            link.error = Some(error);
        }
        std::mem::take(&mut link.packets)
    }
}
