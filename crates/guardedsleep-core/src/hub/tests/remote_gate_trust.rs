//! Who may set a gate over a link (`parent-adjusts-sensitivity` D2, slice 4): a verified, alive,
//! proven attempt of a parent whose secret is in the pin set, per message and per link. Anything
//! else is ignored: the gate stays and no status is sent.

use super::super::test_support::*;
use super::super::*;
use super::remote_gate::{deliver, params, status_text};
use crate::link::LinkInput;
use crate::protocol::parse_signal_payload;

const REQUEST: &str = r#"{"type":"set_noise_gate","v":3,"threshold":0.0316,"hold_ms":10000}"#;

/// A hub of two parents whose gates start at the link default, with a status already sent.
fn hub_of_two() -> BabyHub {
    let mut hub = started_hub(2);
    tick(&mut hub, 1_000);
    hub
}

fn unchanged(hub: &BabyHub, link: u8) {
    assert_eq!(
        params(hub, link),
        params(&hub_of_two(), link),
        "link {link} keeps its gate"
    );
}

// spec: link-supervision/untrusted-link-is-ignored-attack
#[test]
fn a_verified_link_whose_secret_is_not_pinned_is_ignored() {
    let mut hub = hub_of_two();
    trust(&mut hub, id(0));
    let out = deliver(&mut hub, id(0), 2_000, REQUEST);
    unchanged(&hub, 0);
    assert!(
        status_text(&out, id(0)).is_none(),
        "no status for an ignored message"
    );
}

// spec: link-supervision/untrusted-link-is-ignored-attack
#[test]
fn a_link_whose_proof_was_not_passed_on_this_attempt_is_ignored() {
    let mut hub = hub_of_two();
    pin(&mut hub, id(0));
    verify_only(&mut hub, id(0));
    let out = deliver(&mut hub, id(0), 2_000, REQUEST);
    unchanged(&hub, 0);
    assert!(status_text(&out, id(0)).is_none());
}

// spec: link-supervision/per-link-in-a-hub-attack
#[test]
fn an_untrusted_link_is_ignored_although_another_link_is_trusted() {
    let mut hub = hub_of_two();
    pin(&mut hub, id(0));
    trust(&mut hub, id(0));
    trust(&mut hub, id(1));
    let out = deliver(&mut hub, id(1), 2_000, REQUEST);
    unchanged(&hub, 0);
    unchanged(&hub, 1);
    assert!(status_text(&out, id(1)).is_none());
}

// spec: link-supervision/message-from-a-superseded-attempt-attack
#[test]
fn a_message_of_a_superseded_attempt_is_dropped() {
    let mut hub = hub_of_two();
    pin(&mut hub, id(0));
    trust(&mut hub, id(0));
    let old = member_mut(&mut hub, id(0))
        .live_attempt()
        .expect("an attempt");
    lose(&mut hub, id(0));
    trust(&mut hub, id(0));
    hub.handle(
        2_000,
        HubInput::Link {
            link: id(0),
            input: LinkInput::AttemptDataMessage {
                attempt: old,
                text: REQUEST.into(),
            },
        },
    );
    unchanged(&hub, 0);
}

// spec: link-supervision/forgotten-parent-with-an-open-link-attack
#[test]
fn a_removed_parent_with_an_open_link_is_ignored() {
    let mut hub = hub_of_two();
    pin(&mut hub, id(1));
    trust(&mut hub, id(1));
    member_mut(&mut hub, id(1)).mark_removed(1_700_000_000);
    let out = deliver(&mut hub, id(1), 2_000, REQUEST);
    unchanged(&hub, 1);
    assert!(status_text(&out, id(1)).is_none());
}

// spec: link-supervision/mailbox-never-carries-it-attack
#[test]
fn the_signaling_payload_decoder_rejects_the_type() {
    let payload = serde_json::json!({"type": "set_noise_gate", "threshold": 0.0316});
    assert!(parse_signal_payload(&payload).is_none());
}

// spec: link-supervision/remote-noise-gate-trust-and-scope
#[test]
fn a_pinned_trusted_link_is_the_one_that_is_heard() {
    let mut hub = hub_of_two();
    pin(&mut hub, id(0));
    trust(&mut hub, id(0));
    let out = deliver(&mut hub, id(0), 2_000, REQUEST);
    assert_eq!(params(&hub, 0), (0.0316, 10_000));
    assert!(status_text(&out, id(0)).is_some());
}
