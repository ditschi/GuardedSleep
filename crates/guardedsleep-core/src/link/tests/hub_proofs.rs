//! What makes a baby link a trusted, proven connection and what ends a refusal
//! (`baby-hub-five-parents`), driven through `test_support`.

use super::common::*;
use crate::link::proofs::ParentName;
use crate::link::state::{Mode, Phase};
use crate::link::*;
use crate::protocol::Role;

fn baby() -> Link {
    started(Role::Baby).0
}

fn parent_link() -> Link {
    started(Role::Parent).0
}

#[test]
fn a_proven_parent_on_a_live_verified_attempt_holds_a_place() {
    let mut l = baby();
    l.trust_for_test();
    assert!(l.parent_proven());
    assert!(l.peer_open());
}

#[test]
fn a_verified_attempt_whose_parent_proved_nothing_holds_no_place() {
    let mut l = baby();
    l.verify_without_proof_for_test();
    assert!(!l.parent_proven());
    assert!(!l.peer_open());
}

#[test]
fn a_link_without_an_attempt_has_no_proven_parent() {
    let l = baby();
    assert!(!l.parent_proven());
    assert!(!l.peer_open());
}

#[test]
fn a_proof_that_is_due_again_takes_the_place_although_the_parent_was_proven() {
    let mut l = baby();
    l.trust_for_test();
    l.trust.proof_due = Some(1_000);
    assert!(l.parent_proven());
    assert!(!l.peer_open());
}

#[test]
fn an_attempt_the_parent_did_not_prove_on_takes_no_place_although_it_is_live_verified() {
    let mut l = baby();
    l.verify_without_proof_for_test();
    l.trust.proof_due = None;
    assert!(!l.parent_proven());
    assert!(!l.peer_open());
}

#[test]
fn a_baby_always_waits_for_the_proof_of_a_verified_attempt() {
    let mut l = baby();
    l.verify_without_proof_for_test();
    assert!(l.trust.proof_due.is_some());
}

#[test]
fn a_parent_without_a_secret_and_without_a_pairing_window_trusts_a_verified_attempt_at_once() {
    let mut c = cfg(Role::Parent);
    c.pin_window_until_s = Some(10);
    let mut l = Link::new(c).unwrap();
    l.handle(0, LinkInput::Start { entropy: 42 });
    l.verify_without_proof_for_test();
    assert!(l.trust.pin.is_none(), "no window, no secret drawn");
    assert!(l.trust.proof_due.is_none());
}

/// A baby whose verified attempt is proven by a parent while the places are (not) full.
fn baby_proven_by_parent(places_full: bool) -> (Link, Vec<LinkAction>) {
    let mut l = baby();
    l.verify_without_proof_for_test();
    l.set_places_full(places_full);
    let mut out = Vec::new();
    l.trust_parent(ParentName("Mum".into()), &mut out);
    (l, out)
}

#[test]
fn places_that_are_full_refuse_the_proof_of_a_parent_and_close_the_attempt() {
    let (l, out) = baby_proven_by_parent(true);
    assert!(
        out.iter()
            .any(|a| matches!(a, LinkAction::CloseAttempt { .. })),
        "{out:?}"
    );
    assert!(!l.peer_open());
}

#[test]
fn places_that_are_not_full_trust_the_proof_of_a_parent() {
    let (l, _) = baby_proven_by_parent(false);
    assert!(l.peer_open());
}

#[test]
fn a_refusal_that_ended_is_reported_once() {
    let mut l = baby();
    l.trust_for_test();
    assert!(!l.take_refusal_over());
    l.end_refusal_for_test();
    assert!(l.take_refusal_over());
    assert!(!l.take_refusal_over());
}

#[test]
fn a_refusal_that_lingers_ends_with_its_time_to_the_millisecond() {
    let mut l = baby();
    l.trust_for_test();
    l.trust.phase = Phase::Refusing { until: 1_000 };
    l.handle(999, LinkInput::Tick);
    assert_eq!(l.trust.phase, Phase::Refusing { until: 1_000 });
    l.handle(1_000, LinkInput::Tick);
    assert_eq!(l.trust.phase, Phase::Open);
    assert!(l.take_refusal_over());
}

#[test]
fn a_refusal_ends_when_the_parent_hung_up_before_its_time() {
    let mut l = baby();
    l.trust.phase = Phase::Refusing { until: 1_000 };
    l.handle(10, LinkInput::Tick);
    assert_eq!(l.trust.phase, Phase::Open);
    assert!(l.take_refusal_over());
}

#[test]
fn a_secret_the_baby_did_not_acknowledge_yet_is_acknowledged_by_a_parent_once() {
    let mut l = parent_link();
    l.verify_without_proof_for_test();
    assert!(l.trust.pin_unacked, "the parent drew a secret");
    let mut out = Vec::new();
    assert!(l.acknowledge_pin(&mut out));
    assert!(!l.trust.pin_unacked);
    assert!(!l.acknowledge_pin(&mut out), "nothing is waiting any more");
}

#[test]
fn a_baby_has_no_secret_to_acknowledge() {
    let mut l = baby();
    l.trust.pin_unacked = true;
    let mut out = Vec::new();
    assert!(!l.acknowledge_pin(&mut out));
}

#[test]
fn a_parent_that_was_told_places_full_ignores_everything_but_a_start() {
    let mut l = parent_link();
    l.mode = Mode::PlacesFull;
    l.handle(10, LinkInput::Stop);
    assert_eq!(l.mode, Mode::PlacesFull);
    l.handle(20, LinkInput::Start { entropy: 1 });
    assert_eq!(l.mode, Mode::Running);
}
