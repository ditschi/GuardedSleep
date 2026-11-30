//! Talk-back decisions of the core (`talk-back`, `audio-monitoring` and `link-supervision` specs of
//! the `add-talk-back` change): the vocabulary shared by the `Link` and its bindings, the baby's
//! arbitration (one talker, rate, cooldown, budget, the noise pause) and the playback check.
//!
//! Sans-IO like the rest of the core: time only comes in as arguments, nothing here sends or plays
//! anything. The arbitration lives in [`TalkArbiter`], one value that belongs to the noise gate,
//! so `multi-parent-pairings` can lift it from the single `Link` into the hub unchanged.

//! The vocabulary ([`TalkLevel`], [`TalkEndReason`], [`TalkState`]) is in [`vocabulary`], the
//! arbitration in [`arbiter`] with its [`budget`] ledger, the playback check in [`playback_check`].

// Time and levels flow through here: return values instead of panicking (AGENTS.md section 5.3).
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

mod arbiter;
mod budget;
mod constants;
mod levels;
mod pause;
mod playback_check;
mod rate;
mod vocabulary;

#[cfg(test)]
mod tests;

pub use arbiter::{TalkArbiter, cooldown_ms};
pub use constants::*;
pub use levels::CheckStart;
pub use playback_check::PlaybackCheck;
pub use vocabulary::{TalkEndReason, TalkLevel, TalkState};
