//! The v4 pairing invite: the text a baby device shows as a QR code (or copies) and a parent device
//! scans or pastes. One codec for every client (Android via UniFFI, the browser via WASM), so no
//! platform parses invite text itself.
//!
//! Wire form (UTF-8 JSON, at most [`MAX_INVITE_BYTES`]): `{"v":4,"k":<PSK, unpadded base64url of 32
//! bytes>,"m":[<mailbox>, ...],"x":<expiry, epoch seconds>}`. One to [`MAX_MAILBOXES`] compact mailbox
//! entries, each `<kind>:<address>`:
//!
//! - `r:<host[:port][/path]>`: an own relay, always `wss://`;
//! - `l:<ip>:<port>`: a LAN mailbox, always `ws://`; the address is RFC 1918 or RFC 4193 (ULA, written
//!   `[fd00::1]:port`). Link-local, public, CGNAT (100.64/10) and host names are refused.
//!
//! No room id, fingerprint, parent id, device name or public IP address is carried. The clock is a
//! parameter (sans-IO) and nothing here emits prose. Any other version, v3 included, is not our code.
//!
//! Development only: with `allow_dev_loopback` an `l:` entry may also name a loopback address or
//! `localhost` (`just dev` and the browser E2E run the signaling server on loopback). Release builds
//! of the platforms pass `false`.

//! One module per concern: the [`error`], the [`model`] types, the entry [`grammar`] with its
//! [`address`] rules, [`build`], [`parse`] and the [`filter`] for "only local".

// Untrusted input is parsed here: return errors instead of panicking (AGENTS.md §5.3).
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

mod address;
mod build;
mod error;
mod filter;
mod grammar;
mod model;
mod parse;

#[cfg(test)]
mod tests;

/// Length of the pairing key in bytes.
pub const PSK_LEN: usize = 32;
/// The only invite version this core accepts and emits.
pub const INVITE_VERSION: u64 = 4;
/// Most mailbox entries an invite may carry.
pub const MAX_MAILBOXES: usize = 6;
/// Largest encoded invite in bytes (about QR version 13 at level M).
pub const MAX_INVITE_BYTES: usize = 300;

pub(crate) use address::is_hostname;
pub use build::build_invite;
pub use error::InviteError;
pub use filter::filter_only_local;
pub use grammar::validate_mailboxes;
pub use model::{Invite, InviteMailbox};
pub use parse::parse_invite;
