//! The baby applies at most one `set_noise_gate` per parent link every 750 ms, measured from the
//! last applied message and across attempts; a dropped message starts no timer
//! (`parent-adjusts-sensitivity` D5, slice 6). Time is the fake clock the tests hand in.

use super::super::test_support::*;
use super::super::*;
use super::remote_gate::{deliver, params, trusted_hub};

/// The request of a parent that wants threshold `t`; the value tells which message was applied.
fn ask(t: f64) -> String {
    format!(r#"{{"type":"set_noise_gate","v":3,"threshold":{t},"hold_ms":5000}}"#)
}

/// Whether a second message `gap_ms` after an applied first one is applied too.
fn second_applies_after(gap_ms: u64) -> bool {
    let mut hub = trusted_hub();
    deliver(&mut hub, id(0), 2_000, &ask(0.02));
    deliver(&mut hub, id(0), 2_000 + gap_ms, &ask(0.03));
    threshold(&hub, 0) == 0.03
}

fn threshold(hub: &BabyHub, link: u8) -> f64 {
    params(hub, link).0
}

// spec: link-supervision/baby-rate-limit-boundaries
#[test]
fn a_message_749_ms_after_the_last_applied_one_is_dropped() {
    assert!(!second_applies_after(749));
}

// spec: link-supervision/baby-rate-limit-boundaries
#[test]
fn a_dropped_message_starts_no_timer() {
    let mut hub = trusted_hub();
    deliver(&mut hub, id(0), 2_000, &ask(0.02));
    deliver(&mut hub, id(0), 2_749, &ask(0.03));
    deliver(&mut hub, id(0), 2_750, &ask(0.04));
    assert_eq!(threshold(&hub, 0), 0.04, "t0 + 750 ms applies");
}

// spec: link-supervision/baby-rate-limit-boundaries
#[test]
fn messages_750_and_1000_ms_after_the_last_applied_one_are_applied() {
    assert!(second_applies_after(750));
    assert!(second_applies_after(1_000));
}

// spec: link-supervision/baby-rate-limit-boundaries
#[test]
fn the_first_message_of_a_link_is_applied_at_any_time() {
    let mut hub = trusted_hub();
    deliver(&mut hub, id(0), 5, &ask(0.02));
    assert_eq!(threshold(&hub, 0), 0.02);
}

// spec: link-supervision/legal-request-survives-jitter
#[test]
fn a_request_sent_1000_ms_after_the_last_but_arriving_800_ms_after_it_is_applied() {
    assert!(second_applies_after(800));
}

// spec: link-supervision/reconnecting-does-not-reset-the-limit
#[test]
fn a_new_attempt_within_750_ms_does_not_reset_the_limit() {
    let mut hub = trusted_hub();
    deliver(&mut hub, id(0), 2_000, &ask(0.02));
    lose(&mut hub, id(0));
    pin(&mut hub, id(0));
    trust(&mut hub, id(0));
    deliver(&mut hub, id(0), 2_400, &ask(0.03));
    assert_eq!(threshold(&hub, 0), 0.02, "the limit is kept per link");
}

// spec: link-supervision/each-parent-link-has-its-own-limit
#[test]
fn each_parent_link_has_its_own_limit() {
    let mut hub = trusted_hub();
    deliver(&mut hub, id(0), 2_000, &ask(0.02));
    deliver(&mut hub, id(1), 2_100, &ask(0.03));
    assert_eq!(threshold(&hub, 0), 0.02);
    assert_eq!(threshold(&hub, 1), 0.03);
    deliver(&mut hub, id(0), 2_300, &ask(0.04));
    assert_eq!(threshold(&hub, 0), 0.02, "A is still inside its own 750 ms");
}

// spec: link-supervision/an-unproven-link-does-not-consume-the-limit
#[test]
fn a_message_of_a_link_owing_its_proof_starts_no_timer() {
    let mut hub = started_hub(2);
    tick(&mut hub, 1_000);
    pin(&mut hub, id(0));
    verify_only(&mut hub, id(0));
    let before = threshold(&hub, 0);
    deliver(&mut hub, id(0), 2_000, &ask(0.02));
    assert_eq!(threshold(&hub, 0), before, "dropped by the trust predicate");
    trust(&mut hub, id(0));
    deliver(&mut hub, id(0), 2_100, &ask(0.03));
    assert_eq!(
        threshold(&hub, 0),
        0.03,
        "the dropped message started no timer, so the proven one applies"
    );
}

// spec: link-supervision/an-unproven-link-does-not-consume-the-limit
#[test]
fn an_unproven_link_leaves_the_limit_of_a_proven_link_unchanged() {
    let mut hub = trusted_hub();
    pin(&mut hub, id(1));
    verify_only(&mut hub, id(1));
    deliver(&mut hub, id(0), 2_000, &ask(0.02));
    deliver(&mut hub, id(1), 2_100, &ask(0.03));
    deliver(&mut hub, id(0), 2_750, &ask(0.04));
    assert_eq!(threshold(&hub, 0), 0.04);
}

// spec: link-supervision/baby-rate-limit-boundaries
#[test]
fn an_out_of_range_request_is_a_dropped_message_and_starts_no_timer() {
    let mut hub = trusted_hub();
    deliver(
        &mut hub,
        id(0),
        2_000,
        r#"{"type":"set_noise_gate","v":3,"threshold":0.0001}"#,
    );
    deliver(&mut hub, id(0), 2_100, &ask(0.03));
    assert_eq!(threshold(&hub, 0), 0.03);
}

// spec: link-supervision/baby-rate-limit-boundaries
#[test]
fn an_accepted_request_that_changes_nothing_still_starts_the_timer() {
    let mut hub = trusted_hub();
    deliver(&mut hub, id(0), 2_000, &ask(0.01));
    deliver(&mut hub, id(0), 2_100, &ask(0.03));
    assert_eq!(threshold(&hub, 0), 0.01, "the second one is inside 750 ms");
}
