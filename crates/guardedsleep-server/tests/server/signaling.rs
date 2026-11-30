//! Signaling over WebSocket: rooms, caps, limits and liveness.

use crate::support::*;
use std::time::Duration;

use guardedsleep_server::RunningServer;
use serde_json::Value;

#[tokio::test]
async fn health_endpoint_and_banner() {
    let srv = run(&[], &NO_LIMITS).await;
    let addr = srv.signaling_addr;
    let (status, head, body) = http_get(addr, "/healthz", &[]).await;
    assert_eq!((status, body.as_str()), (200, "ok\n"));
    assert!(head.contains("cache-control: no-store"));
    assert!(head.contains("x-content-type-options: nosniff"));
    let (_, _, body) = http_get(addr, "/signaling/healthz?probe=1", &[]).await;
    assert_eq!(body, "ok\n");
    let (status, head, body) = http_get(addr, "/", &[]).await;
    assert_eq!((status, body.as_str()), (200, "GuardedSleep signaling\n"));
    assert!(head.contains("x-frame-options: deny"));
    srv.shutdown().await;
}

#[tokio::test]
async fn websocket_upgrades_on_any_path_and_answers_ping() {
    let srv = run(&[], &NO_LIMITS).await;
    for path in ["/", "/signaling", "/a/b/c"] {
        let mut c = Client::connect(srv.signaling_addr, path).await;
        c.send(json!({"type":"ping"})).await;
        assert_eq!(c.recv().await["type"], "pong");
    }
    srv.shutdown().await;
}

#[tokio::test]
async fn hello_and_signal_relay_between_baby_and_parent() {
    let srv = run(&[], &NO_LIMITS).await;
    let mut baby = join(srv.signaling_addr, "baby", ROOM_V3, 3).await;
    let welcome = read_join(&mut baby).await;

    let mut parent = join(srv.signaling_addr, "parent", ROOM_V3, 3).await;
    assert_eq!(parent.recv().await["type"], "welcome");
    assert_eq!(parent.recv().await["type"], "members");
    let peer = parent.recv().await;
    assert_eq!(peer["peerId"], welcome["clientId"]);
    assert_eq!(baby.recv().await["type"], "members");
    assert_eq!(baby.recv().await["type"], "peer");

    baby.send(json!({"type":"signal","roomId":ROOM_V3,"payload":{"smoke":true}}))
        .await;
    let relayed = parent.recv().await;
    assert_eq!(relayed["type"], "signal");
    assert_eq!(relayed["from"], welcome["clientId"]);
    assert_eq!(relayed["payload"]["smoke"], true);

    parent
        .send(json!({"type":"signal","roomId":ROOM_V3,"payload":2}))
        .await;
    assert_eq!(baby.recv().await["payload"], 2);
    srv.shutdown().await;
}

#[tokio::test]
async fn second_baby_is_refused_and_closed() {
    let srv = run(&[], &NO_LIMITS).await;
    let mut a = join(srv.signaling_addr, "baby", "r-baby-twice", 2).await;
    assert_eq!(a.recv().await["type"], "welcome");
    let mut b = join(srv.signaling_addr, "baby", "r-baby-twice", 2).await;
    assert_eq!(b.recv().await["code"], "BABY_TAKEN");
    assert_eq!(b.close_code().await, Some(1008));
    srv.shutdown().await;
}

/// Two parents join `r-cap` on a server with `env`; returns what the second one is told.
async fn second_parent_answer(env: &[(&str, &str)]) -> Value {
    let srv = run(&[], env).await;
    let mut p1 = join(srv.signaling_addr, "parent", "r-cap", 2).await;
    assert_eq!(p1.recv().await["type"], "welcome");
    let mut p2 = join(srv.signaling_addr, "parent", "r-cap", 2).await;
    let answer = p2.recv().await;
    srv.shutdown().await;
    answer
}

#[tokio::test]
async fn one_parent_per_room_by_default_and_configurable() {
    let refused = second_parent_answer(&NO_LIMITS).await;
    assert_eq!(refused["code"], "PARENT_CAP");
    let allowed = second_parent_answer(&no_limits_but(&[("SIGNALING_MAX_PARENTS", "2")])).await;
    assert_eq!(allowed["type"], "welcome");
}

/// A server that lets one client address `hello_per_min` joins a minute.
async fn hello_limited(hello_per_min: &'static str) -> RunningServer {
    let env = [
        ("SIGNALING_HELLO_RATE_PER_MIN", hello_per_min),
        ("SIGNALING_NEW_ROOM_RATE_PER_MIN", "0"),
    ];
    run(&[], &env).await
}

#[tokio::test]
async fn hello_attempts_are_rate_limited_per_client_address() {
    let srv = hello_limited("2").await;
    for i in 0..2 {
        let mut c = join(srv.signaling_addr, "baby", &format!("r-hello-{i}"), 2).await;
        assert_eq!(c.recv().await["type"], "welcome");
    }
    let mut third = join(srv.signaling_addr, "baby", "r-hello-3", 2).await;
    assert_eq!(third.recv().await["code"], "RATE_LIMITED");
    assert_eq!(third.close_code().await, Some(1008));
    srv.shutdown().await;
}

#[tokio::test]
async fn spoofed_forwarded_for_gives_no_fresh_rate_limit_budget() {
    // Without SIGNALING_TRUST_PROXY, a spoofed header must not give a fresh rate-limit budget.
    let srv = hello_limited("1").await;
    let mut a = join(srv.signaling_addr, "baby", "r-xff-1", 2).await;
    assert_eq!(a.recv().await["type"], "welcome");
    let mut b = join(srv.signaling_addr, "baby", "r-xff-2", 2).await;
    assert_eq!(b.recv().await["code"], "RATE_LIMITED");
    srv.shutdown().await;
}

#[tokio::test]
async fn origin_allowlist_rejects_browser_origins_but_not_native_clients() {
    let env = [
        ("SIGNALING_ALLOWED_ORIGINS", "https://good.example"),
        ("SIGNALING_HELLO_RATE_PER_MIN", "0"),
        ("SIGNALING_NEW_ROOM_RATE_PER_MIN", "0"),
    ];
    let srv = run(&[], &env).await;
    assert!(
        Client::try_connect(srv.signaling_addr, "/", Some("https://evil.example"))
            .await
            .is_err()
    );
    assert!(
        Client::try_connect(srv.signaling_addr, "/", Some("https://good.example"))
            .await
            .is_ok()
    );
    assert!(
        Client::try_connect(srv.signaling_addr, "/", None)
            .await
            .is_ok()
    );
    srv.shutdown().await;
}

#[tokio::test]
async fn pings_do_not_close_a_responsive_client() {
    // tungstenite answers pings on its own; a 2 s interval must keep an idle client connected.
    let env = [("SIGNALING_PING_INTERVAL_MS", "2000")];
    let srv = run(&[], &env).await;
    let mut c = Client::connect(srv.signaling_addr, "/").await;
    c.send(hello("baby", "r-live", 2)).await;
    assert_eq!(c.recv().await["type"], "welcome");
    assert_eq!(c.recv().await["type"], "members");
    assert_eq!(c.recv().await["type"], "peer");
    c.pump(Duration::from_millis(5_500)).await;
    c.send(json!({"type":"ping"})).await;
    assert_eq!(c.recv().await["type"], "pong");
    srv.shutdown().await;
}

#[tokio::test]
async fn one_address_cannot_hold_more_connections_than_the_cap() {
    let srv = run(
        &[],
        &[
            ("SIGNALING_MAX_CONNECTIONS_PER_IP", "2"),
            ("SIGNALING_HELLO_RATE_PER_MIN", "0"),
            ("SIGNALING_NEW_ROOM_RATE_PER_MIN", "0"),
        ],
    )
    .await;
    let mut a = Client::connect(srv.signaling_addr, "/").await;
    let b = Client::connect(srv.signaling_addr, "/").await;
    let mut third = Client::connect(srv.signaling_addr, "/").await;
    assert_eq!(third.close_code().await, Some(1008));
    // The refused socket did not cost the others anything.
    a.send(json!({"type":"ping"})).await;
    assert_eq!(a.recv().await["type"], "pong");
    // A freed slot is usable again.
    drop(b);
    let mut again = None;
    for _ in 0..50 {
        let mut c = Client::connect(srv.signaling_addr, "/").await;
        c.send(json!({"type":"ping"})).await;
        if c.next().await.is_some() {
            again = Some(c);
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(
        again.is_some(),
        "the slot of the dropped socket is free again"
    );
    srv.shutdown().await;
}

#[tokio::test]
async fn a_flooding_socket_is_closed_with_rate_limited() {
    let srv = run(
        &[],
        &[
            ("SIGNALING_FRAME_RATE_UNJOINED_PER_MIN", "5"),
            ("SIGNALING_HELLO_RATE_PER_MIN", "0"),
            ("SIGNALING_NEW_ROOM_RATE_PER_MIN", "0"),
        ],
    )
    .await;
    let mut c = Client::connect(srv.signaling_addr, "/").await;
    for _ in 0..6 {
        c.send(json!({"type":"ping"})).await;
    }
    let mut last = None;
    while let Some(m) = c.next().await {
        last = Some(m);
    }
    assert_eq!(last.unwrap()["code"], "RATE_LIMITED");
    srv.shutdown().await;
}

#[tokio::test]
async fn healthcheck_probe_reports_a_running_server() {
    let srv = run(&[], &NO_LIMITS).await;
    let port = srv.signaling_addr.port();
    assert!(
        tokio::task::spawn_blocking(move || guardedsleep_server::healthcheck(port))
            .await
            .unwrap()
    );
    srv.shutdown().await;
    assert!(
        !tokio::task::spawn_blocking(move || guardedsleep_server::healthcheck(port))
            .await
            .unwrap()
    );
}
