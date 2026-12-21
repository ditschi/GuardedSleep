// aihealth: disable=primitive_obsession -- the helpers take clock readings in ms and plain event numbers, like the fake-clock tests they serve
//! The edges of the child state in the parent core (`one-quiet-rule`): the time limits to the
//! millisecond, what a repeat of the other parent's state tells, and what a start or an end does
//! to a running alert or Quiet. Guards against changes of a limit or a condition.

use super::alert_sequence::{NOW, Run};
use super::child_state_visit::{
    MIN, from_hub, holder_ends, other, peer_ends, peer_holds, tone_or_channel, vibrations,
};
use super::common::*;
use super::pause::alerts_started;
use super::pause_end::{ended_within, paused_monitor};
use crate::link::*;
use crate::protocol::{ChildStateMode, ChildStateReason, DataMessage, Role};

fn connected_parent() -> Link {
    let mut l = started(Role::Parent).0;
    l.trust_for_test();
    l
}

fn sent(actions: &[LinkAction]) -> Vec<String> {
    actions
        .iter()
        .filter_map(|a| match a {
            LinkAction::SendData { text, .. } if text.contains("\"child_state\"") => {
                Some(text.clone())
            }
            _ => None,
        })
        .collect()
}

fn tick(l: &mut Link, ms: u64) -> Vec<LinkAction> {
    let mut out = Vec::new();
    clocked(l, at(ms)).child_state_housekeeping(&mut out);
    out
}

fn relayed(id: u64, mode: ChildStateMode, name: &str, ask: Option<u64>) -> DataMessage {
    DataMessage::ChildStateOther {
        id,
        mode,
        lease_ms: 90_000,
        reason: None,
        ask_in_ms: ask,
        name: name.to_owned(),
    }
}

fn hub_says(l: &mut Link, ms: u64, msg: DataMessage) -> Vec<LinkAction> {
    let mut out = Vec::new();
    clocked(l, at(ms)).on_peer_message(msg, &mut out);
    out
}

/// The `(mode, until_in_ms)` of every report of the other parent's state in `actions`.
fn reports(actions: Vec<LinkAction>) -> Vec<(ChildStateMode, Option<u64>)> {
    events(actions)
        .into_iter()
        .filter_map(|e| match e {
            LinkEvent::OtherChildState {
                mode, until_in_ms, ..
            } => Some((mode, until_in_ms)),
            _ => None,
        })
        .collect()
}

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

/// `(time, ask_loud_child)` of every status the platform saw.
fn ask_flags(r: &Run) -> Vec<(u64, bool)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| match e {
            LinkEvent::Status { status } => Some((*t, status.ask_loud_child)),
            _ => None,
        })
        .collect()
}

fn loud_seconds(r: &mut Run, from: u64, to: u64) {
    for t in (from..=to).step_by(1_000) {
        r.noise_alert_at(at(t));
    }
}

#[test]
fn the_loud_child_question_stays_on_the_status_for_45_s_after_the_last_ask() {
    let mut r = staying();
    r.advance_to(150_000);
    from_hub(&mut r, 150_000, loud_child_ask());
    r.advance_to(200_000);
    let flags = ask_flags(&r);
    assert!(
        flags
            .iter()
            .any(|(t, f)| *f && (150_000..151_000).contains(t)),
        "shown at once: {flags:?}"
    );
    assert!(
        flags
            .iter()
            .filter(|(t, _)| (150_500..195_000).contains(t))
            .all(|(_, f)| *f),
        "still shown before 45 s: {flags:?}"
    );
    assert!(
        flags
            .iter()
            .any(|(t, f)| !*f && (195_000..196_000).contains(t)),
        "gone after 45 s: {flags:?}"
    );
}

#[test]
fn a_series_of_loud_child_questions_without_a_tap_ends_the_state_after_3_min() {
    let mut r = staying();
    for t in (150_000..=330_000).step_by(30_000) {
        if t == 330_000 {
            r.advance_to(329_000);
            assert_eq!(holder_ends(&r), vec![], "not before 3 min");
        }
        from_hub(&mut r, t, loud_child_ask());
    }
    r.advance_to(332_000);
    let ends = holder_ends(&r);
    assert!(
        matches!(ends.as_slice(), [(t, ChildStateReason::Unconfirmed)] if (330_000..=331_000).contains(t)),
        "{ends:?}"
    );
}

#[test]
fn an_unanswered_question_tells_the_hub_that_the_state_ended() {
    let mut l = connected_parent();
    l.handle(
        1_000,
        LinkInput::StartChildState {
            mode: ChildStateMode::Visit,
        },
    );
    let q = 1_000 + 30 * MIN;
    tick(&mut l, q);
    let end = sent(&tick(&mut l, q + 2 * MIN));
    assert!(
        end.len() == 1 && end[0].contains("\"end\"") && end[0].contains("\"unanswered\""),
        "{end:?}"
    );
}

#[test]
fn a_start_with_no_trusted_link_reports_that_nobody_was_told() {
    let mut l = started(Role::Parent).0;
    let out = l.handle(
        1_000,
        LinkInput::StartChildState {
            mode: ChildStateMode::Visit,
        },
    );
    assert!(
        events(out).iter().any(|e| matches!(
            e,
            LinkEvent::ChildStateResult {
                delivered: false,
                ..
            }
        )),
        "an untrusted link delivers nothing"
    );
    let mut l = connected_parent();
    let out = l.handle(
        1_000,
        LinkInput::StartChildState {
            mode: ChildStateMode::Visit,
        },
    );
    assert!(
        !events(out)
            .iter()
            .any(|e| matches!(e, LinkEvent::ChildStateResult { .. })),
        "a delivered start is answered by the hub, not by the core"
    );
}

#[test]
fn the_own_link_lost_clears_the_other_parents_state_as_lost() {
    let mut l = connected_parent();
    hub_says(
        &mut l,
        1_000,
        relayed(4, ChildStateMode::Visit, "Anna", None),
    );
    assert!(l.silenced_by_peer());
    let mut out = Vec::new();
    clocked(&mut l, at(2_000)).on_verified_attempt_lost(1_500, &mut out);
    assert_eq!(reports(out), vec![(ChildStateMode::None, None)]);
    assert!(!l.silenced_by_peer());
}

#[test]
fn a_repeat_is_told_when_the_mode_the_name_or_the_time_changed_and_not_when_nothing_did() {
    let mut l = connected_parent();
    let first = hub_says(
        &mut l,
        1_000,
        relayed(4, ChildStateMode::Visit, "Anna", None),
    );
    assert_eq!(reports(first).len(), 1);
    let same = hub_says(
        &mut l,
        2_000,
        relayed(4, ChildStateMode::Visit, "Anna", None),
    );
    assert_eq!(reports(same), vec![], "nothing changed");
    let mode = hub_says(
        &mut l,
        3_000,
        relayed(4, ChildStateMode::Stay, "Anna", None),
    );
    assert_eq!(reports(mode).len(), 1, "only the mode changed");
    let name = hub_says(&mut l, 4_000, relayed(4, ChildStateMode::Stay, "Ben", None));
    assert_eq!(reports(name).len(), 1, "only the name changed");
}

#[test]
fn a_time_that_drifts_by_5_s_is_the_same_and_by_more_than_5_s_is_told() {
    let drift = |ask: u64| {
        let mut l = connected_parent();
        hub_says(
            &mut l,
            1_000,
            relayed(1, ChildStateMode::Visit, "Anna", Some(600_000)),
        );
        // The first time is 601_000; this one is 21_000 + ask.
        reports(hub_says(
            &mut l,
            21_000,
            relayed(1, ChildStateMode::Refresh, "Anna", Some(ask)),
        ))
    };
    assert_eq!(drift(575_000), vec![], "5000 ms apart is the same time");
    assert_eq!(drift(574_999).len(), 1, "5001 ms apart is told");
    assert_eq!(drift(585_000), vec![], "5000 ms apart the other way");
    assert_eq!(drift(585_001).len(), 1);
}

#[test]
fn alerts_on_is_kept_by_a_repeat_of_the_same_state_and_lost_with_a_new_one() {
    let mut l = connected_parent();
    hub_says(
        &mut l,
        1_000,
        relayed(4, ChildStateMode::Visit, "Anna", None),
    );
    hub_says(
        &mut l,
        2_000,
        relayed(4, ChildStateMode::Visit, "Anna", None),
    );
    assert!(
        l.silenced_by_peer(),
        "a repeat does not release the silence"
    );
    l.handle(3_000, LinkInput::AlertsOn);
    assert!(!l.silenced_by_peer());
    hub_says(
        &mut l,
        4_000,
        relayed(4, ChildStateMode::Visit, "Anna", None),
    );
    assert!(!l.silenced_by_peer(), "a repeat keeps Alerts on");
    hub_says(
        &mut l,
        5_000,
        relayed(5, ChildStateMode::Visit, "Anna", None),
    );
    assert!(l.silenced_by_peer(), "a new state silences again");
}

#[test]
fn a_state_that_starts_while_an_alert_runs_stops_it_and_a_repeat_after_alerts_on_does_not() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.loud_until = u64::MAX;
    r.noise_alert_at(at(5_000));
    r.advance_to(30_000);
    assert!(tone_or_channel(&r) > 0, "the alert runs: {:?}", r.timeline);
    from_hub(&mut r, 31_000, other(ChildStateMode::Visit));
    r.advance_to(32_000);
    let (tones, shakes) = (tone_or_channel(&r), vibrations(&r));
    r.advance_to(80_000);
    assert_eq!(
        (tone_or_channel(&r), vibrations(&r)),
        (tones, shakes),
        "silent under the state"
    );
    r.input_at(at(85_000), LinkInput::AlertsOn);
    r.advance_to(88_000);
    from_hub(&mut r, 90_000, other(ChildStateMode::Visit));
    r.advance_to(100_000);
    let after_repeat = tone_or_channel(&r);
    r.advance_to(118_000);
    assert!(
        tone_or_channel(&r) > after_repeat,
        "the alert goes on after a repeat of the state it was released from"
    );
}

#[test]
fn a_reacted_event_is_not_alerted_again_when_the_other_parents_state_ends() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.loud_until = u64::MAX;
    r.noise_alert_at(at(5_000));
    r.input_at(at(10_000), LinkInput::AcknowledgeNoise);
    peer_holds(&mut r, 20_000, 60_000, ChildStateMode::Visit);
    peer_ends(&mut r, 60_000);
    r.advance_to(90_000);
    assert_eq!(alerts_started(&r).len(), 1, "{:?}", alerts_started(&r));
}

#[test]
fn the_other_parents_state_ending_resets_the_count_of_a_running_quiet() {
    let loud_before = |r: &mut Run| {
        loud_seconds(r, 10_000, 40_000);
        peer_holds(r, 41_000, 100_000, ChildStateMode::Visit);
        peer_ends(r, 100_000);
        loud_seconds(r, 101_000, 140_000);
        r.advance_to(150_000);
    };
    let mut r = paused_monitor();
    loud_before(&mut r);
    assert_eq!(ended_within(&r, 0, u64::MAX), vec![], "{:?}", r.timeline);
}

#[test]
fn a_listen_that_ran_out_during_the_outage_ends_and_one_with_time_left_resumes() {
    let resume = |until: u64| {
        let mut l = connected_parent();
        l.watch.listen_intent = true;
        l.watch.listen_until = Some(until);
        let mut out = Vec::new();
        clocked(&mut l, at(5_000)).parent_trusted(&mut out);
        out.iter().any(
            |a| matches!(a, LinkAction::SendData { text, .. } if text.contains("\"listen\"") && text.contains("true")),
        )
    };
    assert!(resume(5_001), "1 ms left resumes");
    assert!(!resume(5_000), "no time left does not");
}

#[test]
fn the_status_names_a_screen_only_alert_mode_and_leaves_the_tone_out() {
    let mut s = LinkStatus::plain(LinkState::Stopped, None, None);
    let text = serde_json::to_string(&s).expect("a status serialises");
    assert!(!text.contains("alert_mode"), "{text}");
    s.alert_mode = AlertMode::ScreenVibration;
    let text = serde_json::to_string(&s).expect("a status serialises");
    assert!(text.contains("alert_mode"), "{text}");
}
