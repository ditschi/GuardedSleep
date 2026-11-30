//! Local mode (ADR-021 section 1): loopback UI, Host and Origin checks, admission.

use crate::support::*;
use std::net::SocketAddr;
use std::time::Duration;

use guardedsleep_core::pairing::{
    AdmissionChallenge, AdmissionKey, admission_mac, derive_admission_key,
};
use guardedsleep_core::protocol::Role;
use guardedsleep_server::RunningServer;

const PSK: [u8; 32] = [5; 32];

struct Local {
    srv: RunningServer,
    lan: SocketAddr,
    ui: SocketAddr,
    dir: std::path::PathBuf,
}

/// The answer of `key`'s holder to a connection's `nonce`.
fn answer(key: &AdmissionKey, nonce: &str, role: Role) -> String {
    let challenge = AdmissionChallenge {
        nonce,
        role,
        room_id: ROOM_V3,
    };
    admission_mac(key, &challenge).unwrap()
}

async fn local(name: &str) -> Local {
    let dir = web_dir(name);
    let srv = run(
        &[
            "--local",
            "--ui-port",
            "0",
            "--serve-web",
            dir.to_str().unwrap(),
        ],
        &NO_LIMITS,
    )
    .await;
    let lan = srv.signaling_addr;
    let ui = srv.ui_addrs[0];
    Local { srv, lan, ui, dir }
}

async fn register(l: &Local, room: &str, key: &str) -> u16 {
    let host = format!("127.0.0.1:{}", l.ui.port());
    let request = Request {
        method: "PUT",
        path: &format!("/admission/{room}"),
        headers: &[("Host", &host)],
        body: key.as_bytes(),
    };
    http_request(l.ui, &request).await.0
}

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

    // The LAN port serves no UI and no registration endpoint.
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
    bad.send(
        json!({"type":"admit","role":"parent","roomId":ROOM_V3,"protocolVersion":3,"mac":mac}),
    )
    .await;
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
    let admit =
        json!({"type":"admit","role":"parent","roomId":ROOM_V3,"protocolVersion":3,"mac":mac});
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
    let mut late = Client::connect(l.lan, "/").await;
    let nonce = late.recv().await["nonce"].as_str().unwrap().to_owned();
    let mac = answer(&key, &nonce, Role::Baby);
    late.send(json!({"type":"admit","role":"baby","roomId":ROOM_V3,"protocolVersion":3,"mac":mac}))
        .await;
    assert_eq!(late.recv().await["code"], "ADMISSION_FAILED");
    l.srv.shutdown().await;
    std::fs::remove_dir_all(l.dir).unwrap();
}

#[tokio::test]
async fn unauthenticated_lan_sockets_are_closed_after_five_seconds() {
    let l = local("timeout").await;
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
