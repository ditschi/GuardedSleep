//! mDNS in local mode (`add-offline-lan` task 3.6): the advertisement follows the LAN port, and
//! `GET /lan/candidates` streams what a browse found. A fake stands in for the network, so no test
//! sends multicast.

use crate::common::STEP;
use crate::support::*;
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use guardedsleep_core::pairing::derive_admission_key;
use guardedsleep_server::RunningServer;
use guardedsleep_server::discovery::{BrowseGuard, Discovery, Found};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{Instant, sleep, timeout};

const PSK: [u8; 32] = [5; 32];
const HANDLE: &str = "AAAAAAAAAAAAAAAAAAAAAA";
const OWN_IP: &str = "10.1.2.3";

/// Records what the server asks of the network and lets a test play the browse results.
#[derive(Default)]
struct Fake {
    calls: Mutex<Vec<String>>,
    found: Mutex<Option<Found>>,
    browse_starts: AtomicUsize,
    browsing: Arc<AtomicUsize>,
}

impl std::fmt::Debug for Fake {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Fake")
    }
}

struct Stop(Arc<AtomicUsize>);

impl Drop for Stop {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Fake {
    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    fn push(&self, addr: &str) {
        let found = self.found.lock().unwrap().clone().expect("no browse");
        found(addr.parse().unwrap());
    }
}

impl Discovery for Fake {
    fn advertise(&self, token: &str, listener: SocketAddr) -> std::io::Result<()> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("advertise {token} {listener}"));
        Ok(())
    }

    fn withdraw(&self, token: &str) {
        self.calls.lock().unwrap().push(format!("withdraw {token}"));
    }

    fn browse(&self, via: IpAddr, found: Found) -> std::io::Result<BrowseGuard> {
        self.calls.lock().unwrap().push(format!("browse {via}"));
        *self.found.lock().unwrap() = Some(found);
        self.browse_starts.fetch_add(1, Ordering::SeqCst);
        self.browsing.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Stop(self.browsing.clone())))
    }
}

struct Local {
    srv: RunningServer,
    fake: Arc<Fake>,
    port: u16,
}

fn free_port() -> u16 {
    let probe = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    probe.local_addr().unwrap().port()
}

async fn local(address: Option<&str>) -> Local {
    let fake = Arc::new(Fake::default());
    let port = free_port();
    let discovery = fake.clone();
    let address = address.map(|a| a.parse::<IpAddr>().unwrap());
    let srv = try_run_with(
        &["--no-stun", "--local", "--ui-port", "0"],
        &NO_LIMITS,
        move |mut cfg| {
            cfg.cli.port = port;
            cfg.with_lan_address(address).with_discovery(discovery)
        },
    )
    .await
    .unwrap();
    Local { srv, fake, port }
}

fn host_of(l: &Local) -> String {
    format!("localhost:{}", l.srv.ui_addrs[0].port())
}

async fn admission(l: &Local, method: &str, handle: &str) -> u16 {
    let key = derive_admission_key(&PSK).to_b64url();
    let host = host_of(l);
    let request = Request {
        method,
        path: &format!("/admission/{handle}"),
        headers: &[("Host", &host)],
        body: if method == "PUT" { key.as_bytes() } else { b"" },
    };
    http_request(l.srv.ui_addrs[0], &request).await.0
}

/// An open `GET /lan/candidates`: the status line is read, events come on demand.
struct Sse {
    stream: TcpStream,
    status: u16,
    buf: String,
}

impl Sse {
    async fn open(l: &Local, headers: &[(&str, &str)]) -> Sse {
        let mut stream = TcpStream::connect(l.srv.ui_addrs[0]).await.unwrap();
        let host = host_of(l);
        let mut req =
            format!("GET /lan/candidates HTTP/1.1\r\nHost: {host}\r\nCookie: {PAGE_COOKIE}\r\n");
        for (k, v) in headers {
            req.push_str(&format!("{k}: {v}\r\n"));
        }
        req.push_str("Accept: text/event-stream\r\n\r\n");
        stream.write_all(req.as_bytes()).await.unwrap();
        let mut sse = Sse {
            stream,
            status: 0,
            buf: String::new(),
        };
        sse.fill_until("\r\n\r\n").await;
        let head = sse.buf.split("\r\n\r\n").next().unwrap_or("").to_owned();
        sse.status = head.split(' ').nth(1).and_then(|s| s.parse().ok()).unwrap();
        assert!(
            sse.status != 200 || head.to_ascii_lowercase().contains("text/event-stream"),
            "{head}"
        );
        sse.buf = sse.buf.split_once("\r\n\r\n").unwrap().1.to_owned();
        sse
    }

    async fn fill_until(&mut self, marker: &str) {
        let mut chunk = [0u8; 1024];
        while !self.buf.contains(marker) {
            let n = timeout(STEP, self.stream.read(&mut chunk))
                .await
                .expect("sse read timed out")
                .unwrap();
            assert!(n > 0, "closed");
            self.buf.push_str(&String::from_utf8_lossy(&chunk[..n]));
        }
    }

    /// The next `data:` event, or none within `wait`.
    async fn next(&mut self, wait: Duration) -> Option<Value> {
        let deadline = Instant::now() + wait;
        loop {
            if let Some(i) = self.buf.find("data: ")
                && let Some(end) = self.buf[i..].find('\n')
            {
                let json = self.buf[i + 6..i + end].trim().to_owned();
                self.buf = self.buf[i + end + 1..].to_owned();
                return Some(serde_json::from_str(&json).unwrap());
            }
            let left = deadline.checked_duration_since(Instant::now())?;
            let mut chunk = [0u8; 1024];
            match timeout(left, self.stream.read(&mut chunk)).await {
                Ok(Ok(n)) if n > 0 => self.buf.push_str(&String::from_utf8_lossy(&chunk[..n])),
                _ => return None,
            }
        }
    }
}

const QUICK: Duration = Duration::from_millis(300);

async fn until(what: &str, mut cond: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !cond() {
        assert!(Instant::now() < deadline, "timed out: {what}");
        sleep(Duration::from_millis(20)).await;
    }
}

fn advertised(l: &Local) -> Vec<(String, String)> {
    l.fake
        .calls()
        .iter()
        .filter_map(|c| {
            let parts: Vec<&str> = c.split(' ').collect();
            match parts.as_slice() {
                ["advertise", token, addr] => Some(((*token).to_owned(), (*addr).to_owned())),
                _ => None,
            }
        })
        .collect()
}

#[tokio::test]
async fn the_service_is_advertised_while_the_lan_port_is_open_and_withdrawn_with_it() {
    let l = local(Some(OWN_IP)).await;
    assert!(l.fake.calls().is_empty(), "nothing before a pairing");

    assert_eq!(admission(&l, "PUT", HANDLE).await, 204);
    let first = advertised(&l);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].1, format!("{OWN_IP}:{}", l.port));

    // The page renews its lease with the same PUT: still one advertisement.
    assert_eq!(admission(&l, "PUT", HANDLE).await, 204);
    assert_eq!(advertised(&l).len(), 1);

    assert_eq!(admission(&l, "DELETE", HANDLE).await, 204);
    assert!(l.fake.calls().contains(&format!("withdraw {}", first[0].0)));
    l.srv.shutdown().await;
}

// spec: offline-lan/nosy-guest-on-the-wi-fi
#[tokio::test]
async fn the_instance_name_is_a_fresh_random_token_unrelated_to_the_keys() {
    let l = local(Some(OWN_IP)).await;
    let key = derive_admission_key(&PSK);
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let mut names = Vec::new();
    for _ in 0..2 {
        assert_eq!(admission(&l, "PUT", HANDLE).await, 204);
        assert_eq!(admission(&l, "DELETE", HANDLE).await, 204);
        names.push(advertised(&l).last().unwrap().0.clone());
    }
    assert_ne!(names[0], names[1], "a new token for every opening");
    for name in &names {
        assert!(name.len() >= 16, "at least 64 bits of hex");
        assert!(name.bytes().all(|c| c.is_ascii_hexdigit()));
        for secret in [
            hex(&PSK),
            hex(&PSK[..8]),
            hex(&key.to_b64url().as_bytes()[..8]),
            key.to_b64url(),
            HANDLE.to_owned(),
            HANDLE.to_ascii_lowercase(),
        ] {
            assert!(!name.contains(&secret), "{name} contains {secret}");
        }
    }
    l.srv.shutdown().await;
}

// spec: offline-lan/nosy-guest-sees-that-a-unit-exists
#[tokio::test]
async fn nothing_is_advertised_without_a_private_address() {
    for address in [None, Some("8.8.8.8"), Some("169.254.1.1")] {
        let l = local(address).await;
        assert_eq!(admission(&l, "PUT", HANDLE).await, 204);
        assert!(advertised(&l).is_empty(), "{address:?}");
        l.srv.shutdown().await;
    }
}

#[tokio::test]
async fn shutting_the_server_down_withdraws_the_service() {
    let l = local(Some(OWN_IP)).await;
    assert_eq!(admission(&l, "PUT", HANDLE).await, 204);
    let token = advertised(&l)[0].0.clone();
    let fake = l.fake.clone();
    l.srv.shutdown().await;
    assert!(fake.calls().contains(&format!("withdraw {token}")));
}

#[tokio::test]
async fn candidates_stream_a_private_address_once_and_drop_the_rest() {
    let l = local(Some(OWN_IP)).await;
    let mut sse = Sse::open(&l, &[]).await;
    assert_eq!(sse.status, 200);
    assert!(l.fake.calls().contains(&format!("browse {OWN_IP}")));

    l.fake.push("192.168.1.9:8787");
    assert_eq!(
        sse.next(STEP).await,
        Some(json!({"host": "192.168.1.9", "port": 8787}))
    );
    // Repeats, our own listener, public, loopback and link-local addresses never reach the page.
    l.fake.push("192.168.1.9:8787");
    l.fake.push(&format!("{OWN_IP}:{}", l.port));
    for bad in [
        "8.8.8.8:8787",
        "127.0.0.1:8787",
        "169.254.1.1:8787",
        "[fe80::1]:8787",
    ] {
        l.fake.push(bad);
    }
    l.fake.push("[fd12:3456::7]:9000");
    assert_eq!(
        sse.next(STEP).await,
        Some(json!({"host": "fd12:3456::7", "port": 9000}))
    );
    assert_eq!(sse.next(QUICK).await, None);
    l.srv.shutdown().await;
}

// spec: offline-lan/too-many-candidate-streams
#[tokio::test]
async fn at_most_four_candidate_streams_share_the_browse() {
    let l = local(Some(OWN_IP)).await;
    let mut open = Vec::new();
    for _ in 0..4 {
        let sse = Sse::open(&l, &[]).await;
        assert_eq!(sse.status, 200);
        open.push(sse);
    }
    assert_eq!(Sse::open(&l, &[]).await.status, 503, "the fifth is refused");
    assert_eq!(l.fake.browse_starts.load(Ordering::SeqCst), 1, "one browse");
    // A stream that went away frees its place.
    drop(open.pop());
    let mut again = 503;
    for _ in 0..50 {
        again = Sse::open(&l, &[]).await.status;
        if again == 200 {
            break;
        }
        sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(again, 200);
    l.srv.shutdown().await;
}

// spec: offline-lan/fake-responder-floods-discovery
#[tokio::test]
async fn a_flood_of_fake_services_reaches_the_page_only_in_small_numbers() {
    let l = local(Some(OWN_IP)).await;
    let mut sse = Sse::open(&l, &[]).await;
    for i in 1..=60 {
        l.fake.push(&format!("10.9.0.{i}:8787"));
    }
    let mut got = 0;
    while sse.next(QUICK).await.is_some() {
        got += 1;
    }
    assert!((1..=8).contains(&got), "{got} events");
    l.srv.shutdown().await;
}

#[tokio::test]
async fn candidates_answer_only_the_guarded_loopback_origin() {
    let l = local(Some(OWN_IP)).await;
    let foreign = Sse::open(&l, &[("Origin", "https://evil.example")]).await;
    assert_eq!(foreign.status, 403);
    let ui = l.srv.ui_addrs[0];
    let (status, _, _) = http_get(ui, "/lan/candidates", &[("Host", "evil.example:80")]).await;
    assert_eq!(status, 403, "foreign Host");
    assert_eq!(l.fake.browse_starts.load(Ordering::SeqCst), 0);
    l.srv.shutdown().await;
}

#[tokio::test]
async fn candidates_are_404_without_a_private_address() {
    let l = local(None).await;
    assert_eq!(Sse::open(&l, &[]).await.status, 404);
    assert_eq!(l.fake.browse_starts.load(Ordering::SeqCst), 0);
    l.srv.shutdown().await;
}

#[tokio::test]
async fn the_browse_is_shared_and_stops_with_the_last_client() {
    let l = local(Some(OWN_IP)).await;
    let first = Sse::open(&l, &[]).await;
    let second = Sse::open(&l, &[]).await;
    assert_eq!(l.fake.browse_starts.load(Ordering::SeqCst), 1);
    assert_eq!(l.fake.browsing.load(Ordering::SeqCst), 1);
    drop(first);
    sleep(QUICK).await;
    assert_eq!(l.fake.browsing.load(Ordering::SeqCst), 1, "one client left");
    drop(second);
    until("the browse stops", || {
        l.fake.browsing.load(Ordering::SeqCst) == 0
    })
    .await;
    // A later client starts a new browse.
    let _third = Sse::open(&l, &[]).await;
    assert_eq!(l.fake.browse_starts.load(Ordering::SeqCst), 2);
    l.srv.shutdown().await;
}

#[tokio::test]
async fn shutdown_does_not_wait_for_an_open_stream() {
    let l = local(Some(OWN_IP)).await;
    let _sse = Sse::open(&l, &[]).await;
    timeout(Duration::from_secs(5), l.srv.shutdown())
        .await
        .expect("shutdown hung on the stream");
}
