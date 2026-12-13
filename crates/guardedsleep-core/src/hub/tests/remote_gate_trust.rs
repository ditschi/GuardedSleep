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

/// Parent 1 is trusted, then forgotten while its link stays open.
fn hub_with_removed_parent() -> BabyHub {
    let mut hub = hub_of_two();
    pin(&mut hub, id(1));
    trust(&mut hub, id(1));
    member_mut(&mut hub, id(1)).mark_removed(1_700_000_000);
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
    // A status for the newly trusted link may follow for its own reasons; it never shows the request.
    let status = status_text(&out, id(1)).unwrap_or_default();
    assert!(!status.contains("0.0316"), "{status}");
}

/// A hub whose link 0 trusted an attempt, lost it and trusted a new one: the old attempt's id.
fn hub_with_a_superseded_attempt() -> (BabyHub, u32) {
    let mut hub = hub_of_two();
    pin(&mut hub, id(0));
    trust(&mut hub, id(0));
    let old = member_mut(&mut hub, id(0))
        .live_attempt()
        .expect("an attempt");
    lose(&mut hub, id(0));
    trust(&mut hub, id(0));
    (hub, old)
}

// spec: link-supervision/message-from-a-superseded-attempt-attack
#[test]
fn a_message_of_a_superseded_attempt_is_dropped() {
    let (mut hub, old) = hub_with_a_superseded_attempt();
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
    let mut hub = hub_with_removed_parent();
    let out = deliver(&mut hub, id(1), 2_000, REQUEST);
    unchanged(&hub, 1);
    assert!(status_text(&out, id(1)).is_none());
}

/// `peer_trusted` is shared with talk-back: a removed parent's open link gets no talk answer.
#[test]
fn a_removed_parent_with_an_open_link_gets_no_talk_answer() {
    let mut hub = hub_with_removed_parent();
    let out = deliver(
        &mut hub,
        id(1),
        2_000,
        r#"{"type":"talk_request","v":3,"id":7}"#,
    );
    assert!(
        !of_link(&out, id(1))
            .iter()
            .any(|a| matches!(a, LinkAction::SendData { text, .. } if text.contains("talk_"))),
        "talk_request ignored: no grant, no deny"
    );
}

// spec: link-supervision/mailbox-never-carries-it-attack
#[test]
fn the_signaling_payload_decoder_rejects_the_type() {
    let payload = serde_json::json!({"type": "set_noise_gate", "threshold": 0.0316});
    assert!(parse_signal_payload(&payload).is_none());
}

// spec: audio-monitoring/web-baby-takes-the-same-change
// (the web baby runs this same core hub)
#[test]
fn a_pinned_trusted_link_is_the_one_that_is_heard() {
    let mut hub = hub_of_two();
    pin(&mut hub, id(0));
    trust(&mut hub, id(0));
    let out = deliver(&mut hub, id(0), 2_000, REQUEST);
    assert_eq!(params(&hub, 0), (0.0316, 10_000));
    assert!(status_text(&out, id(0)).is_some());
}

// spec: link-supervision/new-attempt-after-a-drop
#[test]
fn a_new_pin_proven_attempt_is_heard_again_and_the_old_one_is_not_replayed() {
    let (mut hub, old) = hub_with_a_superseded_attempt();
    let replay = LinkInput::AttemptDataMessage {
        attempt: old,
        text: REQUEST.into(),
    };
    hub.handle(
        2_000,
        HubInput::Link {
            link: id(0),
            input: replay,
        },
    );
    unchanged(&hub, 0);
    deliver(&mut hub, id(0), 3_000, REQUEST);
    assert_eq!(params(&hub, 0), (0.0316, 10_000));
}

/// The status and gate a trusted, pinned link 0 ends with after sending `text`.
fn status_after(text: &str) -> (String, (f64, u64)) {
    let mut hub = hub_of_two();
    pin(&mut hub, id(0));
    trust(&mut hub, id(0));
    let out = deliver(&mut hub, id(0), 2_000, text);
    (status_text(&out, id(0)).expect("a status"), params(&hub, 0))
}

// spec: link-supervision/parent-message-cannot-change-another-setting-attack
#[test]
fn extra_fields_for_other_settings_change_nothing_else() {
    let extras = r#"{"type":"set_noise_gate","v":3,"threshold":0.0316,"hold_ms":10000,"quiet":true,"talk_volume":1.0,"talk_enabled":false,"permission":"manager","talk_budget_s":9999}"#;
    assert_eq!(status_after(extras), status_after(REQUEST));
}

// spec: audio-monitoring/talk-back-settings-stay-baby-only-attack
#[test]
fn a_gate_request_does_not_touch_the_talk_back_settings() {
    let plain = r#"{"type":"set_noise_gate","v":3,"threshold":0.0316}"#;
    let talk = r#"{"type":"set_noise_gate","v":3,"threshold":0.0316,"talk_chime":false,"talk_lease_s":1,"talk_budget_s":1}"#;
    assert_eq!(status_after(plain), status_after(talk));
}
