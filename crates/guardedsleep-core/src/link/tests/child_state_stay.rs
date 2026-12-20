// aihealth: disable=primitive_obsession -- the helpers take clock readings in ms and plain event numbers, like the fake-clock tests they serve
//! The parent core's behaviour while it stays with the child (`one-quiet-rule` slice 5, D5 and
//! D6): the 8 hour question of a stay and the loud-child question the hub asks through
//! `child_state_result.ask`. The hub side of the loud-child rule is in `hub/tests/loud_child.rs`.

use super::alert_sequence::{NOW, Run};
use super::child_state_visit::{
    MIN, asks, from_hub, holder_ends, other, peer_ends, peer_holds, vibrations,
};
use super::common::*;
use super::pause::alerts_started;
use super::soft_window::soft_windows;
use crate::link::*;
use crate::protocol::{ChildStateMode, ChildStateReason, DataMessage};

const HOUR: u64 = 60 * MIN;

/// A holder with no noise that starts a stay at 1 s.
fn staying() -> Run {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(
        at(1_000),
        LinkInput::StartChildState {
            mode: ChildStateMode::Stay,
        },
    );
    r
}

/// The hub's word to the holder of state 1 that the loud-child rule asks.
fn loud_child_ask() -> DataMessage {
    DataMessage::ChildStateResult {
        id: 1,
        delivered: true,
        nobody_else: false,
        held: false,
        ask: true,
        other_name: "Ben".to_owned(),
    }
}

/// The events of the run as the platform sees them on the wire (`type` names).
fn event_types(r: &Run) -> Vec<(u64, String)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| {
            let v = serde_json::to_value(e).ok()?;
            Some((*t, v.get("type")?.as_str()?.to_owned()))
        })
        .filter(|(_, ty)| ty != "status")
        .collect()
}

#[test]
// spec: parent-alerts/the-8-hour-question
fn a_stay_asks_nothing_at_30_minutes_and_once_after_8_hours() {
    let mut r = staying();
    r.advance_to(1_000 + 30 * MIN + 1_000);
    assert_eq!(asks(&r), vec![], "a stay has no 30 minute question");
    r.advance_to(1_000 + 8 * HOUR - 1_000);
    assert_eq!(asks(&r), vec![], "not before 8 hours");
    r.advance_to(1_000 + 8 * HOUR + 1_000);
    assert_eq!(asks(&r), vec![(1_000 + 8 * HOUR, 1)]);
}

#[test]
// spec: parent-alerts/the-8-hour-question
fn an_unanswered_8_hour_question_vibrates_again_after_1_min_and_ends_after_2_min() {
    let mut r = staying();
    let q = 1_000 + 8 * HOUR;
    r.advance_to(q + 3 * MIN);
    assert_eq!(asks(&r), vec![(q, 1), (q + MIN, 2)]);
    assert_eq!(
        holder_ends(&r),
        vec![(q + 2 * MIN, ChildStateReason::Unanswered)]
    );
    assert_eq!(soft_windows(&r), vec![], "no gentle start after any end");
}

#[test]
// spec: parent-alerts/the-8-hour-question
fn a_confirmed_8_hour_question_restarts_the_8_hours() {
    let mut r = staying();
    let q = 1_000 + 8 * HOUR;
    r.advance_to(q + 10_000);
    r.l.trust_for_test();
    r.l.handle(q + 10_000, LinkInput::ConfirmChildState);
    r.advance_to(q + 10_000 + 8 * HOUR + 1_000);
    assert_eq!(
        asks(&r),
        vec![(q, 1), (q + 10_000 + 8 * HOUR, 1)],
        "the second question comes 8 hours after the yes"
    );
    assert_eq!(holder_ends(&r), vec![]);
}

#[test]
// spec: parent-alerts/the-staying-device-asks-during-long-noise
fn the_hub_s_loud_child_question_makes_the_holder_vibrate_and_ask_every_time() {
    let mut r = staying();
    r.advance_to(150_000);
    from_hub(&mut r, 150_000, loud_child_ask());
    r.advance_to(180_000 - 1);
    from_hub(&mut r, 180_000, loud_child_ask());
    r.advance_to(200_000);
    let asked: Vec<u64> = event_types(&r)
        .into_iter()
        .filter(|(_, ty)| ty == "ask_loud_child")
        .map(|(t, _)| t)
        .collect();
    assert_eq!(asked, vec![150_000, 180_000], "{:?}", event_types(&r));
    assert_eq!(holder_ends(&r), vec![], "a question ends nothing");
}

#[test]
// spec: parent-alerts/the-staying-device-asks-during-long-noise
fn a_tap_on_the_loud_child_question_sends_a_new_stay_and_keeps_the_state() {
    let mut r = staying();
    r.advance_to(150_000);
    r.l.trust_for_test();
    from_hub(&mut r, 150_000, loud_child_ask());
    let sent = r.l.handle(160_000, LinkInput::ConfirmChildState);
    assert!(
        sent.iter().any(|a| matches!(a,
            LinkAction::SendData { text, .. } if text.contains("\"child_state\"") && text.contains("\"stay\""))),
        "a new stay goes to the hub: {sent:?}"
    );
    assert_eq!(holder_ends(&r), vec![]);
}

#[test]
// spec: parent-alerts/monitoring-stopped-while-staying-failure
fn stopping_the_monitoring_while_staying_sends_an_end_with_stopped() {
    let mut r = staying();
    r.advance_to(10_000);
    r.l.trust_for_test();
    let sent = r.l.handle(
        10_000,
        LinkInput::EndChildState {
            reason: ChildStateReason::Stopped,
        },
    );
    assert!(
        sent.iter().any(|a| matches!(a,
            LinkAction::SendData { text, .. } if text.contains("\"end\"") && text.contains("\"stopped\""))),
        "{sent:?}"
    );
    assert!(events(sent).iter().any(|e| matches!(
        e,
        LinkEvent::ChildStateEnded {
            reason: ChildStateReason::Stopped
        }
    )));
}

#[test]
// spec: parent-alerts/the-staying-device-dies-failure
fn the_staying_holder_ends_its_state_when_its_own_link_is_down_for_60_s() {
    let mut r = staying();
    r.advance_to(10_000);
    r.connected = false;
    r.advance_to(150_000);
    let ends = holder_ends(&r);
    assert!(
        matches!(ends.as_slice(), [(t, ChildStateReason::Lost)] if (70_000..=100_000).contains(t)),
        "{ends:?}"
    );
}

#[test]
// spec: parent-alerts/no-longer-with-the-child-ends-staying
fn when_the_other_parent_stops_staying_a_running_event_alerts_at_once_and_normally() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    peer_holds(&mut r, 1_000, 100_000, ChildStateMode::Stay);
    r.loud_until = u64::MAX;
    r.noise_alert_at(at(50_000));
    peer_ends(&mut r, 100_000);
    r.advance_to(120_000);
    assert_eq!(vibrations(&r), 0, "silent until the end");
    assert_eq!(soft_windows(&r), vec![]);
    assert!(
        matches!(alerts_started(&r).as_slice(), [(t, _, false)] if *t >= 100_000),
        "silent until the end, then one normal alert: {:?}",
        alerts_started(&r)
    );
}

#[test]
// spec: parent-alerts/staying-without-a-running-state
fn the_other_parent_staying_silences_this_device_for_every_noise_event() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    from_hub(&mut r, 1_000, other(ChildStateMode::Stay));
    r.noise_alert_at(at(5_000));
    r.advance_to(60_000);
    assert_eq!(alerts_started(&r), vec![], "a stay silences like a visit");
}
