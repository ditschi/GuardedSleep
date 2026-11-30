//! STUN and TURN settings reaching the clients.

use crate::support::*;

const ICE_ENV: [(&str, &str); 5] = [
    ("PUBLIC_HOST", "gs.example.org"),
    ("STUN_URLS", "stun:gs.example.org:3478"),
    ("TURN_URLS", "turn:gs.example.org:3478?transport=udp"),
    ("TURN_SECRET", "integration-test-secret"),
    ("TURN_TTL_S", "90"),
];

#[tokio::test]
async fn turn_credentials_reach_both_members_before_the_room_completes() {
    let srv = run(&[], &[ICE_ENV.as_slice(), NO_LIMITS.as_slice()].concat()).await;
    let addr = srv.signaling_addr;
    let mut baby = Client::connect(addr, "/").await;
    baby.send(hello("baby", ROOM_V3, 3)).await;
    let welcome = baby.recv().await;
    assert_eq!(welcome["iceServers"], json!(["stun:gs.example.org:3478"]));
    assert_eq!(baby.recv().await["type"], "members");
    assert_eq!(baby.recv().await["type"], "peer");

    let mut parent = Client::connect(addr, "/").await;
    parent.send(hello("parent", ROOM_V3, 3)).await;
    assert_eq!(parent.recv().await["type"], "welcome");
    let p = parent.recv().await;
    assert_eq!(parent.recv().await["type"], "members");
    let b = baby.recv().await;
    assert_eq!(baby.recv().await["type"], "members");

    for f in [&p, &b] {
        assert_eq!(f["type"], "ice_servers");
        assert_eq!(f["urls"], json!(["turn:gs.example.org:3478?transport=udp"]));
        assert_eq!(f["ttl"], 90);
        let user = f["username"].as_str().unwrap();
        let (expiry, id) = user.split_once(':').unwrap();
        assert!(expiry.parse::<u64>().is_ok());
        assert_eq!(id.len(), 22, "16 bytes in base64url without padding");
        assert_eq!(f["credential"].as_str().unwrap().len(), 28);
    }
    assert_ne!(p["username"], b["username"], "a credential of its own each");
    assert_ne!(p["credential"], b["credential"]);
    srv.shutdown().await;
}

#[tokio::test]
async fn stun_only_sets_the_welcome_field_and_nothing_configured_sets_nothing() {
    let srv = run(
        &[],
        &[
            ("PUBLIC_HOST", "gs.example.org"),
            ("STUN_URLS", "stun:gs.example.org:3478"),
            NO_LIMITS[0],
            NO_LIMITS[1],
        ],
    )
    .await;
    let addr = srv.signaling_addr;
    let mut baby = Client::connect(addr, "/").await;
    baby.send(hello("baby", ROOM_V3, 3)).await;
    assert!(baby.recv().await["iceServers"].is_array());
    baby.recv().await;
    baby.recv().await;
    let mut parent = Client::connect(addr, "/").await;
    parent.send(hello("parent", ROOM_V3, 3)).await;
    assert_eq!(parent.recv().await["type"], "welcome");
    assert_eq!(parent.recv().await["type"], "members");
    assert_eq!(baby.recv().await["type"], "members");
    srv.shutdown().await;

    let srv = run(&[], &NO_LIMITS).await;
    let mut baby = Client::connect(srv.signaling_addr, "/").await;
    baby.send(hello("baby", ROOM_V3, 3)).await;
    assert!(baby.recv().await.get("iceServers").is_none());
    srv.shutdown().await;
}
