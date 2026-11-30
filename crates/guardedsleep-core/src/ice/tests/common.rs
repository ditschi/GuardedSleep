//! Shared builders of the ICE server tests.

use crate::ice::{IceServer, RelayHost, RelayIce};
use crate::protocol::IceServersFrame;
use crate::time::MonoMs;

pub(super) const H: &str = "relay.example";

/// The host of the relay `H`.
pub(super) fn host() -> RelayHost {
    RelayHost::of_mailbox(&format!("wss://{H}")).expect("a relay host")
}

/// A point on the monotonic clock.
pub(super) fn at(ms: u64) -> MonoMs {
    MonoMs::new(ms)
}

pub(super) fn frame(urls: &[&str], ttl: u64) -> IceServersFrame {
    IceServersFrame {
        urls: urls.iter().map(|u| (*u).to_owned()).collect(),
        username: "1700000600:AbCd_-".into(),
        credential: "c2VjcmV0+/=".into(),
        ttl,
    }
}

pub(super) fn good() -> IceServersFrame {
    frame(
        &[
            "stun:relay.example:3478",
            "turn:relay.example:3478?transport=udp",
            "turns:relay.example:5349?transport=tcp",
        ],
        600,
    )
}

/// What the relay `H` contributes at `now`.
pub(super) fn list(r: &mut RelayIce, now: u64) -> Vec<IceServer> {
    let mut out = Vec::new();
    r.collect(at(now), &host(), &mut out);
    out
}
