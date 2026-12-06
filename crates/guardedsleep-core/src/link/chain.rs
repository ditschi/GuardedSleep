//! The not-connected chain (`quiet-until-first-connection` design §1 and §2): a parent that has
//! not connected yet since the user started monitoring gets soft tones, then an urgent tone with a
//! prompt, instead of the level 2 and 3 alarms. Slots are absolute offsets from the chain start
//! `t0` (the run start or the last "Keep trying"), driven by `now` alone: a time jump yields one
//! catch-up event for the latest slot passed, never a burst.

use super::ChainToneKind;
use super::LinkAction;
use super::event::{LinkEvent, emit};
use super::state::{Link, Mode};
use crate::protocol::Role;

/// Soft tones every 15 s up to here, every 30 s afterwards (both are multiples of 30 s from here).
const FAST_UNTIL_MS: u64 = 120_000;
const FAST_STEP_MS: u64 = 15_000;
const SLOW_STEP_MS: u64 = 30_000;
/// From this offset on the tone is urgent and comes with the prompt.
const URGENT_FROM_MS: u64 = 300_000;

/// The latest slot at or before `elapsed` (offset from `t0`), if any.
fn latest_slot(elapsed: u64) -> Option<u64> {
    let step = if elapsed <= FAST_UNTIL_MS {
        FAST_STEP_MS
    } else {
        SLOW_STEP_MS
    };
    let slot = elapsed / step * step;
    (slot > 0).then_some(slot)
}

/// The first slot after `elapsed`.
pub(super) fn slot_after(elapsed: u64) -> u64 {
    let step = if elapsed < FAST_UNTIL_MS {
        FAST_STEP_MS
    } else {
        SLOW_STEP_MS
    };
    (elapsed / step + 1) * step
}

/// The chain's own clock; it never touches the level state.
#[derive(Default)]
pub(super) struct Chain {
    /// The chain start, in core time.
    pub(super) t0: u64,
    /// The last slot (offset from `t0`) that was emitted.
    last: Option<u64>,
    prompted: bool,
}

impl Link {
    /// Level 2 and 3 and the chain apply to the parent until it has connected once since the user
    /// started monitoring. The baby never sounds, so its levels are unchanged.
    pub(super) fn connected_once(&self) -> bool {
        self.cfg.role != Role::Parent
            || self.cfg.connected_since_start
            || self.outage.verified_in_run
    }

    pub(super) fn chain_running(&self) -> bool {
        let quiet = !self.connected_once() && !self.outage.peer_stopped;
        quiet && self.mode == Mode::Running
    }

    /// The earlier of a level time and the next chain slot: what the platform wakes for.
    pub(super) fn with_chain_slot(&self, level_at: Option<u64>) -> Option<u64> {
        match (level_at, self.next_chain_at_ms()) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// Core time of the next chain slot, for the platform's wake-up; `None` when no chain runs.
    pub(super) fn next_chain_at_ms(&self) -> Option<u64> {
        if !self.chain_running() {
            return None;
        }
        let elapsed = self.now.saturating_sub(self.chain.t0);
        Some(self.chain.t0.saturating_add(slot_after(elapsed)))
    }

    /// Emits one event for the latest slot passed since the last one.
    pub(super) fn chain_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        if self.next_chain_at_ms().is_none() {
            return;
        }
        let Some(slot) = latest_slot(self.now.saturating_sub(self.chain.t0)) else {
            return;
        };
        if self.chain.last.is_some_and(|last| last >= slot) {
            return;
        }
        self.chain.last = Some(slot);
        if slot < URGENT_FROM_MS {
            emit(
                out,
                LinkEvent::ChainTone {
                    tone: ChainToneKind::Soft,
                },
            );
            return;
        }
        emit(
            out,
            LinkEvent::ChainTone {
                tone: ChainToneKind::Urgent,
            },
        );
        // A catch-up after a jump past 300 s still shows the prompt once.
        if !self.chain.prompted {
            self.chain.prompted = true;
            emit(out, LinkEvent::ChainPrompt);
        }
    }

    /// "Keep trying": only the tone chain restarts; the transport and the level 1 clock stay.
    pub(super) fn on_keep_trying(&mut self) {
        if self.connected_once() || self.mode != Mode::Running {
            return;
        }
        self.chain = Chain {
            t0: self.now,
            ..Chain::default()
        };
    }
}
