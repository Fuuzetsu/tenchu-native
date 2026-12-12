//! One finite UPnP IGD TCP lease. All I/O runs on the room's router worker.
use roxmltree::Document;
use std::{
    net::{Ipv4Addr, SocketAddrV4, UdpSocket},
    time::{Duration, Instant},
};
use tenchu_assets::Result;
use url::{Host, Url};

pub(super) const LEASE: u32 = 600;
const SEARCH: &str = "239.255.255.250:1900";
const SERVICES: [&str; 3] = [
    "urn:schemas-upnp-org:service:WANIPConnection:2",
    "urn:schemas-upnp-org:service:WANIPConnection:1",
    "urn:schemas-upnp-org:service:WANPPPConnection:1",
];

fn http() -> ureq::Agent {
    ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(2)))
        .build()
        .into()
}

fn text(doc: &Document<'_>, tag: &str) -> String {
    doc.descendants()
        .find(|n| n.tag_name().name() == tag)
        .and_then(|n| n.text())
        .unwrap_or_default()
        .trim()
        .to_owned()
}

// A discovery reply must not redirect the game to an unrelated service.
// Check both LOCATION and the resolved control URL before making requests.
fn on_device(url: &Url, responder: Ipv4Addr) -> bool {
    url.scheme() == "http"
        && url.host() == Some(Host::Ipv4(responder))
        && url.username().is_empty()
        && url.password().is_none()
}

fn description(reply: &[u8], responder: Ipv4Addr) -> Option<Url> {
    let url = std::str::from_utf8(reply).ok()?.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("location")
            .then(|| Url::parse(value.trim()).ok())?
    })?;
    on_device(&url, responder).then_some(url)
}

pub(super) struct Gateway {
    agent: ureq::Agent,
    service: &'static str,
    url: Url,
}

fn device(agent: &ureq::Agent, location: Url, responder: Ipv4Addr) -> Option<Gateway> {
    let mut response = agent.get(location.as_str()).call().ok()?;
    if !response.status().is_success() {
        return None;
    }
    let body = response
        .body_mut()
        .with_config()
        .limit(512 * 1024)
        .read_to_string()
        .ok()?;
    let doc = Document::parse(&body).ok()?;
    let base = Url::parse(&text(&doc, "URLBase")).unwrap_or(location);
    for service in SERVICES {
        for node in doc
            .descendants()
            .filter(|n| n.tag_name().name() == "service")
        {
            let child = |tag: &str| {
                node.children()
                    .find(|n| n.tag_name().name() == tag)
                    .and_then(|n| n.text())
                    .unwrap_or_default()
                    .trim()
            };
            if child("serviceType") == service
                && !child("controlURL").is_empty()
                && let Ok(url) = base.join(child("controlURL"))
                && on_device(&url, responder)
            {
                return Some(Gateway {
                    agent: agent.clone(),
                    service,
                    url,
                });
            }
        }
    }
    None
}

pub(super) fn discover(local: Ipv4Addr) -> Option<Gateway> {
    search(local, SEARCH)
}

fn search(local: Ipv4Addr, target_addr: &str) -> Option<Gateway> {
    let socket = UdpSocket::bind((local, 0)).ok()?;
    socket.set_multicast_ttl_v4(1).ok()?;
    for target in [
        "urn:schemas-upnp-org:device:InternetGatewayDevice:1",
        SERVICES[1],
        SERVICES[2],
    ] {
        let query = format!(
            "M-SEARCH * HTTP/1.1\r\nHOST: {SEARCH}\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: {target}\r\n\r\n"
        );
        socket.send_to(query.as_bytes(), target_addr).ok()?;
    }
    let agent = http();
    let end = Instant::now() + Duration::from_millis(2600);
    let mut tried = Vec::new();
    let mut buf = [0; 4096];
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        socket.set_read_timeout(Some(left)).ok()?;
        let (len, peer) = socket.recv_from(&mut buf).ok()?;
        if let std::net::SocketAddr::V4(peer) = peer
            && (peer.ip().is_private()
                || super::shared(*peer.ip())
                || local.is_loopback() && peer.ip().is_loopback())
            && let Some(location) = description(&buf[..len], *peer.ip())
            && !tried.contains(&location)
        {
            tried.push(location.clone());
            if let Some(gateway) = device(&agent, location, *peer.ip()) {
                return Some(gateway);
            }
        }
    }
    None
}

impl Gateway {
    fn call(&self, action: &str, args: &str) -> Result<Option<String>> {
        let service = self.service;
        let envelope = format!(
            r#"<?xml version="1.0"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/">
<s:Body><u:{action} xmlns:u="{service}">{args}</u:{action}></s:Body></s:Envelope>"#
        );
        let mut response = self
            .agent
            .post(self.url.as_str())
            .header("Content-Type", "text/xml; charset=\"utf-8\"")
            .header("SOAPAction", format!("\"{service}#{action}\""))
            .send(envelope.as_str())
            .map_err(|_| "Router did not answer")?;
        let body = response
            .body_mut()
            .with_config()
            .limit(64 * 1024)
            .read_to_string()
            .map_err(|_| "Could not read the router response")?;
        let doc = Document::parse(&body).map_err(|_| "Invalid router response")?;
        let error = text(&doc, "errorCode");
        if action == "GetSpecificPortMappingEntry" && error == "714" {
            return Ok(None); // NoSuchEntryInArray
        }
        if error == "725" {
            return Err("The router only supports permanent rules".into());
        }
        if !error.is_empty() {
            return Err(format!("UPnP error {error}"));
        }
        let reply = format!("{action}Response");
        if !response.status().is_success()
            || !doc.descendants().any(|n| n.tag_name().name() == reply)
        {
            return Err("Unexpected router response".into());
        }
        Ok(Some(body))
    }

    pub(super) fn external_address(&self) -> Option<Ipv4Addr> {
        let xml = self.call("GetExternalIPAddress", "").ok()??;
        text(&Document::parse(&xml).ok()?, "NewExternalIPAddress")
            .parse()
            .ok()
    }

    pub(super) fn forward(self, local: SocketAddrV4) -> Result<Lease> {
        let mut tag = [0; 6];
        getrandom::fill(&mut tag).map_err(|e| e.to_string())?;
        let args = format!(
            "<NewRemoteHost></NewRemoteHost><NewExternalPort>{}</NewExternalPort><NewProtocol>TCP</NewProtocol>",
            local.port()
        );
        if self.call("GetSpecificPortMappingEntry", &args)?.is_some() {
            return Err("The router port is already in use".into());
        }
        let lease = Lease {
            args,
            gateway: self,
            local,
            description: format!("Tenchu-{}", data_encoding::BASE32_NOPAD.encode(&tag)),
        };
        lease.add()?;
        Ok(lease)
    }
}

pub(super) struct Lease {
    gateway: Gateway,
    local: SocketAddrV4,
    description: String,
    args: String,
}

enum Rule {
    Other,
    Temporary,
    UnexpectedLease,
}

impl Lease {
    fn rule(&self) -> Rule {
        let Ok(Some(body)) = self.gateway.call("GetSpecificPortMappingEntry", &self.args) else {
            return Rule::Other;
        };
        let Ok(doc) = Document::parse(&body) else {
            return Rule::Other;
        };
        if text(&doc, "NewInternalClient") != self.local.ip().to_string()
            || text(&doc, "NewInternalPort") != self.local.port().to_string()
            || text(&doc, "NewPortMappingDescription") != self.description
        {
            return Rule::Other;
        }
        let enabled = text(&doc, "NewEnabled");
        let seconds = text(&doc, "NewLeaseDuration")
            .parse::<u32>()
            .unwrap_or_default();
        if (enabled == "1" || enabled.eq_ignore_ascii_case("true"))
            && seconds > LEASE / 2
            && seconds <= LEASE
        {
            Rule::Temporary
        } else {
            Rule::UnexpectedLease
        }
    }

    fn add(&self) -> Result<()> {
        let args = format!(
            "{}<NewInternalPort>{}</NewInternalPort><NewInternalClient>{}</NewInternalClient><NewEnabled>1</NewEnabled><NewPortMappingDescription>{}</NewPortMappingDescription><NewLeaseDuration>{LEASE}</NewLeaseDuration>",
            self.args,
            self.local.port(),
            self.local.ip(),
            self.description
        );
        self.gateway.call("AddPortMapping", &args)?;
        if !matches!(self.rule(), Rule::Temporary) {
            return Err("Router did not confirm a temporary rule".into());
        }
        Ok(())
    }

    pub(super) fn renew(&self) -> Result<()> {
        if matches!(self.rule(), Rule::Other) {
            return Err("The temporary router rule changed".into());
        }
        self.add()
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        if !matches!(self.rule(), Rule::Other) {
            let _ = self.gateway.call("DeletePortMapping", &self.args);
        }
    }
}

#[cfg(test)]
mod tests;
