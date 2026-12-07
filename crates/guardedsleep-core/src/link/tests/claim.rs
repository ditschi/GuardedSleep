//! The baby side of a going-to-the-baby claim: which event the hub may forward.

use super::common::*;
use crate::link::*;
use crate::protocol::{NoiseEventRef, Role};

fn hub_member(nonce: u32) -> Link {
    let mut l = Link::new(cfg(Role::Baby)).unwrap();
    l.join_hub(nonce);
    l.handle(0, LinkInput::Start { entropy: 42 });
    l.audio.event = Some(NoiseEventRef { nonce, seq: 1 });
    l
}

// spec: parent-alerts/claim-from-before-a-baby-restart-is-ignored
#[test]
fn a_claim_from_before_a_baby_restart_is_not_the_current_event() {
    let mut l = hub_member(7);
    // The id the parent still holds was drawn by the run before the restart.
    l.on_peer_noise_ack(NoiseEventRef { nonce: 3, seq: 1 });
    let ack = l.take_noise_ack().expect("the hub is told of the claim");
    assert!(!ack.current, "an id of another run never matches");
    assert!(l.take_noise_ack().is_none(), "the hub takes a claim once");

    l.on_peer_noise_ack(NoiseEventRef { nonce: 7, seq: 1 });
    assert!(l.take_noise_ack().is_some_and(|a| a.current));
    l.on_peer_noise_ack(NoiseEventRef { nonce: 7, seq: 2 });
    assert!(
        l.take_noise_ack().is_some_and(|a| !a.current),
        "an event the baby has not started is no current event"
    );
}

#[test]
fn a_baby_that_is_no_hub_member_takes_no_claim() {
    let (mut l, _) = started(Role::Baby);
    l.on_peer_noise_ack(NoiseEventRef { nonce: 7, seq: 1 });
    assert!(l.take_noise_ack().is_none());
}
