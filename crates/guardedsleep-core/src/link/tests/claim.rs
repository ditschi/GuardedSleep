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

// spec: parent-alerts/claim-during-an-alert
#[test]
fn a_hub_member_numbers_its_noise_events_with_the_nonce_of_the_hub() {
    let mut l = Link::new(cfg(Role::Baby)).unwrap();
    l.join_hub(7);
    l.handle(0, LinkInput::Start { entropy: 42 });
    assert_eq!(l.current_event(), None, "no event before any noise");
    for t in (1_000..4_000).step_by(100) {
        l.handle(t, LinkInput::AudioLevel { rms: 0.9 });
    }
    assert_eq!(
        l.current_event(),
        Some(NoiseEventRef { nonce: 7, seq: 1 }),
        "the first loud event carries the hub's nonce of this run"
    );
}
