# 0035: An HTTP proxy is a local port the app opens, as an SSH tunnel is

- **Status**: Accepted
- **Date**: 2026-11-27
- **Follows**: `docs/decisions/0024-ssh-tunnels.md` (a tunnel is a local port; drivers only dial it), `docs/decisions/0025-supabase-realtime.md`, `docs/decisions/0026-rabbitmq.md`.

## Context

Many companies let nothing out of their network but through an HTTP proxy. Without one, Kemable cannot reach a hosted database from such a network at all. The same need comes from testing: losing the network while listening, or reconnecting after a VPN drops, can only be tried on one app, without cutting the whole machine off, when that app's links go through a proxy the test turns off. Vitro, the tool the manual checks run through, gives each app it starts such a proxy through the usual variables.

What shapes it:

- Every TCP link Kemable opens comes from Rust: the PostgreSQL, SQL Server, Redis and RabbitMQ drivers, Supabase Realtime's WebSocket, the SSH client. The WebView opens none. D1, Firebase and the update check go through `reqwest`, which already reads the proxy variables and Windows' proxy setting (its `system-proxy` feature).
- A proxy's `CONNECT host:port` passes bytes on and decrypts nothing, so TLS stays between Kemable and the server and checks its certificate, Verify full included.
- PostgreSQL opens several links per connection and one more for each cancel request; a driver that opens its own sockets needs them all to go the same way.
- The drivers already dial `ConnectionConfig::dial`, a local address the app sets, while the host still names the server for TLS, SNI and pooler detection (ADR 0024).

## Decision

### The proxy is read from the environment

- `kemable_tunnel::proxy::ProxyRules` is read once at startup (`AppState::proxy`) from the variables every tool reads, lowercase before uppercase as curl does: `ALL_PROXY`, else `HTTPS_PROXY`. `HTTP_PROXY` is for `http://` addresses by convention, and a database link does not follow it. A variable set to nothing counts as not set.
- Only HTTP proxies (`http://user:password@host:port`, the scheme optional, the port 80 when not given). Another scheme (`socks5://`, `https://`) fails the link with `config.invalid` and says so, rather than going around a proxy the network may require.
- `NO_PROXY` lists what goes straight: `*` for everything, a host and every name under it (`corp.local`, `.corp.local` and `*.corp.local` mean the same), an address, or a network (`10.0.0.0/8`). A port after a name is read as the name. This machine's own names and addresses (`localhost`, `127.0.0.0/8`, `::1`) never go through a proxy, listed or not.
- The proxy's login is sent as `Proxy-Authorization: Basic`. It is never shown: messages name the proxy by `host:port` only.
- Windows' own proxy setting (Internet Options) is not read for database links: it is set for browsing, and sending a company's database links to its web proxy would break the many networks where the database is reached directly. `reqwest` reads it for the HTTP engines and the update check, as browsers do.

### A proxy is a local port, and a driver only dials it

- When a connection's host takes a proxy and it has no SSH tunnel, the app opens a `Forward` (`kemable_tunnel::proxy::forward`) before the driver connects: one link goes through the proxy to the host and port and is closed, so a proxy that cannot be reached, refuses the host or wants a login is said then, as a server that cannot be reached is (`driver.connect`, the proxy's answer in the message). Then it listens on `127.0.0.1` and a port the system picks; each link there opens its own `CONNECT`. With no port given, the forward (and an SSH tunnel) goes to the port the driver itself would dial, `EngineInfo::port`: AMQP over TLS listens on 5671, not 5672.
- `ConnectionConfig::dial` points there, as for a tunnel, and the forward lives with the open server in its `Route` (an SSH tunnel or a proxy forward); every session, Live tab, export and cancel request goes through it, Test and the connect form's database list open one for their call.
- The proxy is given the host's name, never an address looked up here: a host only the proxy can resolve, or an IPv6-only one, works, and a lost network fails as it would without a proxy.
- A link the proxy refuses later (the network gone) is reset on the local side, not closed, so the driver sees a connection that failed (`driver.connect`) rather than a server that hung up mid-answer. A link the proxy drops mid-way ends the local link, and the driver says the connection was lost (`driver.lost`) and reconnects as after any drop (ADR 0024, `docs/preview-audit.md` B10). A forward never ends while kept: when the proxy comes back, the next link goes through.
- With an SSH tunnel, the SSH server is what goes through the proxy (`kemable_tunnel::open` takes the proxy, and a reopened tunnel keeps it); the database links then go through the tunnel.
- Supabase Realtime: the app opens a forward to the project's host and port 443 for as long as the listening lasts, and `realtime::listen` takes the `dial` to open its WebSocket there, TLS naming the project.
- RabbitMQ now dials the local end itself (`lapin::Connection::connector`) with TLS naming the broker, so `amqps` goes through a proxy or a tunnel; before, a tunnel was refused with TLS.

## Rationale

The forward reuses the tunnel's shape: the drivers stay as they are, every link of a connection takes the same way whatever opened it (a cancel request too), and the code that speaks `CONNECT` is in one place with its tests.

## Consequences

- With a proxy each link takes one more hop on `127.0.0.1`, as through a tunnel. Without one, nothing changes: no forward is opened.
- One more link at connect, the probe, as a tunnel's first channel: a server may log it as a client that sent nothing.
- SQL Server's named instances need the SQL Server Browser over UDP, which a proxy does not carry: give the port. Azure SQL's redirect to another host and port is dialed straight, not through the proxy.
- Open: a proxy field in Settings for networks that set no variables, and proxies that want NTLM or Kerberos rather than a password.
- The manual steps are in `docs/testing/proxy.md`.

## Alternatives considered

- **`CONNECT` inside each driver** (`tokio_postgres::Config::connect_raw` and the like): exact errors without a local hop, but every driver changes, and PostgreSQL's cancel request needs its own raw link through the proxy each time; RabbitMQ and SSH each need their own path again.
- **Pointing the connection's host at a local forward the tester runs**: Realtime's address comes from the host, so it would be lost, and TLS would check the wrong name.
- **A Windows firewall rule per test**: needs administrator rights and a service that keeps them; the test tool's makers ruled it out.
- **Windows' proxy setting for every link**: see above; it is a browsing setting.
