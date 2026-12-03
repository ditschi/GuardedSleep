//! The parent's proof of the pinned secret.

use crate::common::*;
use crate::support::{is_unknown_parent_warning, named_pair, names};
use guardedsleep_core::link::{LinkEvent, LinkState};

/// A pairing that pinned, then both devices restart; the parent's proof is faulty on the restart.
fn restart_with_faulty_proof(fault: ProofFault) -> (World, usize) {
    let mut w = named_pair("Pixel 8");
    w.connect_pair();
    w.nodes[PARENT].parent_proof = fault;
    let m = w.mark(BABY);
    w.restart(BABY, 11);
    w.restart(PARENT, 12);
    (w, m)
}

// spec: pairing/attacker-holds-the-psk-and-every-relayed-envelope
#[test]
fn a_tampered_proof_gets_no_microphone_path_and_no_data() {
    let (mut w, m) = restart_with_faulty_proof(ProofFault::Corrupt);
    let pm = w.mark(PARENT);
    // The baby hears something loud the whole time.
    loud(&mut w, 40_000);
    assert!(w.count_events(BABY, m, failed("parent_proof_mismatch")) >= 1);
    assert!(w.count_events(BABY, m, is_unknown_parent_warning) >= 1);
    assert_eq!(
        w.count_events(BABY, m, |e| matches!(
            e,
            LinkEvent::Status { status } if status.state == LinkState::Connected
        )),
        0,
        "an attempt that did not prove its parent is never a link"
    );
    assert!(names(&w, BABY, m).is_empty());
    assert!(
        w.nodes[BABY].mic_calls.iter().all(|on| !on),
        "the microphone path never opened: {:?}",
        w.nodes[BABY].mic_calls
    );
    // What the parent got from that attempt: no sound level, no alerts, no phone state.
    for e in w.events_since(PARENT, pm) {
        match e {
            LinkEvent::PeerHeartbeat { rms, .. } => assert_eq!(*rms, None),
            LinkEvent::NoiseAlert { .. } | LinkEvent::PeerStatus { .. } => {
                panic!("sent to an unproven parent: {e:?}")
            }
            _ => {}
        }
    }
}

#[test]
fn a_missing_proof_is_refused_after_ten_seconds() {
    let (mut w, m) = restart_with_faulty_proof(ProofFault::Withhold);
    w.advance(40_000);
    let refusals = w.count_events(BABY, m, failed("parent_proof_missing"));
    assert!(refusals >= 1, "no refusal");
    assert!(w.count_events(BABY, m, is_unknown_parent_warning) >= 1);
    assert_ne!(w.state(BABY), LinkState::Connected);
    assert!(w.nodes[BABY].mic_calls.iter().all(|on| !on));
}

#[test]
fn a_refused_attempt_does_not_reset_the_baby_outage() {
    let (mut w, m) = restart_with_faulty_proof(ProofFault::Corrupt);
    w.advance(200_000);
    // The refused attempts never counted as recovery, so the outage kept its start.
    assert_eq!(w.count_events(BABY, m, is_restored), 0);
}
