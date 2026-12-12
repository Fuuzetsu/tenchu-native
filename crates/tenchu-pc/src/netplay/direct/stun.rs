use std::{
    net::{Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket},
    time::Duration,
};

// RFC 8489 binding. Only the IP is relevant: a UDP mapping says nothing
// about the TCP port used by the room.
const COOKIE: u32 = 0x2112_a442;

fn response(packet: &[u8], request: &[u8; 20]) -> Option<Ipv4Addr> {
    if packet.len() < 20
        || packet[..2] != [1, 1]
        || packet[4..20] != request[4..]
        || usize::from(u16::from_be_bytes([packet[2], packet[3]])) != packet.len() - 20
        || !packet.len().is_multiple_of(4)
    {
        return None;
    }
    let mut body = &packet[20..];
    let mut mapped = None;
    while !body.is_empty() {
        let kind = u16::from_be_bytes(body.get(..2)?.try_into().ok()?);
        let len = usize::from(u16::from_be_bytes([body[2], body[3]]));
        let value = body.get(4..4 + len)?;
        body = body.get(4 + len.next_multiple_of(4)..)?;
        if matches!(kind, 0x20 | 1) && len == 8 && value[1] == 1 {
            let word = u32::from_be_bytes(value[4..8].try_into().ok()?);
            if kind == 0x20 {
                return Some((word ^ COOKIE).into());
            }
            mapped = Some(word.into());
        }
    }
    mapped
}

fn query(local: Ipv4Addr, server: SocketAddr) -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((local, 0)).ok()?;
    socket.connect(server).ok()?;
    socket
        .set_read_timeout(Some(Duration::from_millis(650)))
        .ok()?;
    let mut request = [0; 20];
    request[1] = 1;
    request[4..8].copy_from_slice(&COOKIE.to_be_bytes());
    getrandom::fill(&mut request[8..]).ok()?;
    let mut buffer = [0; 2048];
    for _ in 0..2 {
        socket.send(&request).ok()?;
        if let Ok(n) = socket.recv(&mut buffer)
            && let Some(ip) = response(&buffer[..n], &request)
        {
            return Some(ip);
        }
    }
    None
}

pub(super) fn public_ip(local: Ipv4Addr) -> Option<Ipv4Addr> {
    ["stun.cloudflare.com:3478", "stun.l.google.com:19302"]
        .into_iter()
        .find_map(|server| {
            let address = server.to_socket_addrs().ok()?.find(SocketAddr::is_ipv4)?;
            query(local, address).filter(|ip| super::public(*ip))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binding_checks_transaction_cookie_length_and_padding() {
        let mut request = [0; 20];
        request[4..8].copy_from_slice(&COOKIE.to_be_bytes());
        request[8..].copy_from_slice(b"unique nonce");
        let mut reply = request.to_vec();
        reply[..4].copy_from_slice(&[1, 1, 0, 20]);
        reply.extend([
            0x80, 0x22, 0, 1, 42, 0, 0, 0, 0, 0x20, 0, 8, 0, 1, 0xa1, 0x47, 0xe1, 0x12, 0xa6, 0x43,
        ]);
        assert_eq!(
            response(&reply, &request),
            Some(Ipv4Addr::new(192, 0, 2, 1))
        );
        for i in [0, 2, 5, 12, 31, 33] {
            reply[i] ^= 1;
            assert!(response(&reply, &request).is_none());
            reply[i] ^= 1;
        }
        for end in 0..reply.len() {
            assert!(response(&reply[..end], &request).is_none());
        }
    }

    #[test]
    #[ignore = "contacts public STUN servers and needs a working IPv4 internet route"]
    fn public_stun_returns_routable_ipv4() {
        assert!(public_ip(Ipv4Addr::UNSPECIFIED).is_some());
    }
}
