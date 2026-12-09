//! A parent that is waiting for the baby's proof receives `places_full`.

use crate::common::*;
use crate::support::*;
use guardedsleep_core::link::LinkState;

// spec: link-supervision/grandma-joins-while-mum-and-dad-listen
// spec: link-supervision/grandma-stays-on-home
// spec: connection-status/grandma-is-told-she-is-not-listening
#[test]
fn a_new_parent_that_hears_places_full_stops_without_escalating() {
    let mut w = told_places_full(false);
    assert_eq!(places_full_events(&w, PARENT), 1, "one notice");
    assert_eq!(cleared(&w, PARENT), 1, "the resume is cleared");
    w.advance(120_000);
    assert_eq!(places_full_events(&w, PARENT), 1, "still one notice");
    assert_eq!(w.status(PARENT).level, 0);
    assert_eq!(w.nodes[PARENT].max_level, 0, "never escalated");
    assert_ne!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.count_events(PARENT, 0, is_link_lost), 0);
    assert_eq!(w.count_events(PARENT, 0, is_failed), 0, "no failure either");
    assert_eq!(w.live_attempts(PARENT), 0, "no retry");
    assert_eq!(w.nodes[PARENT].open_signaling_calls, 1, "no new attempt");
}

// A stopped parent is started again by the user (join on request), like an idle one.
// spec: link-supervision/grandma-joins-while-mum-and-dad-listen
#[test]
fn a_parent_told_places_full_runs_again_when_the_user_starts_it() {
    let mut w = told_places_full(false);
    assert_eq!(w.state(PARENT), LinkState::Stopped);
    w.start(PARENT, 77);
    assert_eq!(w.state(PARENT), LinkState::Connecting);
}

// spec: link-supervision/forged-places-full-from-an-old-pairing-attack
#[test]
fn a_places_full_tagged_with_another_secret_is_no_notice() {
    let mut w = waiting_parent(false);
    let forged = honest(&w, &[0x44; 32]);
    w.inject_data(PARENT, &forged);
    assert_eq!(places_full_events(&w, PARENT), 0);
    assert_eq!(cleared(&w, PARENT), 0);
    assert_eq!(
        w.count_events(PARENT, 0, failed("baby_proof_mismatch")),
        1,
        "a bad tag is a bad baby proof"
    );
}

// spec: link-supervision/replayed-places-full-attack
#[test]
fn a_places_full_of_an_earlier_attempt_is_no_notice() {
    let mut w = waiting_parent(false);
    let old = honest(&w, &SECRET);
    // Both sides start over: the new attempt has new certificates.
    w.restart(BABY, 11);
    w.restart(PARENT, 12);
    w.nodes[BABY].baby_proof = ProofFault::Withhold;
    for _ in 0..180 {
        if w.live_fp(PARENT).is_some() && w.live_fp(BABY).is_some() {
            break;
        }
        w.advance_by(50, 50);
    }
    assert!(w.live_fp(PARENT).is_some() && w.live_fp(BABY).is_some());
    assert_ne!(
        honest(&w, &SECRET),
        old,
        "a new attempt has other fingerprints"
    );
    w.inject_data(PARENT, &old);
    assert_eq!(
        places_full_events(&w, PARENT),
        0,
        "the tag binds the attempt"
    );
    assert_eq!(cleared(&w, PARENT), 0);
}

// spec: link-supervision/forged-places-full-from-an-old-pairing-attack
#[test]
fn a_places_full_in_any_other_state_is_ignored() {
    // Connected and trusted: the baby proof is no longer due and nothing is unacknowledged.
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.connect_pair();
    w.advance(5_000);
    let text = honest(&w, &SECRET);
    w.inject_data(PARENT, &text);
    assert_eq!(places_full_events(&w, PARENT), 0);
    assert_eq!(w.state(PARENT), LinkState::Connected);
}

// spec: link-supervision/new-parent-paired-a-minute-ago-failure
#[test]
fn an_unknown_type_before_the_proof_neither_closes_nor_resets_the_timer() {
    let mut w = waiting_parent(false);
    let mark = w.mark(PARENT);
    // One unknown message every second, all inside the ten seconds the baby has.
    for _ in 0..8 {
        w.inject_data(PARENT, r#"{"type":"places_nearly_full","v":3}"#);
        w.advance_by(1_000, 50);
        assert_eq!(
            w.count_events(PARENT, mark, is_failed),
            0,
            "an unknown type closes nothing"
        );
    }
    w.advance(6_000);
    assert_eq!(
        w.count_events(PARENT, mark, failed("baby_proof_missing")),
        1,
        "the proof timer ran on from the start of the attempt"
    );
}

// spec: link-supervision/mum-after-a-restart-failure-guard
// spec: connection-status/mum-learns-why
#[test]
fn a_resumed_parent_ignores_places_full_escalates_and_records_the_cause() {
    let mut w = told_places_full(true);
    assert_eq!(places_full_events(&w, PARENT), 0, "no stop for mum");
    assert_eq!(cleared(&w, PARENT), 0, "her resume stays");
    assert_eq!(w.status(PARENT).cause.as_deref(), Some(CAUSE_KEY));
    w.advance(120_000);
    assert!(w.status(PARENT).level >= 2, "escalation runs as usual");
    assert_eq!(w.count_events(PARENT, 0, is_link_lost), 1);
}
