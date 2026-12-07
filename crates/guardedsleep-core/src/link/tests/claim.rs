//! The baby side of a going-to-the-baby claim: which event the hub may forward.

use super::common::*;
use crate::link::*;
use crate::protocol::{DataMessage, NoiseEventRef, Role};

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

#[test]
fn a_silenced_parent_alerts_again_when_its_own_link_is_lost() {
    let mut l = parent();
    let event = NoiseEventRef { nonce: 7, seq: 1 };
    let mut out = Vec::new();
    clocked(&mut l, at(0)).on_peer_message(
        DataMessage::NoiseAlert {
            rms: 0.5,
            t: 0.0,
            probe: false,
            event: Some(event),
        },
        &mut out,
    );
    clocked(&mut l, at(1_000)).on_peer_message(
        DataMessage::NoiseAckedElsewhere { event, since: 500 },
        &mut out,
    );
    out.clear();
    clocked(&mut l, at(2_000)).on_verified_attempt_lost(1_900, &mut out);
    assert!(
        events(out)
            .iter()
            .any(|e| matches!(e, LinkEvent::NoiseClaimEnded { .. })),
        "the silence ends with the link: the alert resumes on the safe side"
    );
}

// spec: parent-alerts/other-parent-claimed
#[test]
fn a_claim_of_the_other_parent_stops_tone_and_vibration_but_not_the_alert() {
    use super::alert_sequence::{NOW, Run};
    let mut run = Run::new(NOW, NOW);
    let event = NoiseEventRef { nonce: 7, seq: 1 };
    let mut out = Vec::new();
    clocked(&mut run.l, at(100)).on_peer_message(
        DataMessage::NoiseAlert {
            rms: 0.5,
            t: 100.0,
            probe: false,
            event: Some(event),
        },
        &mut out,
    );
    run.advance_to(4_999);
    clocked(&mut run.l, at(5_000)).on_peer_message(
        DataMessage::NoiseAckedElsewhere {
            event,
            since: 4_000,
        },
        &mut out,
    );
    let claimed_at = run.timeline.len();
    run.timeline
        .extend(events(out).into_iter().map(|e| (5_000, e)));
    run.advance_to(100_000);

    let after: Vec<&LinkEvent> = run.timeline[claimed_at..].iter().map(|(_, e)| e).collect();
    assert!(
        after
            .iter()
            .any(|e| matches!(e, LinkEvent::NoiseClaimedElsewhere { .. })),
        "the screen is told who is going to the baby: {after:?}"
    );
    assert!(
        !after.iter().any(|e| matches!(
            e,
            LinkEvent::AlertToneDue { .. } | LinkEvent::AlertChannelDue { .. }
        )),
        "no tone or vibration while the claim lasts: {after:?}"
    );
    assert!(
        !after
            .iter()
            .any(|e| matches!(e, LinkEvent::NoiseEnded { .. })),
        "the alert itself continues: {after:?}"
    );
}
