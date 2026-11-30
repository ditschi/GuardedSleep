//! The entry of the fuzz target: what one raw relay frame would contribute.

use super::host::RelayHost;
use super::relay_ice::RelayIce;
use super::server::IceServer;
use crate::protocol::{ServerMessage, parse_server_message};
use crate::time::MonoMs;

/// The ICE servers one raw frame from the relay at `relay_url` would contribute at `now_ms`:
/// what a fresh `Link` holds after receiving just that frame, without the STUN fallback. Empty
/// for anything that is not an accepted `welcome.iceServers` or `ice_servers` frame. This is the
/// entry the fuzz target exercises (`fuzz/fuzz_targets/ice_servers.rs`); the `Link` uses the same
/// validation.
pub fn servers_of_frame(relay_url: &str, raw: &str, now_ms: u64) -> Vec<IceServer> {
    let host = RelayHost::of_mailbox(relay_url);
    let now = MonoMs::new(now_ms);
    let mut r = RelayIce::default();
    match parse_server_message(raw) {
        Some(ServerMessage::Welcome { ice_servers, .. }) => {
            r.on_welcome(host.as_ref(), ice_servers);
        }
        Some(ServerMessage::IceServers(f)) => {
            r.on_ice_servers(now, host.as_ref(), f);
        }
        Some(
            ServerMessage::Peer { .. }
            | ServerMessage::Members { .. }
            | ServerMessage::Signal { .. }
            | ServerMessage::Error { .. }
            | ServerMessage::Pong,
        )
        | None => {}
    }
    let mut out = Vec::new();
    r.valid_sets(now, &mut out);
    out
}
