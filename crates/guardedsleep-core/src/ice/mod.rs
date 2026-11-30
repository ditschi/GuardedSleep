//! ICE servers from the signaling relays (`alpha-connection-model`, design section 7). Each relay
//! mailbox may supply STUN URLs in `welcome.iceServers` and a TURN set in an `ice_servers` frame.
//! The core validates them against that mailbox's own host, keeps the latest valid set per relay
//! with its monotonic receipt time and hands every attempt the union as `CreateAttempt.ice_servers`.
//! The platform adds a user-entered TURN server and builds the WebRTC configuration; credentials
//! are redacted in `Debug`, never logged, never persisted and never part of an invite or a
//! mailbox update.

// Relay-supplied (untrusted) text flows through here: return errors instead of panicking.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

mod collect;
mod frame;
mod host;
mod relay_ice;
mod server;
mod validate;

#[cfg(test)]
mod tests;

/// Most URLs one set may carry.
pub const MAX_ICE_URLS: usize = 8;
/// Longest user name and credential, in ASCII characters.
pub const MAX_ICE_FIELD_LEN: usize = 128;
/// Largest accepted `ttl`, in seconds (design section 7, "Allocation lifetime").
pub const MAX_ICE_TTL_S: u64 = 600;
/// A set counts as valid until this long before its TTL ends, so a call never starts on a
/// credential that expires mid-handshake.
pub const ICE_EXPIRY_MARGIN_MS: u64 = 30_000;
/// The built-in STUN port of `guardedsleep-server`.
pub const STUN_PORT: u16 = 3478;

pub use frame::servers_of_frame;
pub(crate) use host::mailbox_host;
pub(crate) use relay_ice::RelayIce;
pub use server::IceServer;
