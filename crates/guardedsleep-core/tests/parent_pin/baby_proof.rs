//! The baby proves the secret to a pinned parent.

use crate::common::*;
use crate::support::named_pair;
use guardedsleep_core::link::LinkState;

/// A pinned pairing where both devices restart and the baby's proof is faulty.
fn restart_with_faulty_baby_proof(fault: ProofFault) -> (World, usize, usize) {
    let mut w = named_pair("Pixel 8");
    w.connect_pair();
    w.nodes[BABY].baby_proof = fault;
    let (bm, pm) = (w.mark(BABY), w.mark(PARENT));
    w.restart(BABY, 11);
    w.restart(PARENT, 12);
    (w, bm, pm)
}

#[test]
fn a_pinned_parent_trusts_the_attempt_only_after_the_baby_proof() {
    let mut w = named_pair("Pixel 8");
    w.connect_pair();
    let pm = w.mark(PARENT);
    w.restart(BABY, 11);
    w.restart(PARENT, 12);
    w.advance(60_000);
    w.assert_both_connected();
    assert_eq!(w.count_events(PARENT, pm, is_connected), 1);
}

// spec: pairing/man-in-the-middle-keeps-cycling-the-parent
#[test]
fn a_tampered_baby_proof_is_no_contact_for_the_pinned_parent() {
    let (mut w, bm, pm) = restart_with_faulty_baby_proof(ProofFault::Corrupt);
    w.advance(90_000);
    assert!(w.count_events(PARENT, pm, failed("baby_proof_mismatch")) >= 1);
    assert_eq!(w.count_events(PARENT, pm, is_connected), 0);
    assert_eq!(w.count_events(PARENT, pm, is_restored), 0);
    assert_eq!(
        w.count_events(PARENT, pm, security_warning("wrong_key_attempt")),
        1,
        "one warning, rate limited"
    );
    // The outage kept its start: the alarm level is reached despite the cycling attempts.
    assert!(w.status(PARENT).level >= 2);
    assert_eq!(w.count_events(PARENT, pm, is_link_lost), 1);
    // The baby had trusted the parent (its proof was valid); only the parent refused.
    assert!(w.count_events(BABY, bm, is_connected) >= 1);
}

#[test]
fn a_missing_baby_proof_is_refused_after_ten_seconds() {
    let (mut w, _, pm) = restart_with_faulty_baby_proof(ProofFault::Withhold);
    w.advance(40_000);
    assert!(w.count_events(PARENT, pm, failed("baby_proof_missing")) >= 1);
    assert_eq!(w.count_events(PARENT, pm, is_connected), 0);
}

#[test]
fn the_first_pairing_needs_no_baby_proof() {
    // Nothing is pinned yet: both sides connect as before.
    let mut w = named_pair("Pixel 8");
    w.nodes[BABY].baby_proof = ProofFault::Withhold;
    w.connect_pair();
    assert_eq!(w.state(PARENT), LinkState::Connected);
}
