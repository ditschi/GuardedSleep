//! One WebSocket session: frames in go to the hub, the hub's outbox goes out.

use std::net::IpAddr;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::{CloseFrame, Message, WebSocket};
use tokio::time::timeout;

use super::AppState;
use crate::hub::{Hub, Out};
use guardedsleep_relay::ConnId;

/// Longest a single send to a socket may block before the socket is given up.
const SEND_TIMEOUT: Duration = Duration::from_secs(10);

async fn send(socket: &mut WebSocket, msg: Message) -> bool {
    matches!(timeout(SEND_TIMEOUT, socket.send(msg)).await, Ok(Ok(())))
}

/// Hands an incoming message to the hub; `false` when the socket is done.
fn forward_incoming(hub: &Hub, id: ConnId, incoming: Option<Result<Message, axum::Error>>) -> bool {
    match incoming {
        Some(Ok(Message::Text(t))) => hub.frame(id, t.as_bytes()),
        Some(Ok(Message::Binary(b))) => hub.frame(id, &b),
        Some(Ok(Message::Ping(_) | Message::Pong(_))) => hub.pong(id),
        Some(Ok(Message::Close(_)) | Err(_)) | None => return false,
    }
    true
}

/// Writes one queued item to the socket; `false` when the socket is done.
async fn deliver(socket: &mut WebSocket, out: Option<Out>) -> bool {
    match out {
        Some(Out::Text(t)) => send(socket, Message::Text(t.into())).await,
        Some(Out::Ping) => send(socket, Message::Ping(Bytes::new())).await,
        Some(Out::Close(reason)) => {
            let frame = CloseFrame {
                code: reason.code(),
                reason: reason.text().into(),
            };
            let _ = send(socket, Message::Close(Some(frame))).await;
            false
        }
        None => false,
    }
}

pub(super) async fn session(mut socket: WebSocket, st: AppState, ip: IpAddr) {
    let (id, mut outbox) = st.hub.connect(ip);
    let mut shutdown = st.shutdown.clone();
    loop {
        let open = tokio::select! {
            incoming = socket.recv() => forward_incoming(&st.hub, id, incoming),
            out = outbox.recv() => deliver(&mut socket, out).await,
            _ = shutdown.changed() => false,
        };
        if !open {
            break;
        }
    }
    st.hub.closed(id);
}
