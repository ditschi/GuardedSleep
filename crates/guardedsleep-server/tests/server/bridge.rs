//! The loopback bridge of local mode (`add-offline-lan` task 3.5): a browser parent reaches a LAN
//! listener through `ws://localhost/lan-bridge`. The first frame names the target
//! (`{"type":"target","host":"192.168.1.5","port":8787}`); everything after it is relayed
//! verbatim. The tests use a fake LAN relay on loopback, which only the test seam admits.

use crate::support::*;
use std::net::SocketAddr;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use guardedsleep_server::RunningServer;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{WebSocketStream, accept_async};

const CHALLENGE: &str = r#"{"type":"challenge","nonce":"AAAAAAAAAAAAAAAAAAAAAA"}"#;

/// How the fake LAN listener behaves after the WebSocket handshake.
#[derive(Clone, Copy)]
enum Peer {
    /// A GuardedSleep relay: sends the challenge, then echoes every text frame back unchanged.
    Relay,
    /// Accepts and says nothing.
    Silent,
    /// Accepts and sends something that is not a challenge.
    Other,
}

async fn fake_lan(peer: Peer) -> SocketAddr {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            tokio::spawn(serve_peer(tcp, peer));
        }
    });
    addr
}

type Served = WebSocketStream<TcpStream>;

async fn serve_peer(tcp: TcpStream, peer: Peer) {
    let Ok(mut ws) = accept_async(tcp).await else {
        return;
    };
    match peer {
        Peer::Relay => echo_relay(&mut ws).await,
        Peer::Silent => drain(&mut ws).await,
        Peer::Other => {
            let _ = ws.send(Message::text(r#"{"type":"hello"}"#)).await;
            drain(&mut ws).await;
        }
    }
}

async fn echo_relay(ws: &mut Served) {
    let _ = ws.send(Message::text(CHALLENGE)).await;
    while let Some(Ok(m)) = ws.next().await {
        if let Message::Text(t) = m {
            let _ = ws.send(Message::Text(t)).await;
        }
    }
}

async fn drain(ws: &mut Served) {
    while ws.next().await.is_some() {}
}

struct Bridge {
    srv: RunningServer,
    ui: SocketAddr,
    /// The GuardedSleep LAN port of this server: the only port the bridge may reach.
    lan_port: u16,
}

impl Bridge {
    /// `lan_port`: the configured LAN port; `loopback_targets`: the test seam that lets the
    /// bridge reach a fake listener on 127.0.0.1.
    async fn start(lan_port: u16, loopback_targets: bool) -> Bridge {
        Self::start_with_env(lan_port, loopback_targets, &NO_LIMITS).await
    }

    /// [`Bridge::start`] with the environment limits of the test's choosing.
    async fn start_with_env(lan_port: u16, loopback_targets: bool, env: &[(&str, &str)]) -> Bridge {
        let srv = try_run_with(
            &["--no-stun", "--local", "--ui-port", "0"],
            env,
            move |mut cfg| {
                cfg.cli.port = lan_port;
                if loopback_targets {
                    cfg = cfg.with_lan_loopback_peers();
                }
                cfg
            },
        )
        .await
        .unwrap();
        let ui = srv.ui_addrs[0];
        Bridge { srv, ui, lan_port }
    }

    async fn try_open(&self, origin: Option<&str>) -> Result<Client, impl std::fmt::Debug> {
        let page = format!("http://localhost:{}", self.ui.port());
        Client::try_connect(self.ui, "/lan-bridge", Some(origin.unwrap_or(&page))).await
    }

    async fn open(&self) -> Client {
        self.try_open(None).await.expect("bridge handshake")
    }

    async fn open_to(&self, host: &str, port: u16) -> Client {
        let mut c = self.open().await;
        c.send(json!({"type":"target","host":host,"port":port}))
            .await;
        c
    }
}

/// A bridge whose LAN port is the one of a fake listener of kind `peer`.
async fn bridge_to(peer: Peer) -> Bridge {
    let lan = fake_lan(peer).await;
    Bridge::start(lan.port(), true).await
}

// spec: offline-lan/bridge-target-outside-the-private-ranges
#[tokio::test]
async fn the_bridge_refuses_targets_outside_the_private_ranges() {
    let lan = fake_lan(Peer::Relay).await;
    // Without the seam, not even the fake listener's own loopback address qualifies.
    let b = Bridge::start(lan.port(), false).await;
    for host in [
        "8.8.8.8",
        "169.254.1.1",
        "fe80::1",
        "2001:db8::1",
        "localhost",
        "gs.mydata.rocks",
        "192.168.1.5.nip.io",
        "::ffff:192.168.1.5",
        "127.0.0.1",
        "::1",
        "[fd12::7]",
    ] {
        let mut c = b.open_to(host, b.lan_port).await;
        assert!(c.next().await.is_none(), "{host} must be refused");
    }
    b.srv.shutdown().await;
}

// spec: offline-lan/bridge-target-outside-the-private-ranges
#[tokio::test]
async fn the_bridge_refuses_any_port_but_the_lan_port() {
    let lan = fake_lan(Peer::Relay).await;
    let b = Bridge::start(lan.port(), true).await;
    for port in [lan.port().wrapping_add(1), 80, 443, 0] {
        let mut c = b.open_to("127.0.0.1", port).await;
        assert!(c.next().await.is_none(), "port {port} must be refused");
    }
    b.srv.shutdown().await;
}

#[tokio::test]
async fn the_bridge_refuses_a_first_frame_that_is_not_a_target() {
    let b = bridge_to(Peer::Relay).await;
    for frame in [
        json!({"type":"hello"}),
        json!({"type":"target","host":"127.0.0.1"}),
        json!({"type":"target","host":7,"port":1}),
        json!({"type":"target","host":"127.0.0.1","port":"1"}),
    ] {
        let mut c = b.open().await;
        c.send(frame).await;
        assert!(c.next().await.is_none());
    }
    b.srv.shutdown().await;
}

#[tokio::test]
async fn the_challenge_and_then_frames_are_relayed_both_ways_verbatim() {
    let b = bridge_to(Peer::Relay).await;
    let mut c = b.open_to("127.0.0.1", b.lan_port).await;
    assert_eq!(c.recv().await["type"], "challenge");
    assert_eq!(c.seen[0], CHALLENGE, "relayed byte for byte");
    let frame = json!({"type":"admit","role":"parent","protocolVersion":3,"mac":"x"});
    c.send(frame.clone()).await;
    assert_eq!(c.recv().await, frame);
    assert_eq!(c.seen[1], frame.to_string(), "and back byte for byte");
    b.srv.shutdown().await;
}

// spec: offline-lan/target-that-is-not-a-guardedsleep-listener
#[tokio::test]
async fn the_bridge_closes_when_the_target_stays_silent() {
    let b = bridge_to(Peer::Silent).await;
    let mut c = b.open_to("127.0.0.1", b.lan_port).await;
    // The bridge gives up after a few seconds, inside the client's own wait.
    assert!(c.next().await.is_none());
    b.srv.shutdown().await;
}

// spec: offline-lan/target-that-is-not-a-guardedsleep-listener
#[tokio::test]
async fn the_bridge_closes_when_the_target_sends_no_challenge() {
    let b = bridge_to(Peer::Other).await;
    let mut c = b.open_to("127.0.0.1", b.lan_port).await;
    assert!(c.next().await.is_none(), "nothing of the target is relayed");
    assert!(c.seen.is_empty());
    b.srv.shutdown().await;
}

#[tokio::test]
async fn a_second_target_frame_closes_the_socket() {
    let b = bridge_to(Peer::Relay).await;
    let mut c = b.open_to("127.0.0.1", b.lan_port).await;
    assert_eq!(c.recv().await["type"], "challenge");
    c.send(json!({"type":"target","host":"127.0.0.1","port":b.lan_port}))
        .await;
    assert!(c.next().await.is_none());
    b.srv.shutdown().await;
}

// spec: offline-lan/page-gone-without-a-close
#[tokio::test]
async fn a_page_that_answers_nothing_is_dropped_after_three_ping_periods() {
    let lan = fake_lan(Peer::Relay).await;
    let env = no_limits_but(&[("SIGNALING_PING_INTERVAL_MS", "2000")]);
    let b = Bridge::start_with_env(lan.port(), true, &env).await;
    let mut c = b.open_to("127.0.0.1", b.lan_port).await;
    assert_eq!(c.recv().await["type"], "challenge");
    // The client reads nothing, so no ping is answered: the slot is free again after about 6 s.
    tokio::time::sleep(Duration::from_secs(8)).await;
    assert!(
        c.next().await.is_none(),
        "the bridge gave the silent page up"
    );
    b.srv.shutdown().await;
}

#[tokio::test]
async fn a_binary_frame_from_the_page_closes_the_socket() {
    let b = bridge_to(Peer::Relay).await;
    let mut c = b.open_to("127.0.0.1", b.lan_port).await;
    assert_eq!(c.recv().await["type"], "challenge");
    c.send_binary(b"x").await;
    assert!(c.next().await.is_none());
    b.srv.shutdown().await;
}

#[tokio::test]
async fn at_most_four_bridge_sockets_at_once() {
    let b = bridge_to(Peer::Relay).await;
    let mut held = Vec::new();
    for _ in 0..4 {
        let mut c = b.open_to("127.0.0.1", b.lan_port).await;
        assert_eq!(c.recv().await["type"], "challenge");
        held.push(c);
    }
    assert!(b.try_open(None).await.is_err(), "the fifth is refused");
    // A freed slot is usable again.
    drop(held.pop());
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(b.try_open(None).await.is_ok());
    b.srv.shutdown().await;
}

#[tokio::test]
async fn a_frame_over_the_relay_limit_closes_the_socket() {
    let b = bridge_to(Peer::Relay).await;
    let mut c = b.open_to("127.0.0.1", b.lan_port).await;
    assert_eq!(c.recv().await["type"], "challenge");
    c.send(json!({"type":"signal","pad":"a".repeat(70_000)}))
        .await;
    assert!(c.next().await.is_none());
    b.srv.shutdown().await;
}

#[tokio::test]
async fn the_bridge_is_behind_the_host_and_origin_checks() {
    let b = bridge_to(Peer::Relay).await;
    for origin in ["https://evil.example", "http://localhost:1", "null"] {
        assert!(b.try_open(Some(origin)).await.is_err(), "Origin {origin}");
    }
    // A foreign Host (DNS rebinding) is refused before the upgrade, too.
    let (status, _, _) = http_get(b.ui, "/lan-bridge", &[("Host", "evil.example:1")]).await;
    assert_eq!(status, 403);
    b.srv.shutdown().await;
}

#[tokio::test]
async fn the_public_listener_has_no_bridge() {
    let lan = fake_lan(Peer::Relay).await;
    let srv = run(&[], &[]).await;
    let mut c = Client::connect(srv.signaling_addr, "/lan-bridge").await;
    c.send(json!({"type":"target","host":"127.0.0.1","port":lan.port()}))
        .await;
    // It is only the signaling endpoint: no challenge, and the target is never contacted.
    assert!(c.next().await.is_none_or(|m| m["type"] != "challenge"));
    srv.shutdown().await;
}
