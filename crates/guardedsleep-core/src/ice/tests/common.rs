//! Shared builders of the ICE server tests.

use crate::ice::{IceServer, RelayIce};
use crate::protocol::IceServersFrame;

pub(super) const H: &str = "relay.example";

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
    r.collect(now, H, &mut out);
    out
}
