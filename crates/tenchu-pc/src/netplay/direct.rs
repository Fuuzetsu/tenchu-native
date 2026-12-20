mod router;
mod stun;

use super::{invite::Invite, relay::Relay};
use std::{
    net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket},
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread,
    time::Duration,
};
use tenchu_assets::Result;

fn shared(ip: Ipv4Addr) -> bool {
    matches!(ip.octets(), [100, 64..=127, _, _])
}

fn public(ip: Ipv4Addr) -> bool {
    !ip.is_private()
        && !ip.is_loopback()
        && !ip.is_link_local()
        && !shared(ip)
        && !ip.is_documentation()
        && !matches!(
            ip.octets(),
            [0 | 224.., ..] | [192, 0, 0, _] | [198, 18..=19, ..]
        )
}

pub fn addresses() -> Vec<Ipv4Addr> {
    let mut ips = Vec::new();
    // Select the OS's default interface without transmitting a packet.
    if let Ok(route) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        && route.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).is_ok()
        && let Ok(SocketAddr::V4(addr)) = route.local_addr()
        && !addr.ip().is_loopback()
        && !addr.ip().is_link_local()
    {
        ips.push(*addr.ip());
    }
    if let Ok(interfaces) = if_addrs::get_if_addrs() {
        for interface in interfaces {
            if let std::net::IpAddr::V4(ip) = interface.ip()
                && !ip.is_loopback()
                && !ip.is_link_local()
                && !ip.is_unspecified()
                && !ips.contains(&ip)
            {
                ips.push(ip);
            }
        }
    }
    ips
}

pub enum Access {
    Lan,
    Checking,
    Public,
    Mapped(Ipv4Addr),
    Manual(Option<Ipv4Addr>, String),
}

pub struct Host {
    _server: Relay,
    pub local: Invite,
    pub access: Access,
    worker: Option<Worker>,
}

impl Host {
    pub fn start(ip: Option<Ipv4Addr>, port: u16, online: bool) -> Result<Self> {
        let ip = ip
            .or_else(|| addresses().into_iter().next())
            .ok_or("No IPv4 network found. Connect to Wi-Fi or a virtual LAN and try again.")?;
        let mut key = [0; 8];
        getrandom::fill(&mut key).map_err(|e| e.to_string())?;
        let mut local = Invite {
            address: SocketAddrV4::new(ip, port),
            key,
        };
        let server = Relay::private(local.address, local.room()).map_err(|e| {
            format!(
                "Could not host on {}. Check the network or choose a different TCP port. {e}",
                local.address
            )
        })?;
        local.address.set_port(server.address.port());
        let (access, worker) = if !online {
            (Access::Lan, None)
        } else if public(ip) {
            (Access::Public, None)
        } else {
            (Access::Checking, Some(Worker::start(local.address)?))
        };
        Ok(Self {
            _server: server,
            local,
            access,
            worker,
        })
    }

    pub fn poll(&mut self) {
        if let Some(worker) = &self.worker {
            for event in worker.updates.try_iter() {
                self.access = event;
            }
        }
    }
}

struct Worker {
    stop: Sender<()>,
    updates: Receiver<Access>,
    done: Receiver<()>,
}

impl Worker {
    fn start(local: SocketAddrV4) -> Result<Self> {
        let (stop, stopping) = mpsc::channel();
        let (send, updates) = mpsc::channel();
        let (finish, done) = mpsc::channel();
        thread::Builder::new()
            .name("tenchu-router".into())
            .spawn(move || {
                internet(local, &stopping, &send);
                let _ = finish.send(());
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            stop,
            updates,
            done,
        })
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        // Give the router a chance to acknowledge removal even on app exit.
        // A slow router cannot hold the window open for the network timeout.
        let _ = self.done.recv_timeout(Duration::from_millis(300));
    }
}

fn internet(local: SocketAddrV4, stop: &Receiver<()>, send: &Sender<Access>) {
    let gateway = router::discover(*local.ip());
    let external = gateway.as_ref().and_then(router::Gateway::external_address);
    if stop.try_recv().is_ok() {
        return;
    }
    let address = external
        .filter(|ip| public(*ip))
        .or_else(|| stun::public_ip(*local.ip()));
    if stop.try_recv().is_ok() {
        return;
    }
    let mapping = match (gateway, external, address) {
        (None, _, _) => Err("No UPnP router answered".into()),
        (Some(_), Some(ip), _) if !public(ip) => {
            Err("The router is behind another NAT or carrier NAT".into())
        }
        (Some(_), _, None) => Err("Could not determine a public IPv4 address".into()),
        (Some(gateway), _, Some(ip)) => gateway.forward(local).map(|lease| (lease, ip)),
    };
    let (lease, ip) = match mapping {
        Ok(pair) => pair,
        Err(reason) => {
            let _ = send.send(Access::Manual(address, reason));
            return;
        }
    };
    if send.send(Access::Mapped(ip)).is_err() {
        return;
    }
    while let Err(RecvTimeoutError::Timeout) =
        stop.recv_timeout(Duration::from_secs(u64::from(router::LEASE / 2)))
    {
        if let Err(reason) = lease.renew() {
            let _ = send.send(Access::Manual(Some(ip), reason));
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::netplay::protocol::{self, ClientMessage, Configuration, ServerMessage};
    use tungstenite::Message;

    #[test]
    fn embedded_server_rejects_other_rooms_and_stale_invites() {
        let host = Host::start(Some(Ipv4Addr::LOCALHOST), 0, false).unwrap();
        let stale = Invite {
            key: [73; 8],
            ..host.local
        };
        for create in [None, Some(Configuration::default())] {
            let (mut ws, _) = tungstenite::connect(stale.url()).unwrap();
            let request = ClientMessage::Join {
                version: protocol::VERSION,
                title: protocol::Title::Gaisen,
                build: "test".into(),
                name: "guest".into(),
                room: stale.room(),
                create,
            };
            ws.send(Message::Binary(protocol::encode(&request).unwrap()))
                .unwrap();
            let bytes = ws.read().unwrap().into_data();
            assert!(
                matches!(protocol::decode::<ServerMessage>(&bytes).unwrap(), ServerMessage::Rejected(reason) if reason.contains("expired"))
            );
        }
        assert!(matches!(host.access, Access::Lan) && host.worker.is_none());
    }

    #[test]
    fn private_and_carrier_addresses_cannot_be_internet_invites() {
        for ip in [
            "100.64.0.1",
            "100.127.255.254",
            "10.0.0.1",
            "172.31.42.1",
            "192.168.1.1",
            "0.0.0.0",
            "127.0.0.1",
            "169.254.0.2",
            "224.0.0.1",
            "255.255.255.255",
        ] {
            assert!(!public(ip.parse().unwrap()));
        }
        for ip in ["100.63.255.254", "100.128.0.1", "172.32.0.1"] {
            assert!(public(ip.parse().unwrap()));
        }
    }
}
