use crate::session::Options;
use serde::{Deserialize, Serialize};
use tenchu_assets::Result;

pub const VERSION: u16 = 1;
pub const PACKET_LIMIT: usize = 64 * 1024;
pub const PLAYER_LIMIT: u16 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Configuration {
    pub options: Options,
    pub players: u16,
    pub seed: u32,
    pub delay: u8,
    pub prediction: u8,
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            options: Options::default(),
            players: 4,
            seed: 1,
            delay: 1,
            prediction: 12,
        }
    }
}

impl Configuration {
    pub fn validate(&self) -> Result<()> {
        if !(2..=PLAYER_LIMIT).contains(&self.players)
            || self.options.mission > 10
            || !(0..=1).contains(&self.options.character)
            || self.options.layout > 3
            || self.delay > 6
            || !(8..=30).contains(&self.prediction)
        {
            return Err("Invalid multiplayer mission configuration".into());
        }
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ClientMessage {
    Join {
        version: u16,
        build: String,
        room: String,
        create: Option<Configuration>,
    },
    Ready([u8; 32]),
    Packet {
        to: u16,
        bytes: Vec<u8>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ServerMessage {
    Welcome {
        slot: u16,
        configuration: Configuration,
    },
    Waiting {
        joined: u16,
        ready: u16,
    },
    Start,
    Pulse,
    Packet {
        from: u16,
        bytes: Vec<u8>,
    },
    Left(u16),
    Rejected(String),
}

pub fn encode(value: &impl Serialize) -> Result<Vec<u8>> {
    let bytes = postcard::to_allocvec(value).map_err(|e| e.to_string())?;
    if bytes.len() > PACKET_LIMIT {
        return Err("Multiplayer packet is too large".into());
    }
    Ok(bytes)
}

pub fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T> {
    if bytes.len() > PACKET_LIMIT {
        return Err("Multiplayer packet is too large".into());
    }
    let (value, remainder) = postcard::take_from_bytes(bytes).map_err(|e| e.to_string())?;
    if !remainder.is_empty() {
        return Err("Trailing multiplayer packet data".into());
    }
    Ok(value)
}

pub fn valid_room(room: &str) -> bool {
    (3..=48).contains(&room.len())
        && room
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}
