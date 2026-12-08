//! Local mode (ADR-021 section 1): loopback UI, Host and Origin checks, admission.

use crate::support::*;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use guardedsleep_core::pairing::{
    AdmissionChallenge, AdmissionKey, admission_mac, derive_admission_key,
};
use guardedsleep_core::protocol::Role;
use guardedsleep_server::RunningServer;
use guardedsleep_server::lease::{LeaseClock, LeaseConfig};

const PSK: [u8; 32] = [5; 32];

struct Local {
    srv: RunningServer,
    lan: SocketAddr,
    ui: SocketAddr,
    dir: std::path::PathBuf,
}

/// The admit frame of a joiner: it names no room.
fn admit_frame(role: Role, mac: &str) -> serde_json::Value {
    json!({"type":"admit","role":role.as_str(),"protocolVersion":3,"mac":mac})
}

/// The answer of `key`'s holder to a connection's `nonce`.
fn answer(key: &AdmissionKey, nonce: &str, role: Role) -> String {
    let challenge = AdmissionChallenge { nonce, role };
    admission_mac(key, &challenge).unwrap()
}

/// A port nothing listens on right now. The LAN port binds lazily, so a test must know the port
/// before the server does (`--port 0` would give every later bind a new number).
fn free_port() -> u16 {
    let probe = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    probe.local_addr().unwrap().port()
}

/// Local mode with the loopback seam: tests have no private LAN address to connect from.
async fn local(name: &str) -> Local {
    start_local(name, true).await
}

async fn start_local(name: &str, allow_loopback_peers: bool) -> Local {
    start_with(name, allow_loopback_peers, LeaseConfig::default()).await
}

async fn start_with(name: &str, allow_loopback_peers: bool, lease: LeaseConfig) -> Local {
    let dir = web_dir(name);
    let port = free_port();
    let srv = try_run_with(
        &[
            "--no-stun",
            "--local",
            "--ui-port",
            "0",
            "--serve-web",
            dir.to_str().unwrap(),
        ],
        &NO_LIMITS,
        move |mut cfg| {
            cfg.cli.port = port;
            if allow_loopback_peers {
                cfg = cfg.with_lan_loopback_peers();
            }
            cfg.with_lease(lease)
        },
    )
    .await
    .unwrap();
    let lan = SocketAddr::from(([127, 0, 0, 1], port));
    let ui = srv.ui_addrs[0];
    Local { srv, lan, ui, dir }
}

/// Whether something accepts TCP connections on the LAN port.
async fn lan_listens(l: &Local) -> bool {
    tokio::net::TcpStream::connect(l.lan).await.is_ok()
}

/// One call of the loopback admission API.
async fn admission_call(l: &Local, method: &str, room: &str, body: &str) -> u16 {
    let host = format!("localhost:{}", l.ui.port());
    let request = Request {
        method,
        path: &format!("/admission/{room}"),
        headers: &[("Host", &host)],
        body: body.as_bytes(),
    };
    http_request(l.ui, &request).await.0
}

async fn unregister(l: &Local, room: &str) -> u16 {
    admission_call(l, "DELETE", room, "").await
}

async fn register(l: &Local, room: &str, key: &str) -> u16 {
    admission_call(l, "PUT", room, key).await
}

// spec: offline-lan/malicious-website-in-another-tab
#[tokio::test]
async fn local_mode_binds_the_ui_to_loopback_and_checks_host_and_origin() {
    let l = local("host").await;
    assert!(l.ui.ip().is_loopback());
    let port = l.ui.port();
    let ok_host = format!("localhost:{port}");
    let (status, _, body) = http_get(l.ui, "/", &[("Host", &ok_host)]).await;
    assert_eq!(status, 200);
    assert!(body.contains("index-marker"));

    // DNS rebinding: a foreign name pointing at 127.0.0.1.
    let (status, _, _) = http_get(l.ui, "/", &[("Host", &format!("evil.example:{port}"))]).await;
    assert_eq!(status, 403);
    // Right host, wrong port.
    let (status, _, _) = http_get(l.ui, "/", &[("Host", "localhost:1")]).await;
    assert_eq!(status, 403);
    // Cross-site page talking to the loopback UI.
    let host = format!("127.0.0.1:{port}");
    let (status, _, _) = http_get(
        l.ui,
        "/",
        &[("Host", &host), ("Origin", "https://evil.example")],
    )
    .await;
    assert_eq!(status, 403);
    let (status, _, _) = http_get(
        l.ui,
        "/",
        &[
            ("Host", &host),
            ("Origin", &format!("http://localhost:{port}")),
        ],
    )
    .await;
    assert_eq!(status, 200);
    // The same applies to the WebSocket upgrade on loopback.
    assert!(
        Client::try_connect(l.ui, "/", Some("https://evil.example"))
            .await
            .is_err()
    );
    assert!(
        Client::try_connect(l.ui, "/", Some(&format!("http://localhost:{port}")))
            .await
            .is_ok()
    );

    // The LAN port serves no UI and no registration endpoint (it opens with the first key).
    let key = derive_admission_key(&PSK);
    assert_eq!(
        register(&l, "BBBBBBBBBBBBBBBBBBBBBB", &key.to_b64url()).await,
        204
    );
    let (_, _, body) = http_get(l.lan, "/", &[]).await;
    assert_eq!(body, "GuardedSleep signaling\n");
    let register = Request {
        method: "PUT",
        path: &format!("/admission/{ROOM_V3}"),
        headers: &[],
        body: b"x",
    };
    let (status, _, _) = http_request(l.lan, &register).await;
    assert_eq!(
        status, 200,
        "falls through to the banner; nothing is registered"
    );
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

#[tokio::test]
async fn local_mode_admits_only_joiners_that_hold_the_registered_key() {
    let l = local("admit").await;
    let key = derive_admission_key(&PSK);
    assert_eq!(register(&l, ROOM_V3, &key.to_b64url()).await, 204);
    assert_eq!(
        register(&l, ROOM_V3, &key.to_b64url()).await,
        204,
        "idempotent"
    );
    assert_eq!(
        register(&l, ROOM_V3, &derive_admission_key(&[6; 32]).to_b64url()).await,
        409
    );
    assert_eq!(register(&l, ROOM_V3, "not-a-key").await, 400);
    assert_eq!(register(&l, "short", &key.to_b64url()).await, 400);

    // Wrong key.
    let mut bad = Client::connect(l.lan, "/").await;
    let nonce = bad.recv().await["nonce"].as_str().unwrap().to_owned();
    let mac = answer(&derive_admission_key(&[6; 32]), &nonce, Role::Parent);
    bad.send(admit_frame(Role::Parent, &mac)).await;
    assert_eq!(bad.recv().await["code"], "ADMISSION_FAILED");
    assert_eq!(bad.close_code().await, Some(1008));

    // A plain hello is refused.
    let mut plain = Client::connect(l.lan, "/").await;
    assert_eq!(plain.recv().await["type"], "challenge");
    plain.send(hello("parent", ROOM_V3, 3)).await;
    assert_eq!(plain.recv().await["code"], "ADMISSION_REQUIRED");

    // Right key; the replayed first message on a new connection fails.
    let mut good = Client::connect(l.lan, "/").await;
    let nonce = good.recv().await["nonce"].as_str().unwrap().to_owned();
    let mac = answer(&key, &nonce, Role::Parent);
    let admit = admit_frame(Role::Parent, &mac);
    good.send(admit.clone()).await;
    assert_eq!(good.recv().await["type"], "welcome");
    let mut replay = Client::connect(l.lan, "/").await;
    assert_eq!(replay.recv().await["type"], "challenge");
    replay.send(admit).await;
    assert_eq!(replay.recv().await["code"], "ADMISSION_FAILED");

    // Unregistering stops admission for the room.
    let host = format!("localhost:{}", l.ui.port());
    let unregister = Request {
        method: "DELETE",
        path: &format!("/admission/{ROOM_V3}"),
        headers: &[("Host", &host)],
        body: b"",
    };
    let (status, _, _) = http_request(l.ui, &unregister).await;
    assert_eq!(status, 204);
    // That was the last key, so the port is gone; with another key left it still refuses the old
    // key's answer.
    assert!(!lan_listens(&l).await);
    let other = derive_admission_key(&[7; 32]);
    assert_eq!(
        register(&l, "BBBBBBBBBBBBBBBBBBBBBB", &other.to_b64url()).await,
        204
    );
    let mut late = Client::connect(l.lan, "/").await;
    let nonce = late.recv().await["nonce"].as_str().unwrap().to_owned();
    let mac = answer(&key, &nonce, Role::Baby);
    late.send(admit_frame(Role::Baby, &mac)).await;
    assert_eq!(late.recv().await["code"], "ADMISSION_FAILED");
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

#[tokio::test]
async fn unauthenticated_lan_sockets_are_closed_after_five_seconds() {
    let l = local("timeout").await;
    let key = derive_admission_key(&PSK);
    assert_eq!(register(&l, ROOM_V3, &key.to_b64url()).await, 204);
    let mut idle = Client::connect(l.lan, "/").await;
    assert_eq!(idle.recv().await["type"], "challenge");
    let started = std::time::Instant::now();
    assert_eq!(idle.close_code().await, Some(1008));
    let waited = started.elapsed();
    assert!(
        waited >= Duration::from_secs(4) && waited < Duration::from_secs(8),
        "{waited:?}"
    );
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

/// Connects, answers the nonce with `key` and returns the client after its welcome.
async fn admitted(l: &Local, key: &AdmissionKey, role: Role) -> Client {
    let mut c = Client::connect(l.lan, "/").await;
    let nonce = c.recv().await["nonce"].as_str().unwrap().to_owned();
    c.send(admit_frame(role, &answer(key, &nonce, role))).await;
    assert_eq!(c.recv().await["type"], "welcome");
    c
}

#[tokio::test]
async fn no_lan_frame_carries_a_room_id() {
    let l = local("noroom").await;
    let key = derive_admission_key(&PSK);
    assert_eq!(register(&l, ROOM_V3, &key.to_b64url()).await, 204);
    let mut parent = admitted(&l, &key, Role::Parent).await;
    let mut baby = admitted(&l, &key, Role::Baby).await;
    // The parent hears about the baby: a `peer` and a `members` frame.
    parent.recv().await;
    parent.recv().await;
    for client in [&parent, &baby] {
        assert!(client.seen.len() >= 2, "{:?}", client.seen);
        for text in &client.seen {
            assert!(!text.contains("roomId"), "{text}");
            assert!(!text.contains(ROOM_V3), "{text}");
        }
    }
    baby.send(json!({"type":"signal","payload":{"x":1}})).await;
    while parent.recv().await["type"] != "signal" {}
    assert!(parent.seen.iter().all(|t| !t.contains("roomId")));
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

#[tokio::test]
async fn four_pairings_fit_and_the_fifth_is_refused_with_507_until_one_is_removed() {
    let l = local("fifth").await;
    let handles = [
        "AAAAAAAAAAAAAAAAAAAAAA",
        "BBBBBBBBBBBBBBBBBBBBBB",
        "CCCCCCCCCCCCCCCCCCCCCC",
        "DDDDDDDDDDDDDDDDDDDDDD",
        "EEEEEEEEEEEEEEEEEEEEEE",
    ];
    for (n, handle) in (1u8..).zip(&handles[..4]) {
        let key = derive_admission_key(&[n; 32]);
        assert_eq!(register(&l, handle, &key.to_b64url()).await, 204);
    }
    let fifth = derive_admission_key(&[5; 32]);
    assert_eq!(register(&l, handles[4], &fifth.to_b64url()).await, 507);
    // Re-registering a known handle is not a fifth pairing.
    let first = derive_admission_key(&[1; 32]);
    assert_eq!(register(&l, handles[0], &first.to_b64url()).await, 204);
    // The fourth key admits into its own pairing.
    let fourth = derive_admission_key(&[4; 32]);
    let _parent = admitted(&l, &fourth, Role::Parent).await;
    let host = format!("localhost:{}", l.ui.port());
    let unregister = Request {
        method: "DELETE",
        path: &format!("/admission/{}", handles[0]),
        headers: &[("Host", &host)],
        body: b"",
    };
    assert_eq!(http_request(l.ui, &unregister).await.0, 204);
    assert_eq!(register(&l, handles[4], &fifth.to_b64url()).await, 204);
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

#[tokio::test]
async fn the_newest_parent_replaces_the_old_parent_socket() {
    let l = local("replace").await;
    let key = derive_admission_key(&PSK);
    assert_eq!(register(&l, ROOM_V3, &key.to_b64url()).await, 204);
    let mut old = admitted(&l, &key, Role::Parent).await;
    let mut baby = admitted(&l, &key, Role::Baby).await;
    let mut newest = admitted(&l, &key, Role::Parent).await;
    assert_eq!(old.close_code().await, Some(1001));
    // The room works with the new parent.
    newest
        .send(json!({"type":"signal","payload":{"x":2}}))
        .await;
    let mut relayed = None;
    while let Some(m) = baby.next().await {
        if m["type"] == "signal" {
            relayed = Some(m);
            break;
        }
    }
    assert!(relayed.is_some(), "the baby heard from the new parent");
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

// spec: offline-lan/no-pairing-registered
#[tokio::test]
async fn nothing_listens_on_the_lan_before_the_first_key() {
    let l = local("nopair").await;
    assert!(!lan_listens(&l).await, "no key registered yet");
    // The loopback UI is up, the LAN port is not.
    let host = format!("localhost:{}", l.ui.port());
    assert_eq!(http_get(l.ui, "/", &[("Host", &host)]).await.0, 200);
    assert!(!lan_listens(&l).await);
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

// spec: offline-lan/browser-page-tries-the-lan-port
#[tokio::test]
async fn the_lan_port_refuses_every_request_that_carries_an_origin() {
    let l = local("origin").await;
    let key = derive_admission_key(&PSK);
    assert_eq!(register(&l, ROOM_V3, &key.to_b64url()).await, 204);
    for origin in [
        "https://evil.example",
        "http://localhost:8080",
        "http://192.168.1.5:8080",
        "null",
    ] {
        assert!(
            Client::try_connect(l.lan, "/", Some(origin)).await.is_err(),
            "websocket with Origin {origin}"
        );
        let (status, _, _) = http_get(l.lan, "/", &[("Origin", origin)]).await;
        assert_eq!(status, 403, "plain request with Origin {origin}");
    }
    // A native client sends no Origin and still gets its challenge.
    let mut native = Client::connect(l.lan, "/").await;
    assert_eq!(native.recv().await["type"], "challenge");
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

// spec: offline-lan/browser-page-tries-the-lan-port
#[tokio::test]
async fn the_lan_port_refuses_peers_outside_the_private_ranges() {
    // No seam: the test peer is 127.0.0.1, which is not a private LAN address.
    let l = start_local("public-peer", false).await;
    let key = derive_admission_key(&PSK);
    assert_eq!(register(&l, ROOM_V3, &key.to_b64url()).await, 204);
    assert!(Client::try_connect(l.lan, "/", None).await.is_err());
    let (status, _, _) = http_get(l.lan, "/healthz", &[]).await;
    assert_eq!(status, 403);
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

// spec: offline-lan/last-key-deleted
#[tokio::test]
async fn the_lan_port_closes_with_the_last_key_and_drops_its_sockets() {
    let l = local("lastkey").await;
    let (a, b) = ("AAAAAAAAAAAAAAAAAAAAAA", "BBBBBBBBBBBBBBBBBBBBBB");
    let key_a = derive_admission_key(&[1; 32]);
    let key_b = derive_admission_key(&[2; 32]);
    assert_eq!(register(&l, a, &key_a.to_b64url()).await, 204);
    assert!(lan_listens(&l).await, "first key opens the port");
    assert_eq!(register(&l, b, &key_b.to_b64url()).await, 204);
    let mut parent = admitted(&l, &key_a, Role::Parent).await;

    assert_eq!(unregister(&l, a).await, 204);
    assert!(lan_listens(&l).await, "one key is left");
    assert_eq!(unregister(&l, b).await, 204);
    assert!(!lan_listens(&l).await, "the last key closes the port");
    assert!(
        parent.close_code().await.is_some() || parent.next().await.is_none(),
        "an open socket is dropped with the port"
    );

    // A new registration opens it again; deleting an unknown handle changes nothing.
    assert_eq!(unregister(&l, a).await, 204);
    assert!(!lan_listens(&l).await);
    assert_eq!(register(&l, a, &key_a.to_b64url()).await, 204);
    assert!(lan_listens(&l).await);
    let Local { srv, lan, dir, .. } = l;
    srv.shutdown().await;
    assert!(
        tokio::net::TcpStream::connect(lan).await.is_err(),
        "shutdown closes the port"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn a_refused_registration_does_not_open_the_lan_port() {
    let l = local("refused").await;
    assert_eq!(register(&l, ROOM_V3, "not-a-key").await, 400);
    assert!(!lan_listens(&l).await);
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

#[tokio::test]
async fn local_mode_starts_no_stun_responder() {
    let dir = web_dir("nostun");
    let srv = try_run(
        &[
            "--local",
            "--ui-port",
            "0",
            "--stun-port",
            "0",
            "--serve-web",
            dir.to_str().unwrap(),
        ],
        &NO_LIMITS,
    )
    .await
    .unwrap();
    assert!(srv.stun_addr.is_none());
    srv.shutdown().await;
    std::fs::remove_dir_all(dir).unwrap();
}

/// A lease clock the test moves by hand, with a fast sweep so the server notices at once.
fn manual_lease() -> (LeaseConfig, Arc<Mutex<Instant>>) {
    let now = Arc::new(Mutex::new(Instant::now()));
    let source = now.clone();
    let cfg = LeaseConfig {
        sweep: Duration::from_millis(20),
        clock: LeaseClock::new(move || *source.lock().unwrap()),
        ..LeaseConfig::default()
    };
    (cfg, now)
}

/// Waits (bounded) until the LAN port reaches `listening`; the sweeper runs on its own task.
async fn lan_settles(l: &Local, listening: bool) -> bool {
    for _ in 0..100 {
        if lan_listens(l).await == listening {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    false
}

fn advance(now: &Mutex<Instant>, by: Duration) {
    *now.lock().unwrap() += by;
}

// spec: offline-lan/tab-killed-without-cleanup
#[tokio::test]
async fn a_key_nobody_renews_for_30_seconds_is_dropped_and_the_last_one_closes_the_port() {
    let (lease, now) = manual_lease();
    let l = start_with("lease-expiry", true, lease).await;
    let key = derive_admission_key(&PSK);
    let other = derive_admission_key(&[7; 32]);
    let second = "BBBBBBBBBBBBBBBBBBBBBB";
    assert_eq!(register(&l, ROOM_V3, &key.to_b64url()).await, 204);
    advance(&now, Duration::from_secs(20));
    assert_eq!(register(&l, second, &other.to_b64url()).await, 204);
    assert!(lan_listens(&l).await);

    // 31 s after the first key and 11 s after the second: only the first has run out.
    advance(&now, Duration::from_secs(11));
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(lan_listens(&l).await, "the second key still holds the port");
    // The first key is gone, so a joiner with its answer is refused while the second works.
    let mut late = Client::connect(l.lan, "/").await;
    let nonce = late.recv().await["nonce"].as_str().unwrap().to_owned();
    late.send(admit_frame(Role::Baby, &answer(&key, &nonce, Role::Baby)))
        .await;
    assert_eq!(late.recv().await["code"], "ADMISSION_FAILED");

    // The second key runs out too, and with it the port.
    advance(&now, Duration::from_secs(20));
    assert!(
        lan_settles(&l, false).await,
        "the last drop closes the LAN port"
    );
    // A new registration after the drop works again.
    assert_eq!(register(&l, ROOM_V3, &key.to_b64url()).await, 204);
    assert!(lan_listens(&l).await);
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

/// A run of renewals: `rounds` of them, each `step` of lease time after the last.
struct Renewals {
    name: &'static str,
    lease: (LeaseConfig, Arc<Mutex<Instant>>),
    step: Duration,
    rounds: usize,
}

/// Starts a local server with a key registered, runs the renewals, calls `after_each` after every
/// one, and returns the server.
async fn renewed(run: Renewals, mut after_each: impl AsyncFnMut(&Local, &AdmissionKey)) -> Local {
    let Renewals {
        name,
        lease: (lease, now),
        step,
        rounds,
    } = run;
    let l = start_with(name, true, lease).await;
    let key = derive_admission_key(&PSK);
    assert_eq!(register(&l, ROOM_V3, &key.to_b64url()).await, 204);
    for _ in 0..rounds {
        advance(&now, step);
        assert_eq!(
            register(&l, ROOM_V3, &key.to_b64url()).await,
            204,
            "renewal"
        );
        after_each(&l, &key).await;
    }
    l
}

/// A `PUT` that renews a key whose lease has just run out must never lose the key to the sweeper:
/// the registration and the expiry run under one lock. The sweeper ticks every millisecond here,
/// so the old order (key set outside the lock, lease renewed inside) lost keys within a few rounds.
#[tokio::test]
async fn a_renewing_put_that_races_the_sweeper_keeps_its_key() {
    let (mut lease, now) = manual_lease();
    lease.sweep = Duration::from_millis(1);
    let run = Renewals {
        name: "lease-race",
        lease: (lease, now),
        step: Duration::from_secs(30),
        rounds: 200,
    };
    let l = renewed(run, async |l, key| {
        assert!(
            lan_listens(l).await,
            "the port stays open for a renewed key"
        );
        let _parent = admitted(l, key, Role::Parent).await;
    })
    .await;
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

// spec: offline-lan/page-still-open
#[tokio::test]
async fn renewing_every_10_seconds_keeps_the_key_and_the_port() {
    let run = Renewals {
        name: "lease-renew",
        lease: manual_lease(),
        step: Duration::from_secs(10),
        rounds: 6,
    };
    let l = renewed(run, async |_, _| {
        tokio::time::sleep(Duration::from_millis(60)).await
    })
    .await;
    assert!(lan_listens(&l).await, "60 s later the port is still open");
    let key = derive_admission_key(&PSK);
    let _parent = admitted(&l, &key, Role::Parent).await;
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

/// A request of the loopback API with the cookie of the test's choosing (empty: none).
async fn api_call(l: &Local, method: &str, path: &str, cookie: &str) -> u16 {
    let host = format!("localhost:{}", l.ui.port());
    let request = Request {
        method,
        path,
        headers: &[("Host", &host), ("Cookie", cookie)],
        body: b"",
    };
    http_request(l.ui, &request).await.0
}

// spec: offline-lan/local-process-without-the-cookie
#[tokio::test]
async fn the_loopback_api_refuses_a_process_without_the_page_token() {
    let l = local("page-token-refused").await;
    let key = derive_admission_key(&PSK).to_b64url();
    for cookie in [
        "",
        "gs_page=wrong",
        "gs_page=test-page-toke",
        "other=test-page-token",
    ] {
        let room = format!("/admission/{ROOM_V3}");
        assert_eq!(
            api_call(&l, "PUT", &room, cookie).await,
            403,
            "PUT {cookie:?}"
        );
        assert_eq!(
            api_call(&l, "DELETE", &room, cookie).await,
            403,
            "DELETE {cookie:?}"
        );
        assert_eq!(
            api_call(&l, "GET", "/lan", cookie).await,
            403,
            "/lan {cookie:?}"
        );
        assert_eq!(
            api_call(&l, "GET", "/lan/candidates", cookie).await,
            403,
            "/lan/candidates {cookie:?}"
        );
        let host = format!("localhost:{}", l.ui.port());
        let refused = Client::try_connect_with_cookie(
            l.ui,
            "/lan-bridge",
            Some(&format!("http://{host}")),
            Some(cookie),
        )
        .await;
        assert!(refused.is_err(), "/lan-bridge {cookie:?}");
    }
    assert!(!lan_listens(&l).await, "a refused PUT opens nothing");
    // The same calls with the cookie work, and nothing was registered by the refused ones.
    assert_eq!(register(&l, ROOM_V3, &key).await, 204);
    assert_eq!(unregister(&l, ROOM_V3).await, 204);
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

// spec: offline-lan/browser-opens-the-app
#[tokio::test]
async fn the_first_navigation_gets_the_cookie_once_and_nothing_else_does() {
    let l = local("page-token-issue").await;
    let host = format!("localhost:{}", l.ui.port());
    let get = |accept: &'static str| {
        let host = host.clone();
        async move {
            http_get(
                l.ui,
                "/",
                &[("Host", &host), ("Cookie", ""), ("Accept", accept)],
            )
            .await
        }
    };
    let (status, headers, _) = get("application/json").await;
    assert_eq!(status, 200);
    assert!(
        !headers.contains("set-cookie"),
        "only a navigation gets it: {headers}"
    );
    let (status, headers, _) = get("text/html,application/xhtml+xml").await;
    assert_eq!(status, 200);
    assert!(
        headers.contains("set-cookie: gs_page=test-page-token; samesite=strict; httponly; path=/"),
        "{headers}"
    );
    assert!(headers.contains("cache-control: no-store"), "{headers}");
    assert!(
        !headers.contains("secure"),
        "plain http on loopback: {headers}"
    );
    let (_, headers, _) = get("text/html").await;
    assert!(
        !headers.contains("set-cookie"),
        "handed out once: {headers}"
    );
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}
