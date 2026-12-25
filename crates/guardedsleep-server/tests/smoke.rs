//! End-to-end smoke (`just smoke`): starts the built binary as a child process, configured through
//! the environment only, and checks hello and signal relay over a real WebSocket. It replaces
//! the retired Node `smoke-relay.ts` (`git show ae71762d:apps/signaling-server/scripts/smoke-relay.ts`).

mod common;

use std::io::Read;
use std::net::{SocketAddr, TcpListener};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use common::{Client, hello, http_get};
use serde_json::json;

struct Guard(Child);

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Stops the server and returns all it wrote to the piped stdout and stderr.
fn stop_and_read(server: &mut Guard) -> String {
    let child = &mut server.0;
    let _ = child.kill();
    let (mut out, mut err) = (String::new(), String::new());
    let _ = child.stdout.take().unwrap().read_to_string(&mut out);
    let _ = child.stderr.take().unwrap().read_to_string(&mut err);
    out + &err
}

async fn spawn_server() -> (Guard, SocketAddr) {
    spawn_with(&[], Stdio::null(), Stdio::null()).await
}

async fn spawn_with(env: &[(&str, &str)], out: Stdio, err: Stdio) -> (Guard, SocketAddr) {
    let port = free_port();
    let child = Command::new(env!("CARGO_BIN_EXE_guardedsleep-server"))
        .env("PORT", port.to_string())
        .env("GS_BIND", "127.0.0.1")
        .env("STUN_DISABLED", "1")
        .env_remove("NODE_ENV")
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .spawn()
        .unwrap();
    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while tokio::net::TcpStream::connect(addr).await.is_err() {
        assert!(Instant::now() < deadline, "server did not start");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    (Guard(child), addr)
}

#[tokio::test]
async fn hello_and_signal_relay_through_the_built_binary() {
    let (_server, addr) = spawn_server().await;
    let (status, _, body) = http_get(addr, "/healthz", &[]).await;
    assert_eq!((status, body.as_str()), (200, "ok\n"));

    let room = "smoke-room";
    let mut a = Client::connect(addr, "/").await;
    a.send(hello("baby", room, 2)).await;
    let wa = a.recv().await;
    assert_eq!(wa["type"], "welcome");
    assert_eq!(a.recv().await["type"], "members");
    assert_eq!(a.recv().await["type"], "peer");

    let mut b = Client::connect(addr, "/").await;
    b.send(hello("parent", room, 2)).await;
    let wb = b.recv().await;
    assert_eq!(wb["type"], "welcome");
    assert_eq!(b.recv().await["type"], "members");
    assert_eq!(b.recv().await["peerId"], wa["clientId"]);
    let members = a.recv().await;
    assert!(
        members["peers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["clientId"] == wb["clientId"])
    );
    assert_eq!(a.recv().await["peerId"], wb["clientId"]);

    // The payload is a sealed envelope `{"env": base64url}` since the alpha connection model; the
    // relay forwards it unread.
    let envelope = json!({"env": "AQEBsmoke_smoke-smoke0123456789"});
    a.send(json!({"type":"signal","roomId":room,"payload":envelope}))
        .await;
    let relayed = b.recv().await;
    assert_eq!(relayed["type"], "signal");
    assert_eq!(relayed["from"], wa["clientId"]);
    assert_eq!(relayed["payload"], envelope);

    let v3_room = "smokeSmokeSmokeSmoke22";
    let mut c = Client::connect(addr, "/").await;
    c.send(hello("baby", v3_room, 3)).await;
    assert_eq!(c.recv().await["type"], "welcome");
    let mut d = Client::connect(addr, "/").await;
    d.send(hello("parent", v3_room, 2)).await;
    assert_eq!(d.recv().await["code"], "UNSUPPORTED_PROTOCOL");
}

/// `signaling-relay` "Metadata only, no IP logging": with event logging on and TURN configured, no
/// TURN user name, password or the secret reaches stdout or stderr.
#[tokio::test]
async fn no_turn_user_name_or_password_is_logged() {
    let secret = "log-test-secret-0123456789";
    let (mut server, addr) = spawn_with(
        &[
            ("GS_LOG_EVENTS", "1"),
            ("PUBLIC_HOST", "gs.example.org"),
            ("STUN_URLS", "stun:gs.example.org:3478"),
            ("TURN_URLS", "turn:gs.example.org:3478?transport=udp"),
            ("TURN_SECRET", secret),
        ],
        Stdio::piped(),
        Stdio::piped(),
    )
    .await;

    let mut baby = Client::connect(addr, "/").await;
    baby.send(hello("baby", "smokeSmokeSmokeSmoke22", 3)).await;
    for _ in 0..3 {
        baby.recv().await;
    }
    let mut parent = Client::connect(addr, "/").await;
    parent
        .send(hello("parent", "smokeSmokeSmokeSmoke22", 3))
        .await;
    let ice = baby.recv().await;
    assert_eq!(ice["type"], "ice_servers");
    let user = ice["username"].as_str().unwrap().to_owned();
    let pass = ice["credential"].as_str().unwrap().to_owned();
    let mut seen = vec![user.clone(), pass.clone()];
    for _ in 0..4 {
        let m = parent.recv().await;
        if m["type"] == "ice_servers" {
            seen.push(m["username"].as_str().unwrap().to_owned());
            seen.push(m["credential"].as_str().unwrap().to_owned());
        }
    }
    assert_eq!(seen.len(), 4, "the parent got one credential too");
    drop((baby, parent));

    let output = stop_and_read(&mut server);
    assert!(
        output.contains("joined as baby"),
        "events were logged: {output}"
    );
    for needle in seen.iter().map(String::as_str).chain([secret]) {
        assert!(!output.contains(needle), "a TURN secret reached the log");
    }
}

/// The setting reaches the built binary: "0" is off (compose.yaml passes it by default), and a
/// counted pairing leaves neither its room id nor the client address in the output.
#[tokio::test]
async fn the_built_binary_announces_the_count_only_when_it_is_on() {
    let room = "smokeSmokeSmokeSmoke22";
    for (value, on) in [("0", false), ("1", true)] {
        let (mut server, addr) = spawn_with(
            &[("GS_LOG_EVENTS", "1"), ("GS_COUNT_PAIRINGS", value)],
            Stdio::piped(),
            Stdio::piped(),
        )
        .await;
        let mut baby = Client::connect(addr, "/").await;
        baby.send(hello("baby", room, 3)).await;
        assert_eq!(baby.recv().await["type"], "welcome");
        let mut parent = Client::connect(addr, "/").await;
        parent.send(hello("parent", room, 3)).await;
        assert_eq!(parent.recv().await["type"], "welcome");
        drop((baby, parent));

        let output = stop_and_read(&mut server);
        let announced = output.lines().any(|l| l == "pairing count: on");
        assert_eq!(announced, on, "GS_COUNT_PAIRINGS={value}: {output}");
        assert!(!output.contains(room) && !output.contains("127.0.0.1"));
    }
}
