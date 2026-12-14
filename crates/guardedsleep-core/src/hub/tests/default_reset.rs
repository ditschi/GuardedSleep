//! The baby's default, "Reset all parents" and a new pairing's start
//! (`parent-adjusts-sensitivity` D9, slice 8): a parent's own request marks its link as having its
//! own values; the baby's `Local` change reaches only the links without them.

use super::super::test_support::*;
use super::super::*;
use super::invite::{DADS_PHONE, ask, hub_of, join, open};
use super::remote_gate::{params, parent_sets, status_text, trusted_hub};
use crate::link::LinkInput;
use crate::protocol::DataMessage;

/// The baby's own settings (the slider and the hold choice) change at `now`.
fn baby_sets_default(hub: &mut BabyHub, now: u64, (threshold, hold_ms): (f64, u64)) {
    hub.handle(
        now,
        HubInput::Shared {
            input: LinkInput::SetNoiseGate {
                threshold,
                hold_ms,
                window_ms: None,
            },
        },
    );
}

/// A hub in which Mum (link 0) asked for a calmer gate of her own at 2 s.
fn mum_has_own_values() -> BabyHub {
    let mut hub = trusted_hub();
    parent_sets(&mut hub, id(0), 2_000, (0.0316, 10_000));
    hub
}

// spec: audio-monitoring/baby-default-reaches-parents-without-their-own-setting
#[test]
fn the_baby_default_reaches_only_links_without_their_own_values() {
    let mut hub = mum_has_own_values();
    baby_sets_default(&mut hub, 3_000, (0.02, 8_000));
    assert_eq!(params(&hub, 0), (0.0316, 10_000), "A keeps its own values");
    assert_eq!(params(&hub, 1), (0.02, 8_000), "B follows the new default");
}

// spec: audio-monitoring/baby-default-reaches-parents-without-their-own-setting
#[test]
fn a_default_change_with_no_own_values_reaches_every_link() {
    let mut hub = trusted_hub();
    baby_sets_default(&mut hub, 3_000, (0.02, 8_000));
    assert_eq!(params(&hub, 0), (0.02, 8_000));
    assert_eq!(params(&hub, 1), (0.02, 8_000));
}

// spec: audio-monitoring/newly-paired-parent-gets-the-default
#[test]
fn a_newly_paired_parent_starts_with_the_current_default() {
    let mut hub = hub_of(1);
    // The default moves after the invite's config was made (it carries the factory values).
    baby_sets_default(&mut hub, 1_500, (0.02, 8_000));
    open(&mut hub, 2_000);
    join(&mut hub, DADS_PHONE);
    tick(&mut hub, 3_000);
    ask(&mut hub, DataMessage::InviteConfirm { accept: true }, 4_000);
    assert!(hub.holds_link(id(1)));
    assert_eq!(params(&hub, 1), (0.02, 8_000));
    // The link's own gate (what its status reports) took the default too, not the factory values.
    let own = hub.link(id(1)).expect("the new link").gate_params();
    assert_eq!((own.threshold, own.hold.as_millis()), (0.02, 8_000));
}

// spec: audio-monitoring/newly-paired-parent-gets-the-default
#[test]
fn a_newly_paired_parent_does_not_take_another_parents_own_values() {
    let mut hub = hub_of(1);
    parent_sets(&mut hub, id(0), 1_500, (0.0316, 10_000));
    open(&mut hub, 2_000);
    join(&mut hub, DADS_PHONE);
    tick(&mut hub, 3_000);
    ask(&mut hub, DataMessage::InviteConfirm { accept: true }, 4_000);
    let (threshold, hold_ms) = params(&hub, 1);
    assert_ne!((threshold, hold_ms), (0.0316, 10_000));
}

// spec: audio-monitoring/reset-all-parents
#[test]
fn reset_all_parents_returns_every_link_to_the_default() {
    let mut hub = mum_has_own_values();
    parent_sets(&mut hub, id(1), 2_500, (0.005, 2_000));
    hub.handle(3_000, HubInput::ResetAllParents);
    assert_eq!(params(&hub, 0), (0.01, 5_000));
}

// spec: audio-monitoring/reset-all-parents
#[test]
fn after_the_reset_the_default_reaches_every_link_again() {
    let mut hub = mum_has_own_values();
    hub.handle(3_000, HubInput::ResetAllParents);
    baby_sets_default(&mut hub, 4_000, (0.02, 8_000));
    assert_eq!(params(&hub, 0), (0.02, 8_000), "the own values are gone");
    assert_eq!(params(&hub, 1), (0.02, 8_000));
}

// spec: audio-monitoring/baby-default-reaches-parents-without-their-own-setting
#[test]
fn a_default_change_after_a_forgotten_parent_reaches_the_rest_and_the_flags_stay_in_step() {
    let mut hub = trusted_hub();
    hub.handle(2_000, HubInput::ForgetLink { link: id(1) });
    baby_sets_default(&mut hub, 3_000, (0.02, 8_000));
    assert_eq!(params(&hub, 0), (0.02, 8_000));
    assert_eq!(hub.own_gate.len(), hub.links.len());
    assert_eq!(hub.other_gate.len(), hub.links.len());
}

// spec: audio-monitoring/reset-all-parents
#[test]
fn reset_all_parents_with_only_the_own_values_link_connected() {
    let mut hub = mum_has_own_values();
    lose(&mut hub, id(1));
    hub.handle(3_000, HubInput::ResetAllParents);
    assert_eq!(params(&hub, 0), (0.01, 5_000));
}

/// The platform's restore after a start: the stored own values for link 0.
fn restore_own_gate(hub: &mut BabyHub, threshold: f64) -> Vec<HubAction> {
    hub.handle(
        2_000,
        HubInput::Link {
            link: id(0),
            input: LinkInput::RestoreOwnGate {
                threshold,
                hold_ms: 10_000,
                window_ms: 30_000,
            },
        },
    )
}

// spec: audio-monitoring/values-survive-a-restart
#[test]
fn restored_own_values_stay_with_their_link_when_the_default_moves() {
    let mut hub = trusted_hub();
    restore_own_gate(&mut hub, 0.0316);
    assert_eq!(params(&hub, 0), (0.0316, 10_000));
    baby_sets_default(&mut hub, 3_000, (0.02, 8_000));
    assert_eq!(
        params(&hub, 0),
        (0.0316, 10_000),
        "restored values are its own"
    );
    assert_eq!(params(&hub, 1), (0.02, 8_000));
}

// spec: audio-monitoring/values-survive-a-restart
#[test]
fn restoring_out_of_range_values_changes_nothing() {
    let mut hub = trusted_hub();
    let before = params(&hub, 0);
    restore_own_gate(&mut hub, 5.0);
    assert_eq!(params(&hub, 0), before);
}

// spec: audio-monitoring/values-survive-a-restart
#[test]
fn a_restored_own_window_is_kept_and_shown_to_the_parent_and_in_the_event() {
    let mut hub = trusted_hub();
    let out = restore_own_gate(&mut hub, 0.0316);
    assert_eq!(hub.gates[0].params_for_test().window.as_millis(), 30_000);
    assert_eq!(
        hub.gates[1].params_for_test().window.as_millis(),
        20_000,
        "B keeps the default"
    );
    let status = status_text(&out, id(0)).expect("the link answers with its status");
    assert!(status.contains("\"noise_window_ms\":30000"), "{status}");
    let events = format!("{out:?}");
    assert!(
        events.contains("NoiseGateChanged") && events.contains("window_ms: 30000"),
        "{events}"
    );
}
