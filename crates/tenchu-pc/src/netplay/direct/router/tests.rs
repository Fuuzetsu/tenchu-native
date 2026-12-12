use super::*;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    sync::{Arc, Mutex},
    thread,
};

#[derive(Default)]
struct Rules {
    description: String,
    permanent: bool,
    adds: usize,
    deletes: usize,
}

fn respond(body: &str, rules: &mut Rules) -> (u16, String) {
    let request = Document::parse(body).unwrap();
    let action = request
        .descendants()
        .find(|n| n.has_tag_name("Body"))
        .unwrap()
        .first_element_child()
        .unwrap()
        .tag_name()
        .name();
    if action != "GetExternalIPAddress" {
        assert_eq!(text(&request, "NewExternalPort"), "9099");
        assert_eq!(text(&request, "NewProtocol"), "TCP");
    }
    let result = match action {
        "GetExternalIPAddress" => "<NewExternalIPAddress>203.0.113.7</NewExternalIPAddress>".to_string(),
        "GetSpecificPortMappingEntry" if rules.description.is_empty() => {
            return (500,"<Fault><errorCode>714</errorCode></Fault>".into());
        }
        "GetSpecificPortMappingEntry" => format!("<NewInternalPort>9099</NewInternalPort>
            <NewInternalClient>192.168.0.42</NewInternalClient><NewEnabled>1</NewEnabled>
            <NewPortMappingDescription>{}</NewPortMappingDescription><NewLeaseDuration>{}</NewLeaseDuration>",rules.description, if rules.permanent {0} else {597}),
        "AddPortMapping" => {
            assert_eq!(text(&request, "NewInternalClient"),"192.168.0.42");
            assert_eq!(text(&request, "NewInternalPort"),"9099");
            assert_eq!(text(&request, "NewLeaseDuration"), "600");
            rules.adds += 1;
            rules.description = text(&request,"NewPortMappingDescription");
            String::new()
        }
        "DeletePortMapping" => {
            rules.deletes += 1;
            rules.description.clear();
            String::new()
        }
        _ => panic!("unexpected SOAP action {action}"),
    };
    (
        200,
        format!(
            r#"<u:{action}Response xmlns:u="{}">{result}</u:{action}Response>"#,
            SERVICES[0]
        ),
    )
}

#[test]
fn discovery_lease_renewal_and_cleanup_preserve_unrelated_rules() {
    let ssdp = UdpSocket::bind("127.0.0.1:0").unwrap();
    let target = ssdp.local_addr().unwrap().to_string();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let rules = Arc::new(Mutex::new(Rules::default()));
    let state = rules.clone();
    let server = thread::spawn(move || {
        ssdp.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
        let mut buf = [0; 2048];
        let (n, from) = ssdp.recv_from(&mut buf).unwrap();
        assert!(buf[..n].starts_with(b"M-SEARCH * HTTP/1.1\r\n"));
        let reply = format!("HTTP/1.1 200 OK\r\nLoCaTiOn: http://{addr}/igd/root.xml\r\n\r\n");
        ssdp.send_to(reply.as_bytes(), from).unwrap();
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut input = BufReader::new(&stream);
            let mut header = String::new();
            while !header.ends_with("\r\n\r\n") {
                if input.read_line(&mut header).unwrap() == 0 {
                    return;
                }
            }
            let (status, body) = if header.starts_with("GET /igd/root.xml ") {
                (
                    200,
                    format!(
                        "<root><device><serviceList><service><serviceType>{}</serviceType><controlURL>control</controlURL></service></serviceList></device></root>",
                        SERVICES[0]
                    ),
                )
            } else {
                assert!(header.starts_with("POST /igd/control "));
                let n = header
                    .to_ascii_lowercase()
                    .lines()
                    .find_map(|line| {
                        line.strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap();
                let mut buf = vec![0; n];
                input.read_exact(&mut buf).unwrap();
                respond(
                    std::str::from_utf8(&buf).unwrap(),
                    &mut state.lock().unwrap(),
                )
            };
            write!(stream,"HTTP/1.1 {status} Test\r\nContent-Type: text/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
    });
    let gateway = search(Ipv4Addr::LOCALHOST, &target).unwrap();
    assert_eq!(
        gateway.external_address(),
        Some(Ipv4Addr::new(203, 0, 113, 7))
    );
    let another = || {
        device(
            &http(),
            Url::parse(&format!("http://{addr}/igd/root.xml")).unwrap(),
            Ipv4Addr::LOCALHOST,
        )
        .unwrap()
    };
    let local = "192.168.0.42:9099".parse().unwrap();
    let lease = gateway.forward(local).unwrap();
    lease.renew().unwrap();
    assert_eq!(rules.lock().unwrap().adds, 2);
    drop(lease);
    assert_eq!(rules.lock().unwrap().deletes, 1);
    rules.lock().unwrap().permanent = true;
    assert!(another().forward(local).is_err());
    assert_eq!(rules.lock().unwrap().deletes, 2);
    rules.lock().unwrap().permanent = false;
    let lease = another().forward(local).unwrap();
    rules.lock().unwrap().description = "Manual rule".into();
    assert!(lease.renew().is_err());
    drop(lease);
    assert!(another().forward(local).is_err());
    drop(std::net::TcpStream::connect(addr).unwrap());
    server.join().unwrap();
    let rules = rules.lock().unwrap();
    assert_eq!((rules.adds, rules.deletes), (4, 2));
    assert_eq!(rules.description, "Manual rule");
}

#[test]
fn router_urls_cannot_change_devices() {
    let ip = Ipv4Addr::new(192, 168, 0, 1);
    for url in [
        "http://127.0.0.1/",
        "https://192.168.0.1/root.xml",
        "http://other.net/control",
        "http://user@192.168.0.1/",
    ] {
        assert!(description(format!("LOCATION: {url}\r\n").as_bytes(), ip).is_none());
    }
}
