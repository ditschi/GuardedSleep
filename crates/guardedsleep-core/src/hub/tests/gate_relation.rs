//! Each parent's status names the other connected parent's gate as a relation to its own, never
//! as values (`parent-adjusts-sensitivity` D8, slice 8): the wire field `other_parent_gate` is
//! `more_sensitive`, `same` or `less_sensitive`, left out for a single parent.

use super::super::test_support::*;
use super::super::*;
use super::remote_gate::{parent_sets, status_text, trusted_hub};

fn relation(actions: &[HubAction], to: u8) -> Option<String> {
    let status = status_text(actions, id(to))?;
    let rest = status.split("\"other_parent_gate\":\"").nth(1)?;
    rest.split('"').next().map(str::to_owned)
}

/// Dad (link 1) asks for `values` while Mum (link 0) keeps the default 0.0100 and 5 s; what each of
/// them is told of the other.
fn dad_asks(values: (f64, u64)) -> (Option<String>, Option<String>) {
    let mut hub = trusted_hub();
    let out = parent_sets(&mut hub, id(1), 2_000, values);
    (relation(&out, 0), relation(&out, 1))
}

fn told(mum: &str, dad: &str) -> (Option<String>, Option<String>) {
    (Some(mum.to_owned()), Some(dad.to_owned()))
}

// spec: audio-monitoring/other-parent-is-less-sensitive
#[test]
fn a_calmer_other_parent_is_less_sensitive_and_the_other_way_round() {
    // Mum sees Dad as less sensitive, Dad sees Mum as more sensitive.
    assert_eq!(
        dad_asks((0.0316, 5_000)),
        told("less_sensitive", "more_sensitive")
    );
}

// spec: audio-monitoring/other-parent-is-less-sensitive
#[test]
fn a_longer_hold_alone_makes_the_other_parent_less_sensitive() {
    assert_eq!(
        dad_asks((0.01, 10_000)),
        told("less_sensitive", "more_sensitive")
    );
}

// spec: audio-monitoring/other-parent-is-less-sensitive
#[test]
fn equal_gates_are_the_same_and_it_is_refreshed_when_either_gate_changes() {
    let mut hub = trusted_hub();
    let first = tick(&mut hub, 1_500);
    // Both gates start equal: the first status after the hub knows both says so.
    let started = [relation(&first, 0), relation(&first, 1)];
    assert!(
        started
            .iter()
            .all(|r| r.as_deref().is_none_or(|r| r == "same")),
        "{started:?}"
    );
    parent_sets(&mut hub, id(1), 2_000, (0.0316, 5_000));
    // Mum's own change catches up with Dad's: the relation is refreshed for both of them.
    let out = parent_sets(&mut hub, id(0), 3_000, (0.0316, 5_000));
    assert_eq!(relation(&out, 0).as_deref(), Some("same"));
    assert_eq!(relation(&out, 1).as_deref(), Some("same"));
}

// spec: audio-monitoring/other-parent-is-less-sensitive
#[test]
fn the_baby_default_refreshes_the_relation_too() {
    let mut hub = trusted_hub();
    parent_sets(&mut hub, id(1), 2_000, (0.0316, 5_000));
    // Mum has no own values: the baby's Local change moves her gate and so the relation.
    let out = hub.handle(
        3_000,
        HubInput::Shared {
            input: crate::link::LinkInput::SetNoiseGate {
                threshold: 0.05,
                hold_ms: 5_000,
                window_ms: None,
            },
        },
    );
    assert_eq!(relation(&out, 0).as_deref(), Some("more_sensitive"));
    assert_eq!(relation(&out, 1).as_deref(), Some("less_sensitive"));
}

// spec: audio-monitoring/single-parent-shows-no-relation
#[test]
fn a_hub_of_one_parent_shows_no_relation() {
    let mut hub = started_hub(1);
    pin(&mut hub, id(0));
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    let out = parent_sets(&mut hub, id(0), 2_000, (0.0316, 10_000));
    assert!(
        status_text(&out, id(0)).is_some(),
        "the parent still gets its status"
    );
    assert_eq!(relation(&out, 0), None);
}

// spec: audio-monitoring/single-parent-shows-no-relation
#[test]
fn a_parent_who_is_away_shows_no_relation() {
    let mut hub = trusted_hub();
    lose(&mut hub, id(1));
    let out = parent_sets(&mut hub, id(0), 2_000, (0.0316, 10_000));
    assert_eq!(relation(&out, 0), None);
}

// spec: audio-monitoring/other-parent-is-less-sensitive
#[test]
fn a_higher_threshold_with_a_shorter_hold_is_still_less_sensitive() {
    // The threshold decides whether a sound counts at all; the hold only breaks a tie.
    assert_eq!(
        dad_asks((0.0316, 2_000)),
        told("less_sensitive", "more_sensitive")
    );
}

// spec: audio-monitoring/reset-all-parents
#[test]
fn after_reset_all_parents_both_parents_see_the_same() {
    let mut hub = trusted_hub();
    parent_sets(&mut hub, id(0), 2_000, (0.0316, 10_000));
    parent_sets(&mut hub, id(1), 2_500, (0.005, 2_000));
    let out = hub.handle(3_000, HubInput::ResetAllParents);
    assert_eq!(relation(&out, 0).as_deref(), Some("same"));
    assert_eq!(relation(&out, 1).as_deref(), Some("same"));
}
