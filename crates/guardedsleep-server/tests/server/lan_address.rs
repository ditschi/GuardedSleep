//! `GET /lan` of local mode (`add-offline-lan` task 3.4): the one private address a PC baby shows
//! in its invite. Tests fix the address through the seam, because a CI host has no known one.

use crate::support::*;
use std::net::IpAddr;

use guardedsleep_server::RunningServer;

/// Local mode on a known LAN port whose address lookup answers `address`.
async fn local_with(address: Option<IpAddr>, port: u16) -> RunningServer {
    try_run_with(
        &["--no-stun", "--local", "--ui-port", "0"],
        &NO_LIMITS,
        move |mut cfg| {
            cfg.cli.port = port;
            cfg.with_lan_address(address)
        },
    )
    .await
    .unwrap()
}

fn free_port() -> u16 {
    let probe = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    probe.local_addr().unwrap().port()
}

async fn get_lan(srv: &RunningServer, headers: &[(&str, &str)]) -> (u16, String) {
    let ui = srv.ui_addrs[0];
    let host = format!("localhost:{}", ui.port());
    let mut all = vec![("Host", host.as_str())];
    all.extend_from_slice(headers);
    let (status, _, body) = http_get(ui, "/lan", &all).await;
    (status, body)
}

#[tokio::test]
async fn lan_reports_the_private_address_and_the_signaling_port() {
    let port = free_port();
    let srv = local_with(Some("192.168.1.20".parse().unwrap()), port).await;
    let (status, body) = get_lan(&srv, &[]).await;
    assert_eq!(status, 200);
    let json: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(json, json!({"host": "192.168.1.20", "port": port}));
    srv.shutdown().await;
}

#[tokio::test]
async fn lan_reports_a_unique_local_ipv6_address_without_brackets() {
    // The core adds the brackets when it builds the `ws://` URL (`LinkInput::LanListener`).
    let srv = local_with(Some("fd12:3456:789a::7".parse().unwrap()), free_port()).await;
    let (_, body) = get_lan(&srv, &[]).await;
    let json: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(json["host"], "fd12:3456:789a::7");
    srv.shutdown().await;
}

/// Decision: no suitable address is a 404 (the page then shows no LAN address).
#[tokio::test]
async fn lan_is_404_when_there_is_no_private_address() {
    let srv = local_with(None, free_port()).await;
    assert_eq!(get_lan(&srv, &[]).await.0, 404);
    srv.shutdown().await;
}

#[tokio::test]
async fn lan_never_reports_a_public_loopback_or_link_local_address() {
    for ip in [
        "8.8.8.8",
        "127.0.0.1",
        "169.254.3.4",
        "fe80::1",
        "2001:db8::1",
    ] {
        let srv = local_with(Some(ip.parse().unwrap()), free_port()).await;
        assert_eq!(get_lan(&srv, &[]).await.0, 404, "{ip}");
        srv.shutdown().await;
    }
}

#[tokio::test]
async fn lan_answers_only_the_guarded_loopback_origin() {
    let srv = local_with(Some("10.0.0.5".parse().unwrap()), free_port()).await;
    let ui = srv.ui_addrs[0];
    let (status, _, _) = http_get(ui, "/lan", &[("Host", "evil.example:80")]).await;
    assert_eq!(status, 403, "foreign Host");
    let (status, _) = get_lan(&srv, &[("Origin", "https://evil.example")]).await;
    assert_eq!(status, 403, "foreign Origin");
    srv.shutdown().await;
}

#[tokio::test]
async fn the_public_listener_has_no_lan_route() {
    let srv = run(&[], &[]).await;
    let (_, _, body) = http_get(srv.signaling_addr, "/lan", &[]).await;
    assert_eq!(body, "GuardedSleep signaling\n");
    srv.shutdown().await;
}
