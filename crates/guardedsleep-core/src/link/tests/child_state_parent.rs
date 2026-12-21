//! The parent core's side of the child state (`one-quiet-rule` D5): the holder's start, refresh
//! every 20 s, end and resend after a link-up, and the other parent's state with its 90 s
//! silence. Time is the fake clock the tests hand in.
// aihealth: disable=primitive_obsession -- the helpers take a clock reading in ms, like the fake-clock tests they serve

use super::common::*;
use crate::link::*;
use crate::protocol::{ChildStateMode, ChildStateReason, DataMessage, Role};

pub(super) fn connected_parent() -> Link {
    let mut l = started(Role::Parent).0;
    l.trust_for_test();
    l
}

/// The `child_state` texts among the sent data.
pub(super) fn sent(actions: &[LinkAction]) -> Vec<String> {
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

/// The parent's timers at `ms`. The test link has no real attempt behind it, so the whole run
/// would reach a connection loss; the child state timers are driven directly instead.
pub(super) fn tick(l: &mut Link, ms: u64) -> Vec<LinkAction> {
    let mut out = Vec::new();
    clocked(l, at(ms)).child_state_housekeeping(&mut out);
    out
}

fn start(l: &mut Link, ms: u64, mode: ChildStateMode) -> Vec<LinkAction> {
    l.handle(ms, LinkInput::StartChildState { mode })
}

fn from_hub(l: &mut Link, ms: u64, msg: DataMessage) -> Vec<LinkAction> {
    let mut out = Vec::new();
    clocked(l, at(ms)).on_peer_message(msg, &mut out);
    out
}

fn other(id: u64, mode: ChildStateMode) -> DataMessage {
    DataMessage::ChildStateOther {
        id,
        mode,
        lease_ms: 90_000,
        reason: None,
        ask_in_ms: None,
        name: "Anna".to_owned(),
    }
}

fn other_states(actions: Vec<LinkAction>) -> Vec<(ChildStateMode, Option<ChildStateReason>)> {
    events(actions)
        .into_iter()
        .filter_map(|e| match e {
            LinkEvent::OtherChildState { mode, reason, .. } => Some((mode, reason)),
            _ => None,
        })
        .collect()
}

#[test]
// spec: link-supervision/the-hub-adds-the-holder-s-name
fn a_start_sends_the_state_with_a_90_s_lease_and_a_refresh_follows_every_20_s() {
    let mut l = connected_parent();
    let out = start(&mut l, 1_000, ChildStateMode::Visit);
    let first = sent(&out);
    assert_eq!(first.len(), 1, "{first:?}");
    assert!(
        first[0].contains("\"visit\"") && first[0].contains("90000"),
        "{first:?}"
    );
    assert!(
        sent(&tick(&mut l, 20_900)).is_empty(),
        "19.9 s: no refresh yet"
    );
    let all = tick(&mut l, 21_000);
    let refresh = sent(&all);
    assert!(
        refresh.len() == 1 && refresh[0].contains("\"refresh\""),
        "{refresh:?}"
    );
    assert!(sent(&tick(&mut l, 40_900)).is_empty());
    assert_eq!(sent(&tick(&mut l, 41_000)).len(), 1, "and again 20 s later");
}

#[test]
// spec: link-supervision/stopping-the-monitoring-while-staying-failure
fn stopping_the_monitoring_while_staying_ends_the_state_with_stopped_and_no_refresh_follows() {
    let mut l = connected_parent();
    start(&mut l, 1_000, ChildStateMode::Stay);
    let out = l.handle(
        5_000,
        LinkInput::EndChildState {
            reason: ChildStateReason::Stopped,
        },
    );
    let end = sent(&out);
    assert!(
        end.len() == 1 && end[0].contains("\"end\"") && end[0].contains("\"stopped\""),
        "{end:?}"
    );
    assert!(
        sent(&tick(&mut l, 30_000)).is_empty(),
        "nothing is held any more"
    );
}

#[test]
// spec: link-supervision/active-ending
fn an_ended_state_sends_end_with_ended_and_a_hub_only_reason_is_never_sent() {
    let mut l = connected_parent();
    start(&mut l, 1_000, ChildStateMode::Visit);
    let lost = l.handle(
        2_000,
        LinkInput::EndChildState {
            reason: ChildStateReason::Lost,
        },
    );
    assert!(sent(&lost).is_empty(), "a parent cannot say lost");
    let end = sent(&l.handle(
        3_000,
        LinkInput::EndChildState {
            reason: ChildStateReason::Ended,
        },
    ));
    assert!(end.len() == 1 && end[0].contains("\"ended\""), "{end:?}");
}

#[test]
// spec: link-supervision/the-hub-restarts-failure
fn a_link_up_sends_the_held_state_again() {
    let mut l = connected_parent();
    start(&mut l, 1_000, ChildStateMode::Stay);
    let again = sent(&l.trust_for_test());
    assert!(
        again.len() == 1 && again[0].contains("\"stay\""),
        "{again:?}"
    );
}

#[test]
// spec: link-supervision/an-app-restart-restores-no-child-state-failure
fn a_core_that_starts_afresh_holds_and_sends_no_child_state() {
    let mut l = connected_parent();
    assert!(sent(&l.trust_for_test()).is_empty());
    assert!(sent(&tick(&mut l, 60_000)).is_empty());
}

#[test]
// spec: link-supervision/the-hub-adds-the-holder-s-name
fn the_other_parents_state_is_answered_with_seen_and_reported_once() {
    let mut l = connected_parent();
    let out = from_hub(&mut l, 1_000, other(4, ChildStateMode::Visit));
    let seen: Vec<_> = out
        .iter()
        .filter(
            |a| matches!(a, LinkAction::SendData { text, .. } if text.contains("child_state_seen")),
        )
        .collect();
    assert_eq!(seen.len(), 1);
    assert_eq!(other_states(out), vec![(ChildStateMode::Visit, None)]);
    let repeat = from_hub(&mut l, 2_000, other(4, ChildStateMode::Visit));
    assert!(other_states(repeat).is_empty(), "no change, no event");
}

#[test]
// spec: link-supervision/relayed-refreshes-stop-failure
fn the_other_parents_state_ends_as_lost_after_90_s_without_a_word_from_the_hub() {
    let mut l = connected_parent();
    from_hub(&mut l, 1_000, other(4, ChildStateMode::Stay));
    from_hub(&mut l, 50_000, other(4, ChildStateMode::Refresh));
    assert!(
        other_states(tick(&mut l, 139_900)).is_empty(),
        "89.9 s after the refresh"
    );
    assert_eq!(
        other_states(tick(&mut l, 140_000)),
        vec![(ChildStateMode::None, Some(ChildStateReason::Lost))]
    );
    assert!(
        other_states(tick(&mut l, 150_000)).is_empty(),
        "reported once"
    );
}

#[test]
// spec: link-supervision/relayed-refreshes-stop-failure
fn an_end_from_the_hub_clears_the_other_parents_state() {
    let mut l = connected_parent();
    from_hub(&mut l, 1_000, other(4, ChildStateMode::Visit));
    let end = from_hub(&mut l, 2_000, other(4, ChildStateMode::None));
    assert_eq!(other_states(end), vec![(ChildStateMode::None, None)]);
}

#[test]
// spec: link-supervision/the-other-parent-reads-the-time-of-the-next-question
fn the_holder_names_the_time_to_its_next_question_on_a_visit_and_never_on_a_stay() {
    let mut l = connected_parent();
    let first = sent(&start(&mut l, 1_000, ChildStateMode::Visit));
    assert!(first[0].contains("\"ask_in_ms\":1800000"), "{first:?}");
    let refresh = sent(&tick(&mut l, 21_000));
    assert!(refresh[0].contains("\"ask_in_ms\":1780000"), "{refresh:?}");
    let mut l = connected_parent();
    let stay = sent(&start(&mut l, 1_000, ChildStateMode::Stay));
    assert!(!stay[0].contains("ask_in_ms"), "{stay:?}");
    assert!(!sent(&tick(&mut l, 21_000))[0].contains("ask_in_ms"));
}

#[test]
// spec: link-supervision/the-other-parent-reads-the-time-of-the-next-question
fn the_other_parents_event_carries_the_time_left_and_speaks_again_only_when_it_moves() {
    let until = |actions: Vec<LinkAction>| -> Vec<Option<u64>> {
        events(actions)
            .into_iter()
            .filter_map(|e| match e {
                LinkEvent::OtherChildState { until_in_ms, .. } => Some(until_in_ms),
                _ => None,
            })
            .collect()
    };
    let msg = |id: u64, mode: ChildStateMode, ask: Option<u64>| DataMessage::ChildStateOther {
        id,
        mode,
        lease_ms: 90_000,
        reason: None,
        ask_in_ms: ask,
        name: "Anna".to_owned(),
    };
    let mut l = connected_parent();
    let first = from_hub(&mut l, 1_000, msg(1, ChildStateMode::Visit, Some(600_000)));
    assert_eq!(until(first), vec![Some(600_000)]);
    // 20 s later the holder says 580 s: the same moment, no new event.
    let same = from_hub(
        &mut l,
        21_000,
        msg(1, ChildStateMode::Refresh, Some(580_000)),
    );
    assert!(until(same).is_empty());
    // A repeat that moved the question by 15 min is told.
    let moved = from_hub(&mut l, 41_000, msg(1, ChildStateMode::Visit, Some(900_000)));
    assert_eq!(until(moved), vec![Some(900_000)]);
    let mut l = connected_parent();
    let none = from_hub(&mut l, 1_000, msg(2, ChildStateMode::Stay, None));
    assert_eq!(until(none), vec![None]);
}
