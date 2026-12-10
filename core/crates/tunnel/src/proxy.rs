//! HTTP proxies (`docs/decisions/0035-proxies.md`): a link to a server opened
//! through an HTTP proxy's `CONNECT`, which only passes bytes on, so TLS is
//! still between Kemable and the server and checks the server's certificate.
//!
//! [`ProxyRules`] reads which proxy a host goes through from the variables
//! every tool reads (`ALL_PROXY`, `HTTPS_PROXY`, `NO_PROXY`). [`forward`] opens
//! a port on `127.0.0.1` whose every link goes through the proxy to one host
//! and port, as an SSH tunnel's does: a driver connects to it
//! (`ConnectionConfig::dial`) and keeps the host for TLS.
//!
//! The proxy is given the server's name, never an address looked up here, so
//! a host the proxy reaches but this machine cannot (an IPv6-only one) works.

use std::fmt;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use kemable_core::config::Secret;
use kemable_core::{CallOptions, DriverError, ErrorCode};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_util::sync::CancellationToken;

/// The variables naming the proxy a raw TCP link takes, in the order read.
/// `HTTP_PROXY` is for `http://` addresses only, by convention, so a
/// database link does not follow it.
const PROXY_VARS: [&str; 4] = ["all_proxy", "ALL_PROXY", "https_proxy", "HTTPS_PROXY"];
const NO_PROXY_VARS: [&str; 2] = ["no_proxy", "NO_PROXY"];

/// The most a proxy's answer to `CONNECT` may hold before its blank line.
const MAX_ANSWER: usize = 8 * 1024;

/// An HTTP proxy: where it listens and the login it asks for, if any.
#[derive(Clone, PartialEq, Eq)]
pub struct Proxy {
    host: String,
    port: u16,
    login: Option<(String, Secret)>,
}

impl fmt::Debug for Proxy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Proxy")
            .field("address", &self.address())
            .field("login", &self.login.as_ref().map(|(user, _)| user))
            .finish()
    }
}

impl Proxy {
    /// Reads `http://user:password@host:port`. The scheme may be left out;
    /// the port is 80 when it is, as for any `http://` address. Any other
    /// scheme (`socks5://`, `https://`) is refused, not ignored, so a proxy a
    /// network requires is never skipped without a word.
    pub fn parse(url: &str) -> Result<Self, DriverError> {
        let url = url.trim();
        let rest = match url.split_once("://") {
            Some((scheme, rest)) if scheme.eq_ignore_ascii_case("http") => rest,
            Some((scheme, _)) => {
                return Err(DriverError::config(format!(
                    "{scheme} proxies are not supported: Kemable goes through an HTTP proxy (http://host:port)"
                )));
            }
            None => url,
        };
        let rest = rest.trim_end_matches('/');
        let (login, address) = match rest.rsplit_once('@') {
            Some((login, address)) => {
                let (user, password) = login.split_once(':').unwrap_or((login, ""));
                (Some((decode(user)?, Secret::new(decode(password)?))), address)
            }
            None => (None, rest),
        };
        let (host, port) = split_host_port(address)
            .ok_or_else(|| DriverError::config(format!("the proxy address {address} is not host:port")))?;
        if host.is_empty() {
            return Err(DriverError::config("the proxy's host is empty"));
        }
        Ok(Self {
            host,
            port: port.unwrap_or(80),
            login: login.filter(|(user, _)| !user.is_empty()),
        })
    }

    /// `host:port`, without the login: what a message may show.
    pub fn address(&self) -> String {
        authority(&self.host, self.port)
    }
}

/// Which proxy each host is reached through: the one the environment names,
/// except for the hosts `NO_PROXY` lists and this machine's own.
#[derive(Debug, Clone, Default)]
pub struct ProxyRules {
    /// The proxy, or why the variable naming it could not be read: said when
    /// a link would take it, never dropped.
    proxy: Option<Result<Proxy, String>>,
    bypass: Vec<Bypass>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Bypass {
    Everything,
    /// A host and every name under it.
    Domain(String),
    Address(IpAddr),
    Network(IpAddr, u8),
}

impl ProxyRules {
    /// No proxy for any host.
    pub fn none() -> Self {
        Self::default()
    }

    /// The rules of this process's environment.
    pub fn from_env() -> Self {
        Self::from_vars(|name| std::env::var(name).ok())
    }

    /// The rules the variables `get` gives say. A variable set to nothing
    /// counts as not set; the lowercase name is read before the uppercase
    /// one, as curl does.
    pub fn from_vars(get: impl Fn(&str) -> Option<String>) -> Self {
        let first = |names: &[&str]| {
            names
                .iter()
                .find_map(|name| get(name).filter(|value| !value.trim().is_empty()))
        };
        let proxy = first(&PROXY_VARS).map(|url| Proxy::parse(&url).map_err(|error| error.message));
        let bypass = first(&NO_PROXY_VARS)
            .map(|list| list.split(',').filter_map(Bypass::parse).collect())
            .unwrap_or_default();
        Self { proxy, bypass }
    }

    /// Whether any host goes through a proxy.
    pub fn is_set(&self) -> bool {
        self.proxy.is_some()
    }

    /// The proxy a link to `host` takes, or `None` to go straight there.
    pub fn for_host(&self, host: &str) -> Result<Option<Proxy>, DriverError> {
        let Some(proxy) = &self.proxy else {
            return Ok(None);
        };
        let host = host
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .to_ascii_lowercase();
        if is_local(&host) || self.bypass.iter().any(|bypass| bypass.covers(&host)) {
            return Ok(None);
        }
        proxy.clone().map(Some).map_err(DriverError::config)
    }
}

impl Bypass {
    fn parse(entry: &str) -> Option<Self> {
        let entry = entry.trim().to_ascii_lowercase();
        if entry.is_empty() {
            return None;
        }
        if entry == "*" {
            return Some(Self::Everything);
        }
        if let Some((address, bits)) = entry.split_once('/') {
            let address = address.trim_start_matches('[').trim_end_matches(']').parse().ok()?;
            return Some(Self::Network(address, bits.parse().ok()?));
        }
        let bare = entry.trim_start_matches('[').trim_end_matches(']');
        if let Ok(address) = bare.parse() {
            return Some(Self::Address(address));
        }
        // `host:port` lists the host for every port; curl reads no port either.
        let host = entry.rsplit_once(':').map_or(entry.as_str(), |(host, _)| host);
        Some(Self::Domain(
            host.trim_start_matches('*').trim_start_matches('.').to_owned(),
        ))
    }

    fn covers(&self, host: &str) -> bool {
        match self {
            Self::Everything => true,
            Self::Domain(domain) => {
                host == domain
                    || host
                        .strip_suffix(domain.as_str())
                        .is_some_and(|start| start.ends_with('.'))
            }
            Self::Address(address) => host.parse::<IpAddr>().is_ok_and(|ip| ip == *address),
            Self::Network(network, bits) => host.parse::<IpAddr>().is_ok_and(|ip| in_network(ip, *network, *bits)),
        }
    }
}

/// This machine's own names and addresses, which no proxy can reach for it.
fn is_local(host: &str) -> bool {
    host == "localhost"
        || host.ends_with(".localhost")
        || host
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.is_loopback() || ip.is_unspecified())
}

fn in_network(ip: IpAddr, network: IpAddr, bits: u8) -> bool {
    match (ip, network) {
        (IpAddr::V4(ip), IpAddr::V4(network)) if bits <= 32 => {
            let mask = u32::MAX.checked_shl(32 - u32::from(bits)).unwrap_or(0);
            u32::from(ip) & mask == u32::from(network) & mask
        }
        (IpAddr::V6(ip), IpAddr::V6(network)) if bits <= 128 => {
            let mask = u128::MAX.checked_shl(128 - u32::from(bits)).unwrap_or(0);
            u128::from(ip) & mask == u128::from(network) & mask
        }
        _ => false,
    }
}

/// `host[:port]`, with an IPv6 address in brackets.
fn split_host_port(address: &str) -> Option<(String, Option<u16>)> {
    if let Some(rest) = address.strip_prefix('[') {
        let (host, after) = rest.split_once(']')?;
        let port = match after.strip_prefix(':') {
            Some(port) => Some(port.parse().ok()?),
            None if after.is_empty() => None,
            None => return None,
        };
        return Some((host.to_owned(), port));
    }
    match address.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') => Some((host.to_owned(), Some(port.parse().ok()?))),
        // More than one colon and no brackets: an IPv6 address with no port.
        Some(_) => Some((address.to_owned(), None)),
        None => Some((address.to_owned(), None)),
    }
}

fn authority(host: &str, port: u16) -> String {
    if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// `%XX` in a URL's login.
fn decode(text: &str) -> Result<String, DriverError> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = text
                .get(at + 1..at + 3)
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
                .ok_or_else(|| DriverError::config("the proxy's login has a broken %-escape"))?;
            out.push(hex);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).map_err(|_| DriverError::config("the proxy's login is not UTF-8"))
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, byte)| n | u32::from(*byte) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// A TCP link to `host`:`port` through `proxy`. A proxy that answers
/// anything but 2xx, or closes the link, fails as a refused connection
/// would, so a driver reports it as it reports a server it cannot reach.
pub async fn connect(proxy: &Proxy, host: &str, port: u16) -> io::Result<TcpStream> {
    let mut stream = TcpStream::connect((proxy.host.as_str(), proxy.port))
        .await
        .map_err(|error| io::Error::new(error.kind(), format!("the proxy {}: {error}", proxy.address())))?;
    let _ = stream.set_nodelay(true);
    let target = authority(host, port);
    let mut request = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n");
    if let Some((user, password)) = &proxy.login {
        let login = base64(format!("{user}:{}", password.expose()).as_bytes());
        request.push_str(&format!("Proxy-Authorization: Basic {login}\r\n"));
    }
    request.push_str("\r\n");
    stream.write_all(request.as_bytes()).await?;

    // One byte at a time, so nothing after the blank line is taken from the
    // server: an SSH server speaks first, maybe in the same packet.
    let mut answer = Vec::with_capacity(128);
    while !answer.ends_with(b"\r\n\r\n") {
        if answer.len() >= MAX_ANSWER {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("the proxy {} answered CONNECT with a head too long", proxy.address()),
            ));
        }
        let mut byte = [0u8; 1];
        if stream.read(&mut byte).await? == 0 {
            return Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                format!("the proxy {} closed the link to {target}", proxy.address()),
            ));
        }
        answer.push(byte[0]);
    }
    let status = String::from_utf8_lossy(&answer);
    let status = status.lines().next().unwrap_or_default().trim().to_owned();
    let code = status
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<u16>().ok());
    match code {
        Some(200..=299) => Ok(stream),
        Some(407) => Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("the proxy {} wants a login it was not given: {status}", proxy.address()),
        )),
        _ => Err(io::Error::new(
            io::ErrorKind::ConnectionRefused,
            format!("the proxy {} did not reach {target}: {status}", proxy.address()),
        )),
    }
}

/// A local port whose every link goes through a proxy to one host and port.
/// Dropping it stops the listener and every link through it.
pub struct Forward {
    local: SocketAddr,
    stop: CancellationToken,
}

impl Forward {
    /// The address a driver connects to: `127.0.0.1` and a port the system chose.
    pub fn local(&self) -> SocketAddr {
        self.local
    }
}

impl Drop for Forward {
    fn drop(&mut self) {
        self.stop.cancel();
    }
}

impl fmt::Debug for Forward {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Forward").field("local", &self.local).finish()
    }
}

/// Opens a [`Forward`] to `host`:`port` through `proxy`. One link goes
/// through first and is closed, so a proxy that cannot be reached, refuses
/// the host or wants a login is said here, as a server that cannot be
/// reached is; `options` bounds that, not the forward's life.
pub async fn forward(proxy: Proxy, host: &str, port: u16, options: &CallOptions) -> Result<Forward, DriverError> {
    let probe = options
        .run(async { connect(&proxy, host, port).await.map_err(connect_error) })
        .await?;
    drop(probe);
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .map_err(|error| DriverError::new(ErrorCode::Io, error.to_string()))?;
    let local = listener
        .local_addr()
        .map_err(|error| DriverError::new(ErrorCode::Io, error.to_string()))?;
    let stop = CancellationToken::new();
    tokio::spawn(serve(listener, Arc::new(proxy), host.to_owned(), port, stop.clone()));
    Ok(Forward { local, stop })
}

/// A failed link through the proxy, as the code a server that cannot be
/// reached gets; the message keeps what the proxy said.
pub fn connect_error(error: io::Error) -> DriverError {
    let code = match error.kind() {
        io::ErrorKind::TimedOut => ErrorCode::Timeout,
        _ => ErrorCode::Connect,
    };
    DriverError::new(code, error.to_string())
}

async fn serve(listener: TcpListener, proxy: Arc<Proxy>, host: String, port: u16, stop: CancellationToken) {
    loop {
        tokio::select! {
            () = stop.cancelled() => break,
            accepted = listener.accept() => {
                let Ok((socket, _)) = accepted else { continue };
                let proxy = Arc::clone(&proxy);
                let host = host.clone();
                let stop = stop.clone();
                tokio::spawn(async move {
                    tokio::select! {
                        () = stop.cancelled() => {}
                        () = link(socket, &proxy, &host, port) => {}
                    }
                });
            }
        }
    }
}

/// One link: through the proxy to the host, and the bytes copied both ways
/// until either side closes. When the proxy refuses, the local link is
/// reset rather than closed, so the driver sees a connection that failed,
/// not a server that hung up mid-answer.
async fn link(mut socket: TcpStream, proxy: &Proxy, host: &str, port: u16) {
    let _ = socket.set_nodelay(true);
    match connect(proxy, host, port).await {
        Ok(mut upstream) => {
            let _ = tokio::io::copy_bidirectional(&mut socket, &mut upstream).await;
        }
        Err(_) => {
            let _ = socket.set_zero_linger();
        }
    }
}

#[cfg(test)]
mod tests;
