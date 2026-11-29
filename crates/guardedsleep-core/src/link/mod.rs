//! `Link`: one monitoring relationship from `start` to `stop` (ADR-017 §2-§11). It owns the
//! mailbox set (the relay mailbox, `mailbox`), the sessions of the sealed signaling envelope, the
//! (at most one) live [`Attempt`], liveness, escalation, listen intent, snooze, peer status and the
//! baby's missed-event buffer. Platforms talk only to the
//! `Link`: they feed [`LinkInput`]s with a **monotonic** millisecond clock (it must keep running
//! in deep sleep; `Date.now()` clamped to never go backwards on the web) and execute the returned
//! [`LinkAction`]s. Call `tick` at least every 500 ms while monitoring; Doze gaps are time jumps.
//!
//! Platform contract worth stating plainly:
//! - After `close_mailbox` the platform must discard further events of that socket, and a failed
//!   `open_mailbox` is reported as `mailbox_closed`. Every signaling message on the relay mailbox
//!   is a sealed envelope (`envelope`); the platform forwards the frames and never reads them.
//! - After `close_attempt` the platform may still deliver late callbacks for that handle; the
//!   core drops them.
//! - `close_attempt` is always emitted before the `create_attempt` that replaces it.

// Peer-supplied messages flow through here: return errors instead of panicking (AGENTS.md §5.3).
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

mod action;
mod attempt;
mod audio;
mod build;
mod clock;
mod config;
mod constants;
mod escalation;
mod event;
mod handle;
mod hints;
mod housekeeping;
mod ice_batch;
mod inbound;
mod input;
mod levels;
mod lifecycle;
mod mailbox_update;
mod message_keys;
mod missed_events;
mod negotiation;
mod noise_event;
mod outbound;
mod peer_messages;
mod peers;
mod pin;
mod presence;
mod proofs;
mod reachability;
mod redact;
mod retry;
mod rng;
mod secret;
mod signaling;
mod state;
mod status;
mod talk_flow;
#[cfg(test)]
mod tests;
mod verified;

pub use action::LinkAction;
pub use config::{LinkConfig, SEED_LEN};
pub use constants::{MAX_HEARTBEAT_MS, MAX_NOISE_HOLD_MS, MIN_HEARTBEAT_MS, MIN_NOISE_HOLD_MS};
pub use event::LinkEvent;
pub use input::LinkInput;
pub use message_keys::message_keys;
pub use redact::{PARENT_PIN_REDACTED, carries_parent_pin};
pub use state::Link;
pub use status::{LinkState, LinkStatus};

pub use crate::noise::{MAX_NOISE_THRESHOLD, MIN_NOISE_THRESHOLD};
