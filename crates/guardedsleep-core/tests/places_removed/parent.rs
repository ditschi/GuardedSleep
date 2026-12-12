//! The parent side: only a removed notice with the right key, attempt and outcome counts.

use crate::common::*;
use crate::support::*;
use guardedsleep_core::link::LinkState;

// spec: parent-manager/delivered
// spec: connection-status/card-after-removal
#[test]
fn a_verified_removed_notice_stops_the_parent_once_even_after_it_was_connected() {
    for connected in [false, true] {
        let mut w = waiting_parent(connected);
        let text = notice(&w, "places_removed", &SECRET, Some(1));
        w.inject_data(PARENT, &text);
        assert_eq!(removed_events(&w, PARENT), 1, "one notice");
        assert_eq!(cleared(&w, PARENT), 1, "the resume is cleared");
        assert_eq!(w.state(PARENT), LinkState::Stopped);
        w.advance(120_000);
        assert_eq!(removed_events(&w, PARENT), 1, "still one notice");
        assert_eq!(w.status(PARENT).level, 0);
        assert_eq!(w.nodes[PARENT].max_level, 0, "never escalated");
        assert_eq!(w.count_events(PARENT, 0, is_link_lost), 0);
        assert_eq!(w.live_attempts(PARENT), 0, "no retry");
    }
}

// spec: parent-manager/forged-removed-notice-attack
#[test]
fn a_removed_notice_with_another_key_is_a_bad_baby_proof() {
    let mut w = waiting_parent(false);
    let forged = notice(&w, "places_removed", &[0x44; 32], Some(1));
    w.inject_data(PARENT, &forged);
    assert_eq!(removed_events(&w, PARENT), 0);
    assert_eq!(cleared(&w, PARENT), 0, "the pairing stays");
    assert_eq!(w.count_events(PARENT, 0, failed("baby_proof_mismatch")), 1);
}

// spec: parent-manager/forged-removed-notice-attack
#[test]
fn the_outcome_is_bound_into_the_tag() {
    // A places-full tag does not pass as removed, and a removed tag is no places-full notice.
    let mut w = waiting_parent(false);
    let full_tag = notice(&w, "places_removed", &SECRET, None);
    w.inject_data(PARENT, &full_tag);
    assert_eq!(
        removed_events(&w, PARENT),
        0,
        "a places-full tag as removed"
    );
    let removed_tag = notice(&w, "places_full", &SECRET, Some(1));
    w.inject_data(PARENT, &removed_tag);
    assert_eq!(cleared(&w, PARENT), 0, "a removed tag as places full");
}

// spec: parent-manager/forged-removed-notice-attack
#[test]
fn a_removed_notice_of_an_earlier_attempt_is_no_notice() {
    let mut w = waiting_parent(false);
    let old = notice(&w, "places_removed", &SECRET, Some(1));
    w.restart(BABY, 11);
    w.restart(PARENT, 12);
    w.nodes[BABY].baby_proof = ProofFault::Withhold;
    for _ in 0..180 {
        if w.live_fp(PARENT).is_some() && w.live_fp(BABY).is_some() {
            break;
        }
        w.advance_by(50, 50);
    }
    assert_ne!(notice(&w, "places_removed", &SECRET, Some(1)), old);
    w.inject_data(PARENT, &old);
    assert_eq!(removed_events(&w, PARENT), 0, "the tag binds the attempt");
    assert_eq!(cleared(&w, PARENT), 0);
}
