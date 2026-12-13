//! Each parent's status names the other connected parent's gate as a relation to its own, never
//! as values (`parent-adjusts-sensitivity` D8, slice 8): the wire field `other_parent_gate` is
//! `more_sensitive`, `same` or `less_sensitive`, left out for a single parent.

use super::super::test_support::*;
use super::super::*;
use super::remote_gate::{deliver, status_text, trusted_hub};

/// Parent `link` asks for these values at `now`; the actions the hub answers with.
fn parent_sets(
    hub: &mut BabyHub,
    link: u8,
    now: u64,
    threshold: f64,
    hold_ms: u64,
) -> Vec<HubAction> {
    let text =
        format!(r#"{{"type":"set_noise_gate","v":3,"threshold":{threshold},"hold_ms":{hold_ms}}}"#);
    deliver(hub, id(link), now, &text)
}

fn relation(actions: &[HubAction], to: u8) -> Option<String> {
    let status = status_text(actions, id(to))?;
    let rest = status.split("\"other_parent_gate\":\"").nth(1)?;
    rest.split('"').next().map(str::to_owned)
}

// spec: audio-monitoring/other-parent-is-less-sensitive
#[test]
fn a_calmer_other_parent_is_less_sensitive_and_the_other_way_round() {
    let mut hub = trusted_hub();
    // Dad (link 1) asks for a calmer threshold than Mum's (link 0, still 0.0100).
    let out = parent_sets(&mut hub, 1, 2_000, 0.0316, 5_000);
    assert_eq!(
        relation(&out, 0).as_deref(),
        Some("less_sensitive"),
        "Mum sees Dad"
    );
    assert_eq!(
        relation(&out, 1).as_deref(),
        Some("more_sensitive"),
        "Dad sees Mum"
    );
}

// spec: audio-monitoring/other-parent-is-less-sensitive
#[test]
fn a_longer_hold_alone_makes_the_other_parent_less_sensitive() {
    let mut hub = trusted_hub();
    let out = parent_sets(&mut hub, 1, 2_000, 0.01, 10_000);
    assert_eq!(relation(&out, 0).as_deref(), Some("less_sensitive"));
    assert_eq!(relation(&out, 1).as_deref(), Some("more_sensitive"));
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
    parent_sets(&mut hub, 1, 2_000, 0.0316, 5_000);
    // Mum's own change catches up with Dad's: the relation is refreshed for both of them.
    let out = parent_sets(&mut hub, 0, 3_000, 0.0316, 5_000);
    assert_eq!(relation(&out, 0).as_deref(), Some("same"));
    assert_eq!(relation(&out, 1).as_deref(), Some("same"));
}

// spec: audio-monitoring/other-parent-is-less-sensitive
#[test]
fn the_baby_default_refreshes_the_relation_too() {
    let mut hub = trusted_hub();
    parent_sets(&mut hub, 1, 2_000, 0.0316, 5_000);
    // Mum has no own values: the baby's Local change moves her gate and so the relation.
    let out = hub.handle(
        3_000,
        HubInput::Shared {
            input: crate::link::LinkInput::SetNoiseGate {
                threshold: 0.05,
                hold_ms: 5_000,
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
    let out = parent_sets(&mut hub, 0, 2_000, 0.0316, 10_000);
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
    let out = parent_sets(&mut hub, 0, 2_000, 0.0316, 10_000);
    assert_eq!(relation(&out, 0), None);
}

// spec: audio-monitoring/other-parent-is-less-sensitive
#[test]
fn a_higher_threshold_with_a_shorter_hold_is_still_less_sensitive() {
    let mut hub = trusted_hub();
    // The threshold decides whether a sound counts at all; the hold only breaks a tie.
    let out = parent_sets(&mut hub, 1, 2_000, 0.0316, 2_000);
    assert_eq!(relation(&out, 0).as_deref(), Some("less_sensitive"));
    assert_eq!(relation(&out, 1).as_deref(), Some("more_sensitive"));
}
