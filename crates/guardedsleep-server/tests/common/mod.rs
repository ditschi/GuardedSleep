#![allow(dead_code)]

use std::net::SocketAddr;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

pub const STEP: Duration = Duration::from_secs(5);
/// The page token every test server of local mode is started with (`Config::with_page_token`).
pub const PAGE_TOKEN: &str = "test-page-token";
/// The cookie of a page that was served the UI. The helpers send it unless a test names its own
/// `Cookie` header (an empty one means: no cookie).
pub const PAGE_COOKIE: &str = "gs_page=test-page-token";
pub const ROOM_V3: &str = "AAAAAAAAAAAAAAAAAAAAAA";

pub struct Client {
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
    /// The raw text of every message received so far, for assertions on the wire format.
    pub seen: Vec<String>,
}

impl Client {
    pub async fn connect(addr: SocketAddr, path: &str) -> Client {
        Self::try_connect(addr, path, None)
            .await
            .expect("websocket handshake")
    }

    pub async fn try_connect(
        addr: SocketAddr,
        path: &str,
        origin: Option<&str>,
    ) -> Result<Client, tokio_tungstenite::tungstenite::Error> {
        Self::try_connect_with_cookie(addr, path, origin, Some(PAGE_COOKIE)).await
    }

    /// [`Client::try_connect`] with the `Cookie` header of the test's choosing.
    pub async fn try_connect_with_cookie(
        addr: SocketAddr,
        path: &str,
        origin: Option<&str>,
        cookie: Option<&str>,
    ) -> Result<Client, tokio_tungstenite::tungstenite::Error> {
        let mut req = format!("ws://{addr}{path}").into_client_request().unwrap();
        if let Some(o) = origin {
            req.headers_mut().insert("origin", o.parse().unwrap());
        }
        if let Some(c) = cookie.filter(|c| !c.is_empty()) {
            req.headers_mut().insert("cookie", c.parse().unwrap());
        }
        let (ws, _) = timeout(STEP, connect_async(req))
            .await
            .expect("handshake timed out")?;
        Ok(Client {
            ws,
            seen: Vec::new(),
        })
    }

    pub async fn send(&mut self, v: Value) {
        self.ws
            .send(Message::text(v.to_string()))
            .await
            .expect("send");
    }

    pub async fn send_binary(&mut self, bytes: &[u8]) {
        self.ws
            .send(Message::binary(bytes.to_vec()))
            .await
            .expect("send");
    }

    /// Next JSON text message; `None` when the socket closed first.
    pub async fn next(&mut self) -> Option<Value> {
        loop {
            match timeout(STEP, self.ws.next()).await.expect("recv timed out") {
                Some(Ok(Message::Text(t))) => {
                    let value = serde_json::from_str(&t).unwrap();
                    self.seen.push(t.to_string());
                    return Some(value);
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => return None,
                Some(Ok(_)) => {}
            }
        }
    }

    /// Keeps reading (which also answers server pings) for `d`; panics if the server closes.
    pub async fn pump(&mut self, d: Duration) {
        let end = tokio::time::Instant::now() + d;
        while let Some(left) = end.checked_duration_since(tokio::time::Instant::now()) {
            if let Ok(msg) = timeout(left, self.ws.next()).await {
                assert!(matches!(msg, Some(Ok(_))), "server closed the connection");
            }
        }
    }

    pub async fn recv(&mut self) -> Value {
        self.next().await.expect("socket closed")
    }

    /// Close code once the server closes the socket (drains pending messages).
    pub async fn close_code(&mut self) -> Option<u16> {
        loop {
            match timeout(STEP * 2, self.ws.next())
                .await
                .expect("close timed out")
            {
                Some(Ok(Message::Close(frame))) => return frame.map(|f| u16::from(f.code)),
                Some(Ok(_)) => {}
                Some(Err(_)) | None => return None,
            }
        }
    }
}

pub fn hello(role: &str, room: &str, version: u32) -> Value {
    serde_json::json!({"type":"hello","role":role,"roomId":room,"protocolVersion":version})
}

/// One HTTP/1.1 request: method, path, extra headers (a `Host` header here replaces the default)
/// and body.
pub struct Request<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub headers: &'a [(&'a str, &'a str)],
    pub body: &'a [u8],
}

/// Minimal HTTP/1.1 GET; returns the status line code, headers (lowercase) and body.
pub async fn http_get(
    addr: SocketAddr,
    path: &str,
    extra_headers: &[(&str, &str)],
) -> (u16, String, String) {
    let request = Request {
        method: "GET",
        path,
        headers: extra_headers,
        body: b"",
    };
    http_request(addr, &request).await
}

pub async fn http_request(addr: SocketAddr, request: &Request<'_>) -> (u16, String, String) {
    let Request {
        method,
        path,
        headers: extra_headers,
        body,
    } = *request;
    let mut s = TcpStream::connect(addr).await.unwrap();
    let mut req = format!("{method} {path} HTTP/1.1\r\n");
    if !extra_headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("host"))
    {
        req.push_str(&format!("Host: {addr}\r\n"));
    }
    if !extra_headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("cookie"))
    {
        req.push_str(&format!("Cookie: {PAGE_COOKIE}\r\n"));
    }
    for (k, v) in extra_headers
        .iter()
        .filter(|(k, v)| !(k.eq_ignore_ascii_case("cookie") && v.is_empty()))
    {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    req.push_str(&format!(
        "Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    ));
    s.write_all(req.as_bytes()).await.unwrap();
    s.write_all(body).await.unwrap();
    let mut raw = Vec::new();
    timeout(STEP, s.read_to_end(&mut raw))
        .await
        .expect("http read timed out")
        .unwrap();
    let raw = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    (status, head.to_ascii_lowercase(), body.to_owned())
}
