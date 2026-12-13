//! A remote change of a parent's own gate is not an alert: it fires none, acknowledges none, does
//! not end a loud gate early, and leaves listening and a talk alone (`parent-adjusts-sensitivity`
//! D10, slice 9). Time is the fake clock the tests hand in.
// aihealth: disable=primitive_obsession -- the helpers take a clock reading in ms and a level, like the fake-clock tests they serve

use super::super::test_support::*;
use super::super::*;
use super::remote_gate::{deliver, params, trusted_hub};
use crate::noise::RELEASE_MS;
use crate::protocol::DataMessage;

/// Parent 0 asks for this threshold and hold time at `now`.
fn change(hub: &mut BabyHub, now: u64, threshold: f64, hold_ms: u64) -> Vec<HubAction> {
    let text =
        format!(r#"{{"type":"set_noise_gate","v":3,"threshold":{threshold},"hold_ms":{hold_ms}}}"#);
    deliver(hub, id(0), now, &text)
}

/// One level at `now`; the noise alerts link 0 sent.
fn level(hub: &mut BabyHub, now: u64, rms: f64) -> usize {
    let mut actions = hub.handle(now, HubInput::AudioLevel { rms });
    actions.extend(tick(hub, now));
    sent(&actions, id(0))
        .iter()
        .filter(|m| matches!(m, DataMessage::NoiseAlert { .. }))
        .count()
}

/// Levels of `rms` every 100 ms from `from` to `to`; the alerts link 0 sent and the time reached.
fn sound(hub: &mut BabyHub, span: (u64, u64), rms: f64) -> usize {
    (span.0..=span.1)
        .step_by(100)
        .map(|now| level(hub, now, rms))
        .sum()
}

fn loud(hub: &BabyHub) -> bool {
    hub.gates[0].is_loud()
}

// spec: audio-monitoring/change-in-a-quiet-room-fires-no-alert-failure-guard
#[test]
fn lowering_the_threshold_in_a_quiet_room_fires_no_alert() {
    let mut hub = trusted_hub();
    assert_eq!(sound(&mut hub, (1_100, 3_000), 0.001), 0);
    let out = change(&mut hub, 3_100, 0.0018, 5_000);
    assert!(
        sent(&out, id(0))
            .iter()
            .all(|m| !matches!(m, DataMessage::NoiseAlert { .. }))
    );
    assert_eq!(sound(&mut hub, (3_200, 30_000), 0.001), 0);
    assert!(!loud(&hub));
}

/// A loud gate with its alert (sound until 8 000 ms), then the change at 8 100 ms; the gate must
/// stay loud right after it and through the release time, and be quiet once that has passed.
fn loud_gate_then_change(change_to: (f64, u64), rms_after: f64) {
    let mut hub = trusted_hub();
    assert!(sound(&mut hub, (1_100, 8_000), 0.2) > 0, "the alert came");
    assert!(loud(&hub));
    change(&mut hub, 8_100, change_to.0, change_to.1);
    assert_eq!(params(&hub, 0), change_to);
    assert!(loud(&hub), "the change does not turn the gate quiet");
    // The release counts from the last sample that reached the threshold, at 8 000 ms.
    sound(&mut hub, (8_200, 8_000 + RELEASE_MS - 200), rms_after);
    assert!(loud(&hub), "still loud inside the release time");
    sound(
        &mut hub,
        (8_000 + RELEASE_MS - 100, 8_000 + RELEASE_MS + 300),
        rms_after,
    );
    assert!(!loud(&hub), "quiet by the normal release");
}

// spec: audio-monitoring/change-during-an-active-alert
#[test]
fn raising_the_threshold_during_an_alert_lets_the_gate_release_normally() {
    // The sound goes on at 0.2, below the new threshold.
    loud_gate_then_change((0.5, 5_000), 0.2);
}

// spec: audio-monitoring/longer-hold-during-a-loud-gate
#[test]
fn a_longer_hold_keeps_a_loud_gate_loud_until_its_release() {
    loud_gate_then_change((0.01, 15_000), 0.001);
}

// spec: audio-monitoring/change-during-listen
#[test]
fn a_change_while_listening_keeps_the_audio_flowing() {
    let mut hub = trusted_hub();
    deliver(
        &mut hub,
        id(0),
        1_500,
        r#"{"type":"listen","v":3,"enabled":true}"#,
    );
    let out = change(&mut hub, 2_000, 0.0316, 10_000);
    let mine = of_link(&out, id(0));
    assert!(
        !mine
            .iter()
            .any(|a| matches!(a, LinkAction::SetMicEnabled { enabled: false })),
        "the microphone stays open"
    );
    assert!(
        !mine.iter().any(|a| matches!(
            a,
            LinkAction::Emit {
                event: crate::link::LinkEvent::ListenChanged { .. }
            }
        )),
        "listening is not touched"
    );
}

// spec: audio-monitoring/change-during-a-talk
#[test]
fn a_change_during_a_talk_leaves_the_pause_and_applies_its_values_after_it() {
    let mut hub = trusted_hub();
    hub.talk.begin_pause(crate::time::MonoMs::new(1_500), 1);
    assert!(hub.talk.is_paused());
    change(&mut hub, 2_000, 0.0316, 10_000);
    assert!(hub.talk.is_paused(), "the pause is unchanged");
    assert_eq!(
        params(&hub, 0),
        (0.0316, 10_000),
        "the values are set for when it ends"
    );
}
