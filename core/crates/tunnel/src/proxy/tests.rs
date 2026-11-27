//! The proxy rules, and links through a small CONNECT proxy inside the tests
//! to an echo server.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kemable_core::{CallOptions, ErrorCode};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::{Proxy, ProxyRules, base64, connect, forward};

fn rules(vars: &[(&str, &str)]) -> ProxyRules {
    let vars: HashMap<String, String> = vars.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
    ProxyRules::from_vars(|name| vars.get(name).cloned())
}

fn address(rules: &ProxyRules, host: &str) -> Option<String> {
    rules.for_host(host).unwrap().map(|proxy| proxy.address())
}

#[test]
fn a_proxy_url_gives_its_host_port_and_login() {
    let proxy = Proxy::parse("http://vitro:t%40ken@127.0.0.1:8899/").unwrap();
    assert_eq!(proxy.address(), "127.0.0.1:8899");
    let (user, password) = proxy.login.clone().unwrap();
    assert_eq!((user.as_str(), password.expose()), ("vitro", "t@ken"));
    // The password never shows in a log.
    assert!(!format!("{proxy:?}").contains("t@ken"));

    assert_eq!(Proxy::parse("proxy.corp:3128").unwrap().address(), "proxy.corp:3128");
    assert_eq!(Proxy::parse("HTTP://proxy.corp").unwrap().address(), "proxy.corp:80");
    assert_eq!(Proxy::parse("http://[::1]:8080").unwrap().address(), "[::1]:8080");
    assert!(Proxy::parse("http://proxy.corp").unwrap().login.is_none());
}

#[test]
fn a_proxy_that_is_not_http_is_refused_by_name() {
    let error = Proxy::parse("socks5://127.0.0.1:1080").unwrap_err();
    assert_eq!(error.code, ErrorCode::ConfigInvalid);
    assert!(error.message.contains("socks5"));
    assert!(Proxy::parse("http://host:port").is_err());
    assert!(Proxy::parse("http://user@").is_err());
}

#[test]
fn the_variables_are_read_in_either_case_and_lowercase_first() {
    assert!(!rules(&[]).is_set());
    assert_eq!(
        address(&rules(&[("HTTPS_PROXY", "p:1")]), "db.example.com").as_deref(),
        Some("p:1")
    );
    assert_eq!(
        address(&rules(&[("https_proxy", "p:2")]), "db.example.com").as_deref(),
        Some("p:2")
    );
    assert_eq!(
        address(
            &rules(&[("ALL_PROXY", "a:1"), ("HTTPS_PROXY", "h:1")]),
            "db.example.com"
        )
        .as_deref(),
        Some("a:1")
    );
    assert_eq!(
        address(&rules(&[("all_proxy", "lower:1"), ("ALL_PROXY", "upper:1")]), "x.com").as_deref(),
        Some("lower:1")
    );
    // Set to nothing is not set.
    assert_eq!(
        address(&rules(&[("ALL_PROXY", " "), ("HTTPS_PROXY", "h:1")]), "x.com").as_deref(),
        Some("h:1")
    );
    // HTTP_PROXY is for http:// addresses, not a database's link.
    assert!(!rules(&[("HTTP_PROXY", "p:1")]).is_set());
}

#[test]
fn no_proxy_lists_hosts_domains_addresses_and_networks() {
    let rules = rules(&[
        ("HTTPS_PROXY", "p:1"),
        (
            "NO_PROXY",
            " Corp.Local, .internal, *.dev.test, 10.0.0.0/8, 192.168.1.5, [fd00::1], db.port:5432",
        ),
    ]);
    for direct in [
        "corp.local",
        "db.corp.local",
        "a.internal",
        "x.dev.test",
        "10.2.3.4",
        "192.168.1.5",
        "fd00::1",
        "[fd00::1]",
        "db.port",
    ] {
        assert_eq!(address(&rules, direct), None, "{direct} goes straight");
    }
    for proxied in [
        "notcorp.local",
        "internal.com",
        "11.0.0.1",
        "192.168.1.6",
        "fd00::2",
        "db.example.com",
    ] {
        assert_eq!(
            address(&rules, proxied).as_deref(),
            Some("p:1"),
            "{proxied} goes through the proxy"
        );
    }
}

#[test]
fn this_machine_never_goes_through_a_proxy() {
    let rules = rules(&[("ALL_PROXY", "p:1")]);
    for local in [
        "localhost",
        "LOCALHOST",
        "app.localhost",
        "127.0.0.1",
        "127.5.6.7",
        "::1",
        "[::1]",
    ] {
        assert_eq!(address(&rules, local), None, "{local}");
    }
}

#[test]
fn no_proxy_star_turns_the_proxy_off() {
    assert_eq!(
        address(&rules(&[("ALL_PROXY", "p:1"), ("no_proxy", "*")]), "db.example.com"),
        None
    );
}

#[test]
fn a_proxy_variable_that_cannot_be_read_fails_the_link_instead_of_being_skipped() {
    let rules = rules(&[("ALL_PROXY", "socks5://p:1080")]);
    assert!(rules.is_set());
    assert_eq!(
        rules.for_host("db.example.com").unwrap_err().code,
        ErrorCode::ConfigInvalid
    );
    // A host the proxy is not for is not held up by it.
    assert_eq!(rules.for_host("localhost").unwrap(), None);
}

#[test]
fn base64_matches_the_rfc_examples() {
    for (plain, coded) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(base64(plain.as_bytes()), coded);
    }
}

/// What the test proxy saw, and how it answers.
#[derive(Default)]
struct Seen {
    requests: Vec<String>,
}

/// A CONNECT proxy: answers `answer` to every request; on 200 it links the
/// client to the target it named. Returns its address.
async fn test_proxy(answer: &'static str, seen: Arc<Mutex<Seen>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    tokio::spawn(async move {
        while let Ok((mut client, _)) = listener.accept().await {
            let seen = Arc::clone(&seen);
            tokio::spawn(async move {
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    if client.read(&mut byte).await.unwrap_or(0) == 0 {
                        return;
                    }
                    head.push(byte[0]);
                }
                let head = String::from_utf8(head).unwrap();
                let target = head.split_whitespace().nth(1).unwrap_or_default().to_owned();
                seen.lock().unwrap().requests.push(head);
                client.write_all(answer.as_bytes()).await.unwrap();
                if answer.starts_with("HTTP/1.1 200")
                    && let Ok(mut server) = TcpStream::connect(target).await
                {
                    let _ = tokio::io::copy_bidirectional(&mut client, &mut server).await;
                }
            });
        }
    });
    address
}

/// Sends back what it is sent, after saying hello first (as an SSH server does).
async fn echo_server() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            tokio::spawn(async move {
                socket.write_all(b"hello\n").await.unwrap();
                let (mut read, mut write) = socket.split();
                let _ = tokio::io::copy(&mut read, &mut write).await;
            });
        }
    });
    port
}

async fn read_some(stream: &mut TcpStream, len: usize) -> Vec<u8> {
    let mut buffer = vec![0u8; len];
    tokio::time::timeout(Duration::from_secs(5), stream.read_exact(&mut buffer))
        .await
        .unwrap()
        .unwrap();
    buffer
}

#[tokio::test]
async fn connect_names_the_host_sends_the_login_and_keeps_the_servers_first_bytes() {
    let seen = Arc::new(Mutex::new(Seen::default()));
    let proxy = test_proxy(
        "HTTP/1.1 200 Connection established\r\nVia: test\r\n\r\n",
        Arc::clone(&seen),
    )
    .await;
    let port = echo_server().await;
    let proxy = Proxy::parse(&format!("http://vitro:secret@{proxy}")).unwrap();

    let mut stream = connect(&proxy, "127.0.0.1", port).await.unwrap();
    // The server's greeting came right after the proxy's answer: none of it was eaten.
    assert_eq!(read_some(&mut stream, 6).await, b"hello\n");
    stream.write_all(b"ping").await.unwrap();
    assert_eq!(read_some(&mut stream, 4).await, b"ping");

    let request = seen.lock().unwrap().requests[0].clone();
    assert!(
        request.starts_with(&format!("CONNECT 127.0.0.1:{port} HTTP/1.1\r\n")),
        "{request}"
    );
    assert!(request.contains(&format!("Host: 127.0.0.1:{port}\r\n")));
    assert!(request.contains(&format!("Proxy-Authorization: Basic {}\r\n", base64(b"vitro:secret"))));
}

#[tokio::test]
async fn connect_gives_the_proxy_the_name_not_an_address() {
    let seen = Arc::new(Mutex::new(Seen::default()));
    let proxy = test_proxy("HTTP/1.1 503 Service Unavailable\r\n\r\n", Arc::clone(&seen)).await;
    let proxy = Proxy::parse(&proxy).unwrap();
    let _ = connect(&proxy, "only-the-proxy-knows.invalid", 5432).await;
    let _ = connect(&proxy, "2001:db8::1", 6543).await;
    let requests = seen.lock().unwrap().requests.clone();
    assert!(requests[0].starts_with("CONNECT only-the-proxy-knows.invalid:5432 HTTP/1.1"));
    assert!(requests[1].starts_with("CONNECT [2001:db8::1]:6543 HTTP/1.1"));
    assert!(!requests[0].contains("Proxy-Authorization"));
}

#[tokio::test]
async fn a_refusing_proxy_fails_as_a_refused_connection() {
    let seen = Arc::new(Mutex::new(Seen::default()));
    let refusing = test_proxy("HTTP/1.1 503 Service Unavailable\r\n\r\n", Arc::clone(&seen)).await;
    let error = connect(&Proxy::parse(&refusing).unwrap(), "db.example.com", 5432)
        .await
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::ConnectionRefused);
    assert!(error.to_string().contains("503"), "{error}");

    let wants_login = test_proxy("HTTP/1.1 407 Proxy Authentication Required\r\n\r\n", seen).await;
    let error = connect(&Proxy::parse(&wants_login).unwrap(), "db.example.com", 5432)
        .await
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
}

#[tokio::test]
async fn a_forward_carries_every_link_through_the_proxy() {
    let seen = Arc::new(Mutex::new(Seen::default()));
    let proxy = test_proxy("HTTP/1.1 200 OK\r\n\r\n", Arc::clone(&seen)).await;
    let port = echo_server().await;
    let forward = forward(
        Proxy::parse(&proxy).unwrap(),
        "127.0.0.1",
        port,
        &CallOptions::default(),
    )
    .await
    .unwrap();
    assert!(forward.local().ip().is_loopback());
    for _ in 0..2 {
        let mut link = TcpStream::connect(forward.local()).await.unwrap();
        assert_eq!(read_some(&mut link, 6).await, b"hello\n");
        link.write_all(b"abc").await.unwrap();
        assert_eq!(read_some(&mut link, 3).await, b"abc");
    }
    // The probe, then one CONNECT for each link.
    assert_eq!(seen.lock().unwrap().requests.len(), 3);

    let local = forward.local();
    drop(forward);
    let mut closed = false;
    for _ in 0..1000 {
        if TcpStream::connect(local).await.is_err() {
            closed = true;
            break;
        }
        tokio::task::yield_now().await;
    }
    assert!(closed, "the port closes with the forward");
}

#[tokio::test]
async fn a_forward_through_a_refusing_proxy_is_not_opened() {
    let seen = Arc::new(Mutex::new(Seen::default()));
    let proxy = test_proxy("HTTP/1.1 502 Bad Gateway\r\n\r\n", seen).await;
    let error = forward(
        Proxy::parse(&proxy).unwrap(),
        "db.example.com",
        5432,
        &CallOptions::default(),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, ErrorCode::Connect);
    assert!(error.message.contains("502"), "{}", error.message);
}

/// A proxy that lets the first CONNECT through (the forward's probe) and
/// answers 503 after: a network that goes away once the forward is open.
async fn proxy_that_goes_down(target: u16) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    tokio::spawn(async move {
        let mut first = true;
        while let Ok((mut client, _)) = listener.accept().await {
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                if client.read(&mut byte).await.unwrap_or(0) == 0 {
                    break;
                }
                head.push(byte[0]);
            }
            if first {
                first = false;
                let _ = client.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await;
                let _ = TcpStream::connect(("127.0.0.1", target)).await;
            } else {
                let _ = client.write_all(b"HTTP/1.1 503 Service Unavailable\r\n\r\n").await;
            }
        }
    });
    address
}

#[tokio::test]
async fn a_link_the_proxy_refuses_after_the_forward_opened_fails_like_a_refused_connection() {
    let port = echo_server().await;
    let proxy = proxy_that_goes_down(port).await;
    let forward = forward(
        Proxy::parse(&proxy).unwrap(),
        "127.0.0.1",
        port,
        &CallOptions::default(),
    )
    .await
    .unwrap();
    let mut link = TcpStream::connect(forward.local()).await.unwrap();
    let _ = link.write_all(b"startup").await;
    let mut buffer = [0u8; 8];
    let read = tokio::time::timeout(Duration::from_secs(5), link.read(&mut buffer))
        .await
        .unwrap();
    // Reset, not a polite close: the driver says it could not connect.
    assert!(read.is_err(), "{read:?}");

    let unreachable = Proxy::parse("127.0.0.1:1").unwrap();
    let error = connect(&unreachable, "db.example.com", 5432).await.unwrap_err();
    assert!(error.to_string().contains("127.0.0.1:1"), "{error}");
}

#[tokio::test]
async fn a_forward_ends_its_link_when_the_proxy_drops_it() {
    // A proxy that says 200 and then hangs up: as a network that goes away does.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let accepted = Arc::new(Mutex::new(0usize));
    let count = Arc::clone(&accepted);
    tokio::spawn(async move {
        while let Ok((mut client, _)) = listener.accept().await {
            *count.lock().unwrap() += 1;
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                if client.read(&mut byte).await.unwrap_or(0) == 0 {
                    break;
                }
                head.push(byte[0]);
            }
            let _ = client.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await;
            drop(client);
        }
    });
    let forward = forward(
        Proxy::parse(&address).unwrap(),
        "db.example.com",
        5432,
        &CallOptions::default(),
    )
    .await
    .unwrap();
    let mut link = TcpStream::connect(forward.local()).await.unwrap();
    let mut buffer = [0u8; 8];
    let read = tokio::time::timeout(Duration::from_secs(5), link.read(&mut buffer))
        .await
        .unwrap();
    assert!(matches!(read, Ok(0) | Err(_)), "the driver sees the link end");
    assert_eq!(*accepted.lock().unwrap(), 2);
}
