//! The built-in STUN responder.

use crate::support::*;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::UdpSocket;
use tokio::time::timeout;

fn binding_request(padding: usize) -> Vec<u8> {
    let mut attr = vec![0x80, 0x22, 0x00, padding as u8];
    attr.extend(std::iter::repeat_n(b'x', padding));
    let body = if padding == 0 { Vec::new() } else { attr };
    let mut b = vec![0x00, 0x01];
    b.extend_from_slice(&(body.len() as u16).to_be_bytes());
    b.extend_from_slice(&0x2112_A442u32.to_be_bytes());
    b.extend_from_slice(&[7u8; 12]);
    b.extend_from_slice(&body);
    b
}

async fn stun_roundtrip(sock: &UdpSocket, to: SocketAddr, req: &[u8]) -> Option<Vec<u8>> {
    sock.send_to(req, to).await.unwrap();
    let mut buf = [0u8; 600];
    match timeout(Duration::from_millis(400), sock.recv_from(&mut buf)).await {
        Ok(Ok((n, _))) => Some(buf[..n].to_vec()),
        _ => None,
    }
}

#[tokio::test]
async fn stun_answers_binding_requests_with_the_senders_address_within_the_bound() {
    let srv = run_stun(&[]).await;
    let to = srv.stun_addr.unwrap();
    let sock = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let me = sock.local_addr().unwrap();

    let req = binding_request(16);
    let resp = stun_roundtrip(&sock, to, &req).await.expect("response");
    assert!(resp.len() <= req.len());
    assert_eq!(&resp[0..2], &[0x01, 0x01]);
    let port = u16::from_be_bytes([resp[26], resp[27]]) ^ 0x2112;
    assert_eq!(port, me.port());
    assert_eq!(&resp[28..32], &[127 ^ 0x21, 0x12, 0xa4, 0x42 ^ 1]);

    // A bare 20-byte request, as browsers and libwebrtc send it, is answered with the default flags.
    let bare = stun_roundtrip(&sock, to, &binding_request(0))
        .await
        .expect("a bare request is answered");
    assert_eq!(bare.len(), 32);
    // Other STUN message types and junk get no answer either.
    let mut indication = binding_request(16);
    indication[0..2].copy_from_slice(&0x0011u16.to_be_bytes());
    assert!(stun_roundtrip(&sock, to, &indication).await.is_none());
    assert!(
        stun_roundtrip(&sock, to, b"GET / HTTP/1.1\r\n\r\n")
            .await
            .is_none()
    );
    srv.shutdown().await;
}

#[tokio::test]
async fn stun_rate_limits_per_address() {
    let srv = run_stun(&["--stun-rate-per-min", "2"]).await;
    let to = srv.stun_addr.unwrap();
    let sock = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let bare = binding_request(0);
    assert_eq!(stun_roundtrip(&sock, to, &bare).await.unwrap().len(), 32);
    assert!(stun_roundtrip(&sock, to, &bare).await.is_some());
    assert!(
        stun_roundtrip(&sock, to, &bare).await.is_none(),
        "over the per-address budget"
    );
    srv.shutdown().await;
}

#[tokio::test]
async fn stun_can_be_disabled() {
    let srv = run(&[], &NO_LIMITS).await;
    assert!(srv.stun_addr.is_none());
    srv.shutdown().await;
}
