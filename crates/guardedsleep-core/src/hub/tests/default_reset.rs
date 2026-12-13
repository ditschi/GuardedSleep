//! The baby's default, "Reset all parents" and a new pairing's start
//! (`parent-adjusts-sensitivity` D9, slice 8): a parent's own request marks its link as having its
//! own values; the baby's `Local` change reaches only the links without them.

use super::super::test_support::*;
use super::super::*;
use super::invite::{DADS_PHONE, ask, hub_of, join, open};
use super::remote_gate::{deliver, params, trusted_hub};
use crate::link::LinkInput;
use crate::protocol::DataMessage;

/// The baby's own settings (the slider and the hold choice) change at `now`.
fn baby_sets_default(hub: &mut BabyHub, now: u64, threshold: f64, hold_ms: u64) {
    hub.handle(
        now,
        HubInput::Shared {
            input: LinkInput::SetNoiseGate { threshold, hold_ms },
        },
    );
}

/// Parent `link` asks for its own values.
fn parent_sets(hub: &mut BabyHub, link: u8, now: u64, threshold: f64, hold_ms: u64) {
    let text =
        format!(r#"{{"type":"set_noise_gate","v":3,"threshold":{threshold},"hold_ms":{hold_ms}}}"#);
    deliver(hub, id(link), now, &text);
}

// spec: audio-monitoring/baby-default-reaches-parents-without-their-own-setting
#[test]
fn the_baby_default_reaches_only_links_without_their_own_values() {
    let mut hub = trusted_hub();
    parent_sets(&mut hub, 0, 2_000, 0.0316, 10_000);
    baby_sets_default(&mut hub, 3_000, 0.02, 8_000);
    assert_eq!(params(&hub, 0), (0.0316, 10_000), "A keeps its own values");
    assert_eq!(params(&hub, 1), (0.02, 8_000), "B follows the new default");
}

// spec: audio-monitoring/baby-default-reaches-parents-without-their-own-setting
#[test]
fn a_default_change_with_no_own_values_reaches_every_link() {
    let mut hub = trusted_hub();
    baby_sets_default(&mut hub, 3_000, 0.02, 8_000);
    assert_eq!(params(&hub, 0), (0.02, 8_000));
    assert_eq!(params(&hub, 1), (0.02, 8_000));
}

// spec: audio-monitoring/newly-paired-parent-gets-the-default
#[test]
fn a_newly_paired_parent_starts_with_the_current_default() {
    let mut hub = hub_of(1);
    // The default moves after the invite's config was made (it carries the factory values).
    baby_sets_default(&mut hub, 1_500, 0.02, 8_000);
    open(&mut hub, 2_000);
    join(&mut hub, DADS_PHONE);
    tick(&mut hub, 3_000);
    ask(&mut hub, DataMessage::InviteConfirm { accept: true }, 4_000);
    assert!(hub.holds_link(id(1)));
    assert_eq!(params(&hub, 1), (0.02, 8_000));
}

// spec: audio-monitoring/newly-paired-parent-gets-the-default
#[test]
fn a_newly_paired_parent_does_not_take_another_parents_own_values() {
    let mut hub = hub_of(1);
    parent_sets(&mut hub, 0, 1_500, 0.0316, 10_000);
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
    let mut hub = trusted_hub();
    parent_sets(&mut hub, 0, 2_000, 0.0316, 10_000);
    parent_sets(&mut hub, 1, 2_500, 0.005, 2_000);
    hub.handle(3_000, HubInput::ResetAllParents);
    assert_eq!(params(&hub, 0), (0.01, 5_000));
    assert_eq!(params(&hub, 1), (0.01, 5_000));
}

// spec: audio-monitoring/reset-all-parents
#[test]
fn after_the_reset_the_default_reaches_every_link_again() {
    let mut hub = trusted_hub();
    parent_sets(&mut hub, 0, 2_000, 0.0316, 10_000);
    hub.handle(3_000, HubInput::ResetAllParents);
    baby_sets_default(&mut hub, 4_000, 0.02, 8_000);
    assert_eq!(params(&hub, 0), (0.02, 8_000), "the own values are gone");
    assert_eq!(params(&hub, 1), (0.02, 8_000));
}
