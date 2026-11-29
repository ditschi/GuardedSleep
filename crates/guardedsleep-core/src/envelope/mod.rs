//! The sealed signaling envelope (`alpha-connection-model`, design section 2): every signaling
//! message on every mailbox is sealed with XChaCha20-Poly1305 under a key derived from the PSK, so
//! a mailbox operator sees no SDP, candidate, fingerprint or address. `Link` seals and opens every
//! signaling message of the relay mailbox with it (`alpha-connection-model` task 3.2).
//!
//! Wire format (all lengths fixed per class, so every message of a class is equally long):
//!
//! ```text
//! version (1) | sender role (1) | class (1) | nonce (24) | ciphertext (bucket) | tag (16)
//! ```
//!
//! The nonce is the envelope id. The associated data is `"gs-env/1" | role | class`. The plaintext
//! fills the class's bucket exactly: `recipient_session (16) | sender_session (16) | seq (u32 BE) |
//! message length (u16 BE) | challenge (16) | echo (16) | message | zero padding | parent tag (16)`.
//! The length field lets the receiver strip the padding; `challenge` and `echo` are used by `here`
//! only (all zeros elsewhere), see below. The parent tag is `HMAC(parent_secret, nonce)[0..16]` on
//! envelopes of a pinned parent and zeros otherwise; a baby that pinned a parent refuses envelopes
//! of any other parent from it ([`OpenError::NotPinned`]).
//!
//! # Sessions and freshness
//!
//! A device draws a fresh [`SessionId`] per run. A `here` from a session the receiver has not
//! confirmed only makes it a *candidate*, even when it names our current session (that proves
//! only that the peer was alive at some point in this run, and a relay can store it). Our single
//! answer to a candidate is a `here` that carries a fresh 16-byte *challenge*; only a `here` that
//! echoes the open challenge (single use, valid [`CHALLENGE_VALID_MS`]) promotes the candidate to
//! the peer's confirmed session, replacing and retiring the previous one. Messages other than
//! `here` from a candidate are dropped and never promote. If the confirming echo is lost, the peer repeats its `here`
//! with its open challenge and the confirmed side echoes again (at most once per 5 s, within the reply
//! budget). Retired sessions are kept for the whole
//! run. A stored message can therefore only be replayed into a session that is still current,
//! and then the replay window and the sequence window drop it.
//!
//! Envelope ids are recorded for de-duplication only **after** an envelope authenticated and
//! passed every check, so a corrupted copy from one relay cannot shadow the genuine copy from
//! another.
//!
//! # Error locality
//!
//! A failed open ([`OpenError`]) must never cause any reply, on any mailbox: the sender of a
//! forged or replayed envelope learns nothing from timing or traffic. [`SessionState::open`]
//! returns a [`Reply`] only for envelopes that fully passed; the caller must not send anything
//! else in response to an `Err`. `Link::on_envelope` drops every `Err` without a trace.

// Untrusted bytes are parsed here: return errors instead of panicking (AGENTS.md section 5.3).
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

#[cfg(any(test, feature = "testing"))]
mod attacker;
mod budget;
mod errors;
#[cfg(any(test, feature = "conformance"))]
mod fixed_nonce;
mod keys;
mod open;
mod opened;
mod outbox;
mod parse;
mod peers;
mod pin;
mod roster;
mod seal;
mod session;
mod session_id;
#[cfg(test)]
mod tests;
mod units;
mod window;
mod wire;

#[cfg(any(test, feature = "testing"))]
pub use attacker::{Peeked, peek, reseal};
pub use errors::{OpenError, SealError};
#[cfg(any(test, feature = "conformance"))]
pub use fixed_nonce::{RawPlaintext, seal_raw_plaintext, seal_with_nonce};
pub use keys::{Purpose, SecretKey, derive_key};
pub use opened::{Opened, Reply};
pub use outbox::Outbound;
pub use pin::{TagKey, pin_tag};
pub use seal::Sealed;
pub use session::SessionState;
pub use session_id::SessionId;
pub use wire::{Frame, MessageClass, envelope_ad};

/// Envelope format version, the first byte on the wire.
pub const VERSION: u8 = 1;
/// The associated data starts with this string (the format version in text form).
const AD_PREFIX: &[u8] = b"gs-env/1";

// The AD string and the wire version must move together.
const _: () = assert!(matches!(AD_PREFIX.last(), Some(last) if *last == b'0' + VERSION));

/// Bytes before the ciphertext: version, role, class.
const HEADER_LEN: usize = 3;
/// Length of the nonce, which is also the envelope id.
pub const NONCE_LEN: usize = 24;
const TAG_LEN: usize = 16;
/// Length of a `here` challenge.
pub const CHALLENGE_LEN: usize = 16;
/// `recipient | sender | seq | message length | challenge | echo`.
const PLAINTEXT_HEAD_LEN: usize = 16 + 16 + 4 + 2 + CHALLENGE_LEN + CHALLENGE_LEN;
/// Length of the parent tag, the last bytes of every plaintext.
pub const PARENT_TAG_LEN: usize = 16;
/// Bytes of a bucket that never hold message: the parent tag at its end.
const PLAINTEXT_TAIL_LEN: usize = PARENT_TAG_LEN;
const NO_PARENT_TAG: [u8; PARENT_TAG_LEN] = [0; PARENT_TAG_LEN];
const NO_CHALLENGE: [u8; CHALLENGE_LEN] = [0; CHALLENGE_LEN];

/// Size buckets of the padding ladder (design section 2).
pub const BUCKET_1K: usize = 1024;
pub const BUCKET_4K: usize = 4 * 1024;
pub const BUCKET_8K: usize = 8 * 1024;

/// Envelope ids kept at least this many (together with the time bound below, whichever keeps more).
pub const REPLAY_IDS: usize = 4096;
/// ... and at least this long, by the monotonic clock.
pub const REPLAY_WINDOW_MS: u64 = 30 * 60 * 1000;
/// Hard cap on remembered ids and retired sessions. Only authenticated envelopes count, so an
/// honest sender (at most 2 events per second per relay) stays far below it.
const HARD_CAP: usize = 65_536;
/// Sequence numbers remembered per sender session.
pub const SEQ_WINDOW: u32 = 256;
/// Unconfirmed peer sessions remembered.
const CANDIDATES_KEEP: usize = 16;
/// A challenge stays valid this long, by the monotonic clock.
pub const CHALLENGE_VALID_MS: u64 = 60_000;
/// Challenges are issued at most once per this long overall.
pub const CHALLENGE_MIN_INTERVAL_MS: u64 = 5_000;
/// A repeated echo for the same confirmed peer is sent at most once per this long.
pub const ECHO_MIN_INTERVAL_MS: u64 = 5_000;
/// While a confirmed session exists, at most [`REPLY_BUDGET`] replies per this long ...
pub const REPLY_BUDGET_WINDOW_MS: u64 = 10 * 60 * 1000;
/// ... that is this many.
pub const REPLY_BUDGET: usize = 10;
