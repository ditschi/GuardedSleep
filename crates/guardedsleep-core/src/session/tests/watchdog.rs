//! The parent's watchdog over the verified peer.

use super::common::*;
use crate::session::{Input, SessionEvent};

fn link_lost(a: &[crate::session::Action]) -> bool {
    has_event(a, |e| matches!(e, SessionEvent::LinkLost { .. }))
}

#[test]
fn parent_detects_stale_peer_once_and_ends_the_session() {
    let mut pair = Pair::verified();
    assert!(!link_lost(&pair.parent.handle(15_000, Input::Tick)));
    let lost = pair.parent.handle(15_008, Input::Tick);
    assert!(has_event(
        &lost,
        |e| matches!(e, SessionEvent::LinkLost { reason } if reason == "heartbeat_stale")
    ));
    assert!(pair.parent.handle(20_000, Input::Tick).is_empty());
}

#[test]
fn heartbeat_resets_watchdog() {
    let mut pair = Pair::verified();
    let hb = data_texts(&pair.baby.handle(5_007, Input::Tick))
        .pop()
        .unwrap();
    pair.parent.handle(5_008, data_message(hb));
    assert!(!link_lost(&pair.parent.handle(20_000, Input::Tick)));
}
