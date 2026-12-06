//! The chain's slot arithmetic and the guards of "Keep trying" (the timeline is in
//! `tests/link_pair/chain.rs`).

use super::common::*;
use crate::link::chain::slot_after;
use crate::link::*;
use crate::protocol::Role;

#[test]
fn the_slot_after_the_fast_window_is_a_slow_step() {
    assert_eq!(slot_after(119_999), 120_000);
    // At 120 s the fast window is over: the next slot is 30 s later, not 15 s.
    assert_eq!(slot_after(120_000), 150_000);
    assert_eq!(slot_after(0), 15_000);
}

fn parent_after(c: LinkConfig, keep_trying_at: u64) -> u64 {
    let mut l = Link::new(c).unwrap();
    l.handle(0, LinkInput::Start { entropy: 1 });
    l.handle(keep_trying_at - 1, LinkInput::Tick);
    l.handle(keep_trying_at, LinkInput::KeepTrying);
    l.chain.t0
}

#[test]
fn keep_trying_restarts_a_running_never_connected_chain() {
    let mut c = cfg(Role::Parent);
    c.connected_since_start = false;
    assert_eq!(parent_after(c, 40_000), 40_000);
}

#[test]
fn keep_trying_is_ignored_once_a_connection_was_made() {
    // The cfg() parent resumes a run that had connected.
    assert_eq!(parent_after(cfg(Role::Parent), 40_000), 0);
}

#[test]
fn keep_trying_is_ignored_while_the_link_is_stopped() {
    let mut c = cfg(Role::Parent);
    c.connected_since_start = false;
    let mut l = Link::new(c).unwrap();
    l.handle(0, LinkInput::Start { entropy: 1 });
    l.handle(10_000, LinkInput::Stop);
    l.handle(40_000, LinkInput::KeepTrying);
    assert_eq!(l.chain.t0, 0);
}
