use data_encoding::BASE32_NOPAD;
use sha2::{Digest, Sha256};
use std::net::{Ipv4Addr, SocketAddrV4};
use tenchu_assets::Result;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Invite {
    pub address: SocketAddrV4,
    pub key: [u8; 8],
}

impl Invite {
    pub fn room(self) -> String {
        BASE32_NOPAD.encode(&self.key)
    }

    pub fn url(self) -> String {
        format!("ws://{}", self.address)
    }

    // IPv4, TCP port, random room key and a typo check. Keep this format
    // independent of the build check performed on joining the room.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn code(self) -> String {
        let mut bytes = [0; 15];
        bytes[..4].copy_from_slice(&self.address.ip().octets());
        bytes[4..6].copy_from_slice(&self.address.port().to_be_bytes());
        bytes[6..14].copy_from_slice(&self.key);
        bytes[14] = Sha256::digest(&bytes[..14])[0];
        let mut text = BASE32_NOPAD.encode(&bytes);
        for i in (1..6).rev() {
            text.insert(i * 4, '-');
        }
        text
    }

    pub fn parse(text: &str) -> Result<Self> {
        let invalid = "Check the invite code. Copy all six groups from the host.";
        if text.len() > 128 {
            return Err(invalid.into());
        }
        let code: Vec<_> = text
            .bytes()
            .filter(|b| !b.is_ascii_whitespace() && *b != b'-')
            .map(|b| match b {
                b'0' => b'O',
                b'1' => b'I',
                _ => b.to_ascii_uppercase(),
            })
            .collect();
        let bytes = BASE32_NOPAD.decode(&code).map_err(|_| invalid)?;
        if bytes.len() != 15 || bytes[14] != Sha256::digest(&bytes[..14])[0] {
            return Err(invalid.into());
        }
        let ip = Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3]);
        let port = u16::from_be_bytes([bytes[4], bytes[5]]);
        if port < 1024 || ip.octets()[0] == 0 || ip.octets()[0] >= 224 || ip.is_link_local() {
            return Err("The invite has an unsupported host address or port.".into());
        }
        Ok(Self {
            address: SocketAddrV4::new(ip, port),
            key: bytes[6..14].try_into().unwrap(),
        })
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn invites_preserve_port_and_key_and_detect_typos() {
    let invite = Invite {
        address: "192.168.12.34:43435".parse().unwrap(),
        key: [3, 1, 4, 1, 5, 9, 2, 6],
    };
    let text = invite.code().to_lowercase().replace('-', " ");
    assert_eq!(Invite::parse(&format!(" {text}\n")).unwrap(), invite);
    assert_eq!(Invite::parse(&text.replace(' ', "")).unwrap(), invite);
    for (i, c) in text.char_indices().filter(|(_, c)| *c != ' ') {
        let mut bad = text.clone();
        bad.replace_range(i..=i, if c == 'a' { "b" } else { "a" });
        assert!(Invite::parse(&bad).is_err());
    }
    for invalid in [
        "",
        "ninja-party",
        "ws://localhost:9099",
        "AAAAAAAAAAAAAAAAAAAAAAA0",
    ] {
        assert!(Invite::parse(invalid).is_err());
    }
    for address in [
        "255.255.255.255:9099",
        "0.0.0.0:9099",
        "10.0.1.2:0",
        "224.0.0.1:5555",
    ] {
        let bad = Invite {
            address: address.parse().unwrap(),
            ..invite
        };
        assert!(Invite::parse(&bad.code()).is_err());
    }
}
