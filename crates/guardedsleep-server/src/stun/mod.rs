//! Minimal STUN Binding responder (RFC 5389 sections 6, 7.3 and 15.2).
//!
//! It answers Binding requests and nothing else: every other message type is dropped without a
//! reply. The response carries one XOR-MAPPED-ADDRESS (32 bytes for IPv4, 44 for IPv6) and is
//! bounded: at most [`MAX_RESPONSE_LEN`] bytes and at most 2.2 times the request, so a bare 20-byte
//! request from a browser or libwebrtc is answered while the server stays useless as an amplifier.
//! The per-address rate limit in [`serve`] is part of that bound. The decoder never panics: it reads
//! through `get`, and the unit tests plus the property test feed it arbitrary bytes.

mod budget;
mod codec;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use guardedsleep_relay::Millis;
use tokio::net::UdpSocket;
use tokio::sync::watch;

pub use budget::{AnswerBudget, BudgetLimits};
pub use codec::{MAX_RESPONSE_LEN, respond};

use codec::MAX_REQUEST_LEN;

/// How often idle buckets are dropped.
const PRUNE_EVERY_MS: Millis = 10_000;

/// What one datagram costs: the clock, the periodic prune and the answer budget.
struct Responder {
    budget: AnswerBudget,
    start: Instant,
    last_prune: Millis,
}

impl Responder {
    fn new(rate_per_min: u32) -> Self {
        Self {
            budget: AnswerBudget::new(rate_per_min),
            start: Instant::now(),
            last_prune: 0,
        }
    }

    fn now(&self) -> Millis {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn prune_if_due(&mut self, now: Millis) {
        if now.saturating_sub(self.last_prune) >= PRUNE_EVERY_MS {
            self.budget.prune(now);
            self.last_prune = now;
        }
    }

    /// The response to send for `request` from `src`; `None` when it is junk or over budget.
    fn answer(&mut self, request: &[u8], src: SocketAddr) -> Option<Vec<u8>> {
        let now = self.now();
        self.prune_if_due(now);
        // Parse before spending a token: junk from spoofed sources must not drain a victim's budget.
        let response = respond(request, src)?;
        self.budget
            .take(src.ip().to_canonical(), now)
            .then_some(response)
    }
}

/// Serves the socket until `shutdown` flips. Requests above the per-address budget are dropped
/// silently. Nothing about senders is logged.
pub async fn serve(socket: Arc<UdpSocket>, rate_per_min: u32, mut shutdown: watch::Receiver<bool>) {
    let mut responder = Responder::new(rate_per_min);
    let mut buf = vec![0u8; MAX_REQUEST_LEN + 1];
    loop {
        let (n, src) = tokio::select! {
            r = socket.recv_from(&mut buf) => match r {
                Ok(v) => v,
                Err(_) => continue,
            },
            _ = shutdown.changed() => return,
        };
        let Some(request) = buf.get(..n) else {
            continue;
        };
        if let Some(response) = responder.answer(request, src) {
            let _ = socket.send_to(&response, src).await;
        }
    }
}
