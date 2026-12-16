//! The baby side of a going-to-the-baby claim: which event the hub may forward.

use super::alert_sequence::{NOW, Run};
use super::common::*;
use crate::link::constants::STILL_LOUD_MS;
use crate::link::*;
use crate::protocol::{DataMessage, DeviceStatus, NoiseEventRef, OtherParent, Role};
use crate::time::MonoMs;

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
    // Explicit hold: the 3 s of loud samples below must pass it (the config default is 5 s).
    l.handle(
        0,
        LinkInput::SetNoiseGate {
            threshold: 0.12,
            hold_ms: 1_000,
            window_ms: None,
        },
    );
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

const EVENT: NoiseEventRef = NoiseEventRef { nonce: 7, seq: 1 };

/// The baby's noise alert for `EVENT` reaches the parent at `now`.
fn alert_for_event(l: &mut Link, now: MonoMs, out: &mut Vec<LinkAction>) {
    let msg = DataMessage::NoiseAlert {
        rms: 0.5,
        t: now.as_millis() as f64,
        probe: false,
        event: Some(EVENT),
        reopen: None,
    };
    clocked(l, now).on_peer_message(msg, out);
}

/// The hub forwards the other parent's claim of `EVENT`, made 1 s before `now`.
fn claimed_elsewhere(l: &mut Link, now: MonoMs, out: &mut Vec<LinkAction>) {
    let since = now.as_millis().saturating_sub(1_000);
    let msg = DataMessage::NoiseAckedElsewhere {
        event: EVENT,
        since,
    };
    clocked(l, now).on_peer_message(msg, out);
}

/// The parent's own link is lost at 2 s; does that end a claim?
fn link_loss_ends_a_claim(l: &mut Link) -> bool {
    let mut out = Vec::new();
    clocked(l, at(2_000)).on_verified_attempt_lost(1_900, &mut out);
    events(out)
        .iter()
        .any(|e| matches!(e, LinkEvent::NoiseClaimEnded { .. }))
}

#[test]
fn a_silenced_parent_alerts_again_when_its_own_link_is_lost() {
    let mut l = parent();
    let mut out = Vec::new();
    alert_for_event(&mut l, at(0), &mut out);
    claimed_elsewhere(&mut l, at(1_000), &mut out);
    assert!(
        link_loss_ends_a_claim(&mut l),
        "the silence ends with the link: the alert resumes on the safe side"
    );
}

#[test]
fn a_claim_end_for_an_alert_that_was_never_silenced_reports_nothing() {
    let mut l = parent();
    let mut out = Vec::new();
    alert_for_event(&mut l, at(0), &mut out);
    clocked(&mut l, at(1_000))
        .on_peer_message(DataMessage::NoiseClaimEnded { event: EVENT }, &mut out);
    assert!(
        !events(out)
            .iter()
            .any(|e| matches!(e, LinkEvent::NoiseClaimEnded { .. })),
        "no claim silenced this alert, so no claim ends"
    );
    assert!(!link_loss_ends_a_claim(&mut l));
}

/// A parent whose alert runs from 0 and stays loud until `loud_until`; the other parent claims it
/// at 5 s. Returns the run and the claim's events.
fn claimed_run(loud_until: u64) -> (Run, Vec<LinkEvent>) {
    let mut run = Run::new(NOW, NOW);
    run.loud_until = loud_until;
    let mut out = Vec::new();
    alert_for_event(&mut run.l, at(100), &mut out);
    run.advance_to(4_999);
    out.clear();
    claimed_elsewhere(&mut run.l, at(5_000), &mut out);
    (run, events(out))
}

// spec: parent-alerts/other-parent-claimed
#[test]
fn a_claim_of_the_other_parent_stops_tone_and_vibration_but_not_the_alert() {
    let (mut run, claim) = claimed_run(u64::MAX);
    let claimed_at = run.timeline.len();
    run.advance_to(100_000);

    let after: Vec<&LinkEvent> = claim
        .iter()
        .chain(run.timeline[claimed_at..].iter().map(|(_, e)| e))
        .collect();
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

/// The last loud report of a claimed event in the claim-end tests: the noise stops after it.
/// Volume step 1 and its tone come due at 22 s, while the claim lasts, and are held.
const LAST_LOUD: u64 = 25_000;

/// The claim of a run that stayed loud until `LAST_LOUD` ends at `now`; the tones and steps that
/// ending emits, as (kind, index).
fn claim_end_replays_at(now: MonoMs) -> Vec<(&'static str, u8)> {
    let (mut run, _) = claimed_run(LAST_LOUD);
    run.advance_to(now.as_millis() - 1);
    let mut out = Vec::new();
    clocked(&mut run.l, now)
        .on_peer_message(DataMessage::NoiseClaimEnded { event: EVENT }, &mut out);
    events(out)
        .into_iter()
        .filter_map(|e| match e {
            LinkEvent::AlertToneDue { index, .. } => Some(("tone", index)),
            LinkEvent::AlertVolumeStep { index, .. } => Some(("step", index)),
            _ => None,
        })
        .collect()
}

// spec: parent-alerts/claim-expires-while-still-loud
#[test]
fn a_claim_that_ends_while_still_loud_resumes_at_the_held_tone_and_step() {
    assert_eq!(
        claim_end_replays_at(at(30_000)),
        vec![("tone", 1), ("step", 1)],
        "the newest tone and step that came due during the claim resume the alert"
    );
}

#[test]
fn a_claim_that_ends_exactly_still_loud_ms_after_the_last_report_still_resumes() {
    assert_eq!(
        claim_end_replays_at(at(LAST_LOUD + STILL_LOUD_MS)),
        vec![("tone", 1), ("step", 1)]
    );
}

#[test]
fn a_claim_that_ends_after_the_noise_stopped_replays_nothing() {
    for now in [LAST_LOUD + STILL_LOUD_MS + 1, LAST_LOUD + 60_000] {
        assert_eq!(
            claim_end_replays_at(at(now)),
            vec![],
            "at {now}: a missed tone is not replayed once the noise stopped"
        );
    }
}

/// A parent whose baby reports a second parent device and whose alert for `EVENT` runs.
fn parent_that_may_claim() -> Link {
    let mut l = parent();
    l.watch.peer_status = Some(DeviceStatus {
        other_parent: Some(OtherParent::Connected),
        ..DeviceStatus::default()
    });
    alert_for_event(&mut l, at(100), &mut Vec::new());
    l
}

fn claim_results(out: Vec<LinkAction>) -> Vec<(u64, bool, bool)> {
    events(out)
        .into_iter()
        .filter_map(|e| match e {
            LinkEvent::NoiseClaimResult {
                event_id,
                delivered,
                nobody_else,
            } => Some((event_id, delivered, nobody_else)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_claim_that_cannot_be_sent_is_reported_as_not_delivered() {
    let mut l = parent_that_may_claim();
    let mut out = Vec::new();
    clocked(&mut l, at(200)).on_claim_noise(&mut out);
    let results = claim_results(out);
    assert_eq!(results.len(), 1, "{results:?}");
    assert!(!results[0].1 && !results[0].2);
    assert!(l.watch.event.as_ref().is_some_and(|e| e.acked));
}

#[test]
fn the_claim_input_reaches_the_claim_handler() {
    let mut l = parent_that_may_claim();
    let results = claim_results(l.handle(200, LinkInput::ClaimNoise));
    assert_eq!(results.len(), 1, "{results:?}");
}

#[test]
fn the_hubs_answer_to_a_waiting_claim_reaches_the_screen_once() {
    let mut l = parent_that_may_claim();
    l.pending_claim_for_test(EVENT, 5, 10_000);
    let answer = DataMessage::NoiseAckResult {
        event: EVENT,
        delivered: true,
        nobody_else: false,
    };
    let mut out = Vec::new();
    l.on_hub_claim_message(answer.clone(), &mut out);
    assert_eq!(claim_results(out), vec![(5, true, false)]);
    let mut again = Vec::new();
    l.on_hub_claim_message(answer, &mut again);
    assert!(claim_results(again).is_empty());
}

#[test]
fn the_answer_for_another_event_leaves_the_claim_waiting() {
    let mut l = parent_that_may_claim();
    l.pending_claim_for_test(EVENT, 5, 10_000);
    let other = NoiseEventRef { nonce: 7, seq: 2 };
    let mut out = Vec::new();
    l.on_hub_claim_message(
        DataMessage::NoiseAckResult {
            event: other,
            delivered: true,
            nobody_else: false,
        },
        &mut out,
    );
    assert!(claim_results(out).is_empty());
    let mut late = Vec::new();
    clocked(&mut l, at(10_000)).claim_housekeeping(&mut late);
    assert_eq!(claim_results(late), vec![(5, false, false)]);
}

#[test]
fn a_claim_the_hub_did_not_answer_in_time_is_reported_not_delivered_once() {
    let mut l = parent_that_may_claim();
    l.pending_claim_for_test(EVENT, 5, 10_000);
    let mut early = Vec::new();
    clocked(&mut l, at(9_999)).claim_housekeeping(&mut early);
    assert!(claim_results(early).is_empty());
    let mut due = Vec::new();
    clocked(&mut l, at(10_000)).claim_housekeeping(&mut due);
    assert_eq!(claim_results(due), vec![(5, false, false)]);
    let mut again = Vec::new();
    clocked(&mut l, at(10_001)).claim_housekeeping(&mut again);
    assert!(claim_results(again).is_empty());
}
