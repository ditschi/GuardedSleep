// aihealth: disable=primitive_obsession -- the helpers take clock readings in ms and plain event numbers, like the fake-clock tests they serve
//! The parent core's behaviour around the child state (`one-quiet-rule` slice 4, D5 and D7): the
//! other parent's state silences this device, the holder's questions and timers, "Alerts on", and
//! the rule that no child-state end opens a gentle start.

use super::alert_sequence::{NOW, Run};
use super::common::*;
use super::pause::alerts_started;
use super::pause_end::{ended_within, paused_monitor};
use super::soft_window::soft_windows;
use crate::link::*;
use crate::protocol::{ChildStateMode, ChildStateReason, DataMessage};

pub(super) const MIN: u64 = 60_000;

pub(super) fn other(mode: ChildStateMode) -> DataMessage {
    DataMessage::ChildStateOther {
        id: 1,
        mode,
        lease_ms: 90_000,
        reason: None,
        ask_in_ms: None,
        name: "Anna".to_owned(),
    }
}

/// The hub's word arrives at `ms`.
pub(super) fn from_hub(r: &mut Run, ms: u64, msg: DataMessage) {
    r.advance_to(ms - 1);
    let mut out = Vec::new();
    clocked(&mut r.l, at(ms)).on_peer_message(msg, &mut out);
    r.timeline.extend(events(out).into_iter().map(|e| (ms, e)));
}

/// The other parent holds a state from `from` to `to`: the start, then the hub's refreshes.
pub(super) fn peer_holds(r: &mut Run, from: u64, to: u64, mode: ChildStateMode) {
    from_hub(r, from, other(mode));
    let mut t = from + 20_000;
    while t < to {
        from_hub(r, t, other(ChildStateMode::Refresh));
        t += 20_000;
    }
}

pub(super) fn peer_ends(r: &mut Run, ms: u64) {
    from_hub(r, ms, other(ChildStateMode::End));
}

/// A parent with the default setting, no noise yet, and the other parent in a visit from 1 s.
pub(super) fn silenced() -> Run {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    from_hub(&mut r, 1_000, other(ChildStateMode::Visit));
    r
}

pub(super) fn asks(r: &Run) -> Vec<(u64, u8)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| match e {
            LinkEvent::ChildStateAsk { attempt } => Some((*t, *attempt)),
            _ => None,
        })
        .collect()
}

pub(super) fn holder_ends(r: &Run) -> Vec<(u64, ChildStateReason)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| match e {
            LinkEvent::ChildStateEnded { reason } => Some((*t, *reason)),
            _ => None,
        })
        .collect()
}

/// The other parent's state was reported as over.
fn peer_cleared(r: &Run) -> bool {
    r.timeline.iter().any(|(_, e)| {
        matches!(
            e,
            LinkEvent::OtherChildState {
                mode: ChildStateMode::None,
                ..
            }
        )
    })
}

pub(super) fn vibrations(r: &Run) -> usize {
    r.timeline
        .iter()
        .filter(|(_, e)| matches!(e, LinkEvent::ShortVibration { .. }))
        .count()
}

pub(super) fn tone_or_channel(r: &Run) -> usize {
    r.timeline
        .iter()
        .filter(|(_, e)| {
            matches!(
                e,
                LinkEvent::AlertChannelDue { .. } | LinkEvent::AlertToneDue { .. }
            )
        })
        .count()
}

/// A holder with no noise that starts a visit at 1 s.
pub(super) fn visiting() -> Run {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(
        at(1_000),
        LinkInput::StartChildState {
            mode: ChildStateMode::Visit,
        },
    );
    r
}

/// One loud report a second from `from` to `to` (ms).
fn loud_seconds(r: &mut Run, from: u64, to: u64) {
    for t in (from..=to).step_by(1_000) {
        r.noise_alert_at(at(t));
    }
}

/// A paused monitor while the other parent holds a visit until `until`, with 100 s of loud
/// reports (100 s to 200 s) in the meantime.
fn paused_under_a_visit(until: u64) -> Run {
    let mut r = paused_monitor();
    peer_holds(&mut r, 1_000, until, ChildStateMode::Visit);
    loud_seconds(&mut r, 100_000, 200_000);
    r
}

/// A parent with a running loud event at 5 s (or `event_at`) under the other parent's state.
fn loud_event_under(r: &mut Run, event_at: u64) {
    r.loud_until = u64::MAX;
    r.noise_alert_at(at(event_at));
}

/// A loud event starts at `event_at` while the other parent's visit runs; the visit ends at `end`.
fn event_under_a_visit_that_ends(event_at: u64, end: u64) -> Run {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    peer_holds(&mut r, 1_000, end, ChildStateMode::Visit);
    loud_event_under(&mut r, event_at);
    peer_ends(&mut r, end);
    r
}

/// The holder's own link drops at 10 s and stays down until 200 s.
fn lost_holder() -> Run {
    let mut r = visiting();
    r.advance_to(10_000);
    r.connected = false;
    r.advance_to(200_000);
    r
}

fn reached_level_3(r: &Run) -> bool {
    r.timeline
        .iter()
        .any(|(_, e)| matches!(e, LinkEvent::Status { status } if status.level == 3))
}

/// Exactly one normal (not gentle) alert has started, and within `from..=to` ms.
fn assert_one_normal_alert_within(r: &Run, from: u64, to: u64, what: &str) {
    let started = alerts_started(r);
    assert!(
        matches!(started.as_slice(), [(t, _, false)] if (from..=to).contains(t)),
        "{what}: {started:?}"
    );
}

/// The holder's own link drops at 10 s: its state ends as `lost` between 70 s and 100 s.
pub(super) fn assert_lost_end_when_the_link_drops(mut r: Run) {
    r.advance_to(10_000);
    r.connected = false;
    r.advance_to(150_000);
    let ends = holder_ends(&r);
    assert!(
        matches!(ends.as_slice(), [(t, ChildStateReason::Lost)] if (70_000..=100_000).contains(t)),
        "{ends:?}"
    );
}

/// The question at `q` is not answered: it vibrates again 1 min later and the state ends 2 min
/// after it as `unanswered`.
pub(super) fn assert_unanswered_after(r: &mut Run, q: u64) {
    r.advance_to(q + 3 * MIN);
    assert_eq!(asks(r), vec![(q, 1), (q + MIN, 2)]);
    assert_eq!(
        holder_ends(r),
        vec![(q + 2 * MIN, ChildStateReason::Unanswered)]
    );
}

/// The actions hold a `child_state` message of the given `mode` (`"visit"` or `"stay"`).
pub(super) fn assert_sent_new_state(sent: &[LinkAction], mode: &str) {
    assert!(
        sent.iter().any(|a| matches!(a,
            LinkAction::SendData { text, .. } if text.contains("\"child_state\"") && text.contains(mode))),
        "a new {mode} goes to the hub: {sent:?}"
    );
}

/// A visit that starts at `from` asks nothing before `wait` and exactly once at it.
fn assert_first_question_after(r: &mut Run, from: u64, wait: u64) {
    r.advance_to(from + wait - 1_000);
    assert_eq!(asks(r), vec![], "not before the wait");
    r.advance_to(from + wait + 1_000);
    assert_eq!(asks(r), vec![(from + wait, 1)]);
}

#[test]
// spec: parent-alerts/silenced-parent-stays-calm
fn a_new_event_while_the_other_parent_is_with_the_child_starts_no_alert() {
    let mut r = silenced();
    r.noise_alert_at(at(5_000));
    r.advance_to(30_000);
    assert_eq!(alerts_started(&r), vec![], "no alert starts");
    assert_eq!(tone_or_channel(&r), 0, "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/silenced-parent-stays-calm
fn a_re_report_while_the_other_parent_is_with_the_child_gives_no_vibration() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    // The running event 1 started with a full alarm that names it.
    from_hub(&mut r, 4_900, full_alarm(4_900));
    from_hub(&mut r, 20_000, other(ChildStateMode::Visit));
    from_hub(&mut r, 50_900, re_report(50_900));
    assert_eq!(vibrations(&r), 0, "{:?}", r.timeline);
}

/// The full alarm that starts event 1 of the baby's numbering.
pub(super) fn full_alarm(ms: u64) -> DataMessage {
    DataMessage::NoiseAlert {
        rms: 0.5,
        t: ms as f64,
        probe: false,
        event: Some(crate::protocol::NoiseEventRef { nonce: 7, seq: 1 }),
        reopen: None,
    }
}

fn re_report(ms: u64) -> DataMessage {
    DataMessage::NoiseAlert {
        rms: 0.5,
        t: ms as f64,
        probe: false,
        event: Some(crate::protocol::NoiseEventRef { nonce: 7, seq: 1 }),
        reopen: Some(true),
    }
}

#[test]
// spec: parent-alerts/full-alarm-does-not-ring-the-silenced-parent
fn a_full_alarm_while_the_other_parent_is_with_the_child_does_not_ring() {
    let mut r = silenced();
    from_hub(&mut r, 5_000, full_alarm(5_000));
    r.advance_to(60_000);
    assert_eq!(tone_or_channel(&r), 0, "{:?}", r.alert_events());
    assert_eq!(r.tones(), vec![]);
}

#[test]
// spec: parent-alerts/quiet-parent-gets-nothing-and-no-breakthrough
fn sustained_crying_does_not_break_through_quiet_while_the_other_parent_is_with_the_child() {
    // Quiet runs 0 to 10 min; the other parent is with the child from 1 s to 5 min.
    let mut r = paused_under_a_visit(300_000);
    r.advance_to(210_000);
    assert_eq!(ended_within(&r, 0, u64::MAX), vec![], "no breakthrough");
    assert_eq!(alerts_started(&r), vec![]);
}

#[test]
// spec: parent-alerts/the-state-suspends-the-other-parent-s-quiet
fn quiet_keeps_its_end_time_under_the_other_parents_state() {
    let mut r = paused_under_a_visit(700_000);
    r.advance_to(610_000);
    assert_eq!(
        ended_within(&r, 0, u64::MAX),
        vec![PauseEndReason::Duration],
        "Quiet ends at its own time, not by breakthrough"
    );
    assert_eq!(alerts_started(&r), vec![], "the state still silences");
}

#[test]
// spec: parent-alerts/the-state-suspends-the-other-parent-s-quiet
fn the_breakthrough_count_starts_fresh_when_the_state_ends() {
    let mut r = paused_under_a_visit(250_000);
    peer_ends(&mut r, 250_000);
    // 45 s of loud time after the end: with the 100 s from before carried over it would break
    // through at once; fresh, it stays short of 60 s.
    loud_seconds(&mut r, 251_000, 295_000);
    r.advance_to(300_000);
    assert_eq!(ended_within(&r, 0, u64::MAX), vec![], "{:?}", r.timeline);
}

#[test]
// spec: parent-alerts/other-parent-claimed
fn a_running_event_alerts_at_once_and_normally_when_the_state_ends() {
    let mut r = event_under_a_visit_that_ends(5_000, 120_000);
    r.advance_to(125_000);
    assert_one_normal_alert_within(
        &r,
        120_000,
        121_000,
        "one normal alert at the end, none before",
    );
    assert_eq!(soft_windows(&r), vec![], "no gentle start after a state");
}

#[test]
// spec: parent-alerts/alerts-on-ends-the-silence-on-one-device
fn alerts_on_ends_the_silence_on_this_device_only() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    from_hub(&mut r, 1_000, other(ChildStateMode::Stay));
    loud_event_under(&mut r, 5_000);
    from_hub(&mut r, 21_000, other(ChildStateMode::Refresh));
    r.input_at(at(30_000), LinkInput::AlertsOn);
    r.advance_to(35_000);
    assert_one_normal_alert_within(&r, 30_000, 31_000, "the running event alerts at once");
    assert!(!peer_cleared(&r), "the other parent's state is unchanged");
}

#[test]
// spec: parent-alerts/alerts-on-during-a-visit
fn alerts_on_during_a_visit_alerts_again_and_a_later_event_alerts_normally() {
    let mut r = silenced();
    loud_event_under(&mut r, 5_000);
    r.input_at(at(30_000), LinkInput::AlertsOn);
    r.advance_to(35_000);
    assert_one_normal_alert_within(&r, 30_000, 31_000, "alerts again");
    // A refresh of the same state does not silence this device again.
    from_hub(&mut r, 40_000, other(ChildStateMode::Refresh));
    assert!(!peer_cleared(&r));
    assert_eq!(soft_windows(&r), vec![]);
}

#[test]
// spec: parent-alerts/no-gentle-start-after-a-child-state
fn no_gentle_start_after_the_other_parents_state_ends() {
    let mut r = event_under_a_visit_that_ends(50_000, 100_000);
    r.advance_to(120_000);
    assert_eq!(soft_windows(&r), vec![]);
    assert_one_normal_alert_within(
        &r,
        100_000,
        u64::MAX,
        "silent until the end, then one normal",
    );
}

#[test]
// spec: parent-alerts/a-child-state-ends-the-own-quiet
fn starting_a_child_state_ends_the_own_quiet_for_good() {
    let mut r = paused_monitor();
    r.input_at(
        at(60_000),
        LinkInput::StartChildState {
            mode: ChildStateMode::Visit,
        },
    );
    r.advance_to(70_000);
    assert_eq!(ended_within(&r, 0, 70_000).len(), 1, "{:?}", r.timeline);
    // It does not come back when the state ends.
    r.input_at(
        at(120_000),
        LinkInput::EndChildState {
            reason: ChildStateReason::Ended,
        },
    );
    r.noise_alert_at(at(130_000));
    r.advance_to(140_000);
    assert_eq!(
        alerts_started(&r).len(),
        1,
        "the own Quiet is gone; an alert starts"
    );
    assert_eq!(soft_windows(&r), vec![], "and no gentle start follows");
}

#[test]
// spec: parent-alerts/with-the-child-while-no-alert-runs
fn the_question_comes_after_30_min_without_an_alert() {
    let mut r = visiting();
    assert_first_question_after(&mut r, 1_000, 30 * MIN);
}

#[test]
// spec: parent-alerts/the-other-parent-goes-to-the-child
fn the_question_comes_after_15_min_when_an_alert_runs() {
    let mut r = Run::after_settings(&[(NOW, NOW)]);
    r.input_at(
        at(100_000),
        LinkInput::StartChildState {
            mode: ChildStateMode::Visit,
        },
    );
    assert_first_question_after(&mut r, 100_000, 15 * MIN);
}

#[test]
// spec: parent-alerts/still-with-the-child-is-confirmed
fn yes_sends_a_new_visit_and_the_next_question_comes_15_min_later() {
    let mut r = visiting();
    let first = 1_000 + 30 * MIN;
    r.advance_to(first + 1_000);
    r.l.trust_for_test();
    r.advance_to(first + 10_000);
    let sent = r.l.handle(first + 10_000, LinkInput::ConfirmChildState);
    assert_sent_new_state(&sent, "\"visit\"");
    r.advance_to(first + 10_000 + 15 * MIN + 1_000);
    assert_eq!(
        asks(&r).last().copied(),
        Some((first + 10_000 + 15 * MIN, 1)),
        "{:?}",
        asks(&r)
    );
    assert_eq!(holder_ends(&r), vec![]);
}

#[test]
// spec: parent-alerts/no-answer-ends-with-the-child
fn no_answer_vibrates_again_after_1_min_and_ends_after_2_min_without_a_gentle_start() {
    let mut r = visiting();
    let q = 1_000 + 30 * MIN;
    assert_unanswered_after(&mut r, q);
    r.noise_alert_at(at(q + 3 * MIN + 1_000));
    r.advance_to(q + 3 * MIN + 10_000);
    assert_eq!(soft_windows(&r), vec![], "no gentle start after any end");
}

#[test]
// spec: parent-alerts/no-longer-with-the-child-ends-the-state
fn no_longer_with_the_child_ends_the_state_without_a_second_vibration() {
    let mut r = visiting();
    let q = 1_000 + 30 * MIN;
    r.advance_to(q + 5_000);
    r.input_at(
        at(q + 10_000),
        LinkInput::EndChildState {
            reason: ChildStateReason::Ended,
        },
    );
    r.advance_to(q + 3 * MIN);
    assert_eq!(holder_ends(&r), vec![(q + 10_000, ChildStateReason::Ended)]);
    assert_eq!(asks(&r), vec![(q, 1)], "no second vibration");
    assert_eq!(soft_windows(&r), vec![]);
}

#[test]
// spec: parent-alerts/the-device-with-the-child-is-lost-failure
fn the_holder_ends_its_state_when_its_own_link_is_down_for_60_s() {
    assert_lost_end_when_the_link_drops(visiting());
}

#[test]
// spec: parent-alerts/connection-lost-while-with-the-child-failure
fn the_connection_alarm_runs_on_while_the_holder_is_with_the_child_and_ends_the_state() {
    let r = lost_holder();
    assert!(reached_level_3(&r), "the connection levels climb as usual");
    assert_eq!(holder_ends(&r).len(), 1, "and the state is over by then");
}

#[test]
// spec: parent-alerts/the-holder-s-own-connection-stays-lost-failure
fn the_holder_stays_lost_after_the_state_ended_and_alerts_are_normal() {
    let mut r = lost_holder();
    assert_eq!(holder_ends(&r).len(), 1);
    r.noise_alert_at(at(210_000));
    assert!(
        matches!(alerts_started(&r).as_slice(), [(_, _, false)]),
        "a normal, not gentle, alert: {:?}",
        alerts_started(&r)
    );
}

#[test]
// spec: parent-alerts/connection-lost-on-the-silenced-device-failure
fn the_silenced_device_never_loses_its_connection_alarm() {
    let mut r = silenced();
    r.connected = false;
    r.advance_to(200_000);
    assert!(reached_level_3(&r), "the connection alarm is not silenced");
    assert!(
        r.timeline.iter().any(|(_, e)| matches!(
            e,
            LinkEvent::OtherChildState {
                reason: Some(ChildStateReason::Lost),
                ..
            }
        )),
        "the lost link ends the state it silenced for"
    );
}

/// The `alert_mode` of every status of level 2 or 3 with its time.
fn alarm_modes(r: &Run) -> Vec<(u64, AlertMode)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| match e {
            LinkEvent::Status { status } if status.level >= 2 => Some((*t, status.alert_mode)),
            _ => None,
        })
        .collect()
}

#[test]
// spec: parent-alerts/connection-lost-while-with-the-child-failure
fn the_holder_gets_screen_and_vibration_at_levels_2_and_3_and_the_others_a_tone() {
    // The alarm level opens at 40 s without life: while the holder still holds its state.
    let mut holder = visiting();
    holder.l.cfg.alarm_after_ms = 40_000;
    holder.advance_to(10_000);
    holder.connected = false;
    holder.advance_to(200_000);
    let end = holder_ends(&holder)[0].0;
    let modes = alarm_modes(&holder);
    assert!(
        modes
            .iter()
            .any(|(t, m)| *t < end && *m == AlertMode::ScreenVibration),
        "screen and vibration while it holds: {modes:?}"
    );
    assert!(
        modes
            .iter()
            .all(|(t, m)| (*t < end) == (*m == AlertMode::ScreenVibration)),
        "a tone again once the state is over: {modes:?} (end {end})"
    );
    let mut other = silenced();
    other.l.cfg.alarm_after_ms = 40_000;
    other.connected = false;
    other.advance_to(200_000);
    let modes = alarm_modes(&other);
    assert!(!modes.is_empty());
    assert!(
        modes.iter().all(|(_, m)| *m == AlertMode::Tone),
        "{modes:?}"
    );
}

/// The holder's own "until" times of its visit, as the core announced them.
fn own_until(r: &Run) -> Vec<(u64, Option<u64>)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| match e {
            LinkEvent::OwnChildStateTime { next_ask_in_ms } => Some((*t, *next_ask_in_ms)),
            _ => None,
        })
        .collect()
}

#[test]
// spec: parent-alerts/with-the-child-while-no-alert-runs
fn the_holder_is_told_the_time_to_its_next_question_at_the_start_and_after_a_yes() {
    let mut r = visiting();
    assert_eq!(own_until(&r), vec![(1_000, Some(30 * MIN))]);
    let first = 1_000 + 30 * MIN;
    r.advance_to(first + 1_000);
    r.l.trust_for_test();
    r.advance_to(first + 10_000);
    let out = r.l.handle(first + 10_000, LinkInput::ConfirmChildState);
    let told: Vec<_> = events(out)
        .into_iter()
        .filter(|e| matches!(e, LinkEvent::OwnChildStateTime { .. }))
        .collect();
    assert_eq!(
        told,
        vec![LinkEvent::OwnChildStateTime {
            next_ask_in_ms: Some(15 * MIN)
        }]
    );
}

#[test]
// spec: parent-alerts/staying-from-the-state-card
fn a_stay_names_no_time_to_a_next_question() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(
        at(1_000),
        LinkInput::StartChildState {
            mode: ChildStateMode::Stay,
        },
    );
    assert_eq!(own_until(&r), vec![(1_000, None)]);
}
