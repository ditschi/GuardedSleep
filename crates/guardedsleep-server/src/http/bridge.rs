//! `ws://localhost/lan-bridge`: how a browser parent in local mode reaches a LAN listener
//! (`add-offline-lan` task 3.5, AGENTS.md section 7.8). A page served from an http loopback origin
//! cannot be allowed to open `ws://192.168.x.y` itself, so the local binary does it for the page.
//!
//! The first client frame names the one target of the socket:
//! `{"type":"target","host":"192.168.1.5","port":8787}`. The bridge accepts only an RFC 1918 or ULA
//! IP literal (no names, no link-local, no loopback, no IPv4-mapped form) on the configured
//! GuardedSleep LAN port (or the phone's fallback port 8789), opens a plain `ws://` client socket to it and closes unless the target
//! sends a valid relay `challenge` at once. After that every frame goes both ways verbatim; the
//! bridge holds no key (admission runs end to end in the WASM core) and a second `target` frame
//! closes the socket. At most four bridge sockets exist at once, each frame is limited like a
//! relay frame, the page must answer the bridge's own heartbeat (a socket that is silent for three
//! relay ping periods is closed, so a killed tab frees its slot) and nothing here logs an address
//! or puts one into an error.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code};
use axum::http::StatusCode;
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use guardedsleep_core::protocol::parse_challenge;
use tokio::net::TcpStream;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};
use tokio::time::{Instant, MissedTickBehavior, interval, timeout};
use tokio_tungstenite::client_async_with_config;
use tokio_tungstenite::tungstenite::Message as Wire;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;

use super::AppState;
use super::response::text;
use crate::lan_address;

/// Bridge sockets at once, all targets together.
const MAX_SOCKETS: usize = 4;
/// How long the page may take to name its target.
const TARGET_WAIT: Duration = Duration::from_secs(5);
/// Connect, handshake and the target's `challenge`, together: a LAN relay answers at once.
const CHALLENGE_WAIT: Duration = Duration::from_secs(3);
/// The port a phone's listener falls back to when its default is taken (`LanListener.kt`), so a PC
/// parent can reach a phone that fell back.
const PHONE_FALLBACK_PORT: u16 = 8789;
/// Silent heartbeat periods after which the page is given up.
const IDLE_PERIODS: u32 = 3;
/// Longest a single send may block before the socket is given up.
const SEND_TIMEOUT: Duration = Duration::from_secs(10);

/// What the bridge may connect to, and the sockets it has left.
pub(crate) struct Bridge {
    lan_port: u16,
    /// Test seam only (`Config::lan_allow_loopback`): tests have no private address to listen on.
    allow_loopback: bool,
    slots: Arc<Semaphore>,
    /// The relay's ping period: the bridge pings the page at the same pace.
    heartbeat: Duration,
}

impl Bridge {
    pub(crate) fn new(lan_port: u16, allow_loopback: bool, heartbeat: Duration) -> Self {
        Self {
            lan_port,
            allow_loopback,
            slots: Arc::new(Semaphore::new(MAX_SOCKETS)),
            heartbeat,
        }
    }

    fn ip_allowed(&self, ip: IpAddr) -> bool {
        // No IPv4-mapped form: the v4 rule is the only door for v4 addresses (`is_private`
        // refuses a mapped address, `to_canonical` is deliberately not applied).
        lan_address::is_private(ip) || (self.allow_loopback && ip.is_loopback())
    }

    fn port_allowed(&self, port: u16) -> bool {
        port != 0 && [self.lan_port, PHONE_FALLBACK_PORT].contains(&port)
    }

    /// The target a first frame names, `None` unless it is exactly a `target` frame for an
    /// allowed address on the LAN port.
    fn target(&self, raw: &str) -> Option<SocketAddr> {
        let frame: serde_json::Value = serde_json::from_str(raw).ok()?;
        let o = frame.as_object()?;
        if o.len() != 3 || o.get("type")?.as_str()? != "target" {
            return None;
        }
        let port = u16::try_from(o.get("port")?.as_u64()?).ok()?;
        if !self.port_allowed(port) {
            return None;
        }
        let ip: IpAddr = o.get("host")?.as_str()?.parse().ok()?;
        self.ip_allowed(ip).then(|| SocketAddr::new(ip, port))
    }
}

pub(super) async fn bridge(State(st): State<AppState>, ws: WebSocketUpgrade) -> Response {
    let Some(bridge) = st.bridge.clone() else {
        return text(StatusCode::NOT_FOUND, "not found\n");
    };
    let Ok(permit) = bridge.slots.clone().try_acquire_owned() else {
        return text(StatusCode::SERVICE_UNAVAILABLE, "too many bridges\n");
    };
    let max = st.max_message_bytes;
    ws.max_message_size(max)
        .max_frame_size(max)
        .on_upgrade(move |socket| {
            Session {
                bridge,
                shutdown: st.shutdown,
                max,
                _permit: permit,
            }
            .run(socket)
        })
}

/// One bridge socket; it holds its slot until it is dropped.
struct Session {
    bridge: Arc<Bridge>,
    shutdown: watch::Receiver<bool>,
    /// The relay frame limit, for both sockets.
    max: usize,
    _permit: OwnedSemaphorePermit,
}

impl Session {
    async fn run(mut self, mut page: WebSocket) {
        let heartbeat = self.bridge.heartbeat;
        let Some(mut lan) = self.open_target(&mut page).await else {
            let frame = CloseFrame {
                code: close_code::POLICY,
                reason: "bridge refused".into(),
            };
            let _ = send_page(&mut page, Message::Close(Some(frame))).await;
            return;
        };
        // The browser answers a WebSocket ping by itself, so a live page is never silent for long;
        // a tab that was killed without a close frame is.
        let mut beat = interval(heartbeat);
        beat.set_missed_tick_behavior(MissedTickBehavior::Delay);
        let mut page_seen = Instant::now();
        loop {
            let open = tokio::select! {
                from_page = page.recv() => match from_page {
                    Some(Ok(m)) => {
                        page_seen = Instant::now();
                        page_to_lan(&mut lan, m).await
                    }
                    _ => false,
                },
                _ = beat.tick() => {
                    page_seen.elapsed() < heartbeat * IDLE_PERIODS
                        && send_page(&mut page, Message::Ping(Vec::new().into())).await
                },
                from_lan = lan.next() => match from_lan {
                    Some(Ok(m)) => lan_to_page(&mut page, m).await,
                    _ => false,
                },
                _ = self.shutdown.changed() => false,
            };
            if !open {
                return;
            }
        }
    }

    /// Reads the target frame, connects, and passes the target's `challenge` on to the page.
    async fn open_target(&self, page: &mut WebSocket) -> Option<Lan> {
        let first = timeout(TARGET_WAIT, page.recv()).await.ok()??.ok()?;
        let Message::Text(raw) = first else {
            return None;
        };
        let addr = self.bridge.target(raw.as_str())?;
        let (lan, challenge) = timeout(CHALLENGE_WAIT, self.connect_challenged(addr))
            .await
            .ok()??;
        send_page(page, Message::Text(challenge.into()))
            .await
            .then_some(lan)
    }

    /// A client socket to `addr` and the text of the valid `challenge` it sent first.
    async fn connect_challenged(&self, addr: SocketAddr) -> Option<(Lan, String)> {
        let tcp = TcpStream::connect(addr).await.ok()?;
        let config = WebSocketConfig::default()
            .max_message_size(Some(self.max))
            .max_frame_size(Some(self.max));
        let (mut lan, _) = client_async_with_config(format!("ws://{addr}/"), tcp, Some(config))
            .await
            .ok()?;
        loop {
            match lan.next().await?.ok()? {
                Wire::Text(t) if parse_challenge(t.as_str()).is_some() => {
                    return Some((lan, t.as_str().to_owned()));
                }
                Wire::Ping(_) | Wire::Pong(_) => {}
                _ => return None,
            }
        }
    }
}

type Lan = tokio_tungstenite::WebSocketStream<TcpStream>;

/// Whether a text frame of the page is a (second) `target` frame. The target frame is the
/// bridge's own protocol, so a second one is refused as protocol hygiene: the one target of a
/// socket never changes (the security rule is the address check, which the first frame passed).
fn is_target_frame(raw: &str) -> bool {
    raw.contains("\"target\"")
        && serde_json::from_str::<serde_json::Value>(raw)
            .is_ok_and(|v| v.get("type").and_then(|t| t.as_str()) == Some("target"))
}

/// Relays one page frame; `false` when the socket is done.
async fn page_to_lan(lan: &mut Lan, m: Message) -> bool {
    let wire = match m {
        Message::Text(t) if is_target_frame(t.as_str()) => return false,
        Message::Text(t) => Wire::text(t.as_str()),
        // The relay speaks text only, and a binary frame from the page is never a relay frame.
        Message::Binary(_) => return false,
        Message::Ping(_) | Message::Pong(_) => return true,
        Message::Close(_) => return false,
    };
    matches!(timeout(SEND_TIMEOUT, lan.send(wire)).await, Ok(Ok(())))
}

/// Relays one frame of the target; `false` when the socket is done.
async fn lan_to_page(page: &mut WebSocket, m: Wire) -> bool {
    let msg = match m {
        Wire::Text(t) => Message::Text(t.as_str().into()),
        Wire::Binary(b) => Message::Binary(b.to_vec().into()),
        Wire::Ping(_) | Wire::Pong(_) | Wire::Frame(_) => return true,
        Wire::Close(_) => return false,
    };
    send_page(page, msg).await
}

async fn send_page(page: &mut WebSocket, msg: Message) -> bool {
    matches!(timeout(SEND_TIMEOUT, page.send(msg)).await, Ok(Ok(())))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PORT: u16 = 8787;

    fn target(bridge: &Bridge, host: &str, port: u16) -> Option<SocketAddr> {
        let frame = serde_json::json!({"type":"target","host":host,"port":port});
        bridge.target(&frame.to_string())
    }

    #[test]
    fn only_private_ip_literals_on_the_lan_port_are_targets() {
        let b = Bridge::new(PORT, false, Duration::from_secs(10));
        for ok in [
            "10.0.0.1",
            "172.16.5.5",
            "192.168.1.5",
            "fc00::1",
            "fd12:3456::9",
        ] {
            assert!(target(&b, ok, PORT).is_some(), "{ok}");
        }
        for bad in [
            "8.8.8.8",
            "172.32.0.1",
            "100.64.0.1",
            "169.254.1.1",
            "fe80::1",
            "127.0.0.1",
            "::1",
            "2001:db8::1",
            "::ffff:192.168.1.5",
            "::192.168.1.5",
            "localhost",
            "192.168.1.5.nip.io",
            "[fd12::1]",
            "192.168.1.5 ",
            "0300.0250.1.5",
        ] {
            assert!(target(&b, bad, PORT).is_none(), "{bad}");
        }
        assert!(target(&b, "192.168.1.5", PORT + 1).is_none());
        assert!(target(&b, "192.168.1.5", 0).is_none());
    }

    #[test]
    fn the_phones_fallback_port_is_a_target_for_private_addresses_only() {
        let b = Bridge::new(PORT, false, Duration::from_secs(10));
        assert!(target(&b, "192.168.1.5", PHONE_FALLBACK_PORT).is_some());
        assert!(target(&b, "8.8.8.8", PHONE_FALLBACK_PORT).is_none());
    }

    #[test]
    fn the_seam_adds_loopback_and_nothing_else() {
        let b = Bridge::new(PORT, true, Duration::from_secs(10));
        assert!(target(&b, "127.0.0.1", PORT).is_some());
        assert!(target(&b, "::1", PORT).is_some());
        assert!(target(&b, "8.8.8.8", PORT).is_none());
        assert!(target(&b, "::ffff:127.0.0.1", PORT).is_none());
    }

    #[test]
    fn a_target_frame_has_exactly_type_host_and_port() {
        let b = Bridge::new(PORT, false, Duration::from_secs(10));
        let ok = r#"{"type":"target","host":"10.0.0.1","port":8787}"#;
        assert!(b.target(ok).is_some());
        for bad in [
            r#"{"type":"target","host":"10.0.0.1","port":8787,"x":1}"#,
            r#"{"type":"target","host":"10.0.0.1"}"#,
            r#"{"type":"target","host":"10.0.0.1","port":"8787"}"#,
            r#"{"type":"target","host":"10.0.0.1","port":70000}"#,
            r#"{"type":"target","host":"10.0.0.1","port":-1}"#,
            r#"{"type":"hello","host":"10.0.0.1","port":8787}"#,
            r#"[]"#,
            "not json",
        ] {
            assert!(b.target(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn only_a_target_typed_frame_counts_as_a_second_target() {
        assert!(is_target_frame(r#"{"type":"target","host":"x","port":1}"#));
        assert!(!is_target_frame(r#"{"type":"signal","note":"target"}"#));
        assert!(!is_target_frame("target"));
    }
}
