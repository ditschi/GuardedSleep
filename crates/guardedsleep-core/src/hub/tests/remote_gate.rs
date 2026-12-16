//! A parent's `set_noise_gate` request on a hub of two parents: it sets its own link's gate and
//! status, nobody else's (`parent-adjusts-sensitivity`, slice 3).
// aihealth: disable=primitive_obsession -- the helpers take a link number and a clock reading in ms, like the fake-clock tests they serve

use super::super::test_support::*;
use super::super::*;
use crate::link::LinkInput;
use crate::protocol::DataMessage;

/// A hub of two trusted parents whose gates start at 0.0100 and 5 s, with a status already sent.
pub(super) fn trusted_hub() -> BabyHub {
    let mut hub = started_hub(2);
    for i in [0, 1] {
        pin(&mut hub, id(i));
        trust(&mut hub, id(i));
    }
    tick(&mut hub, 1_000);
    // The baby's own settings (hub-wide) put every link's gate and status on the same start.
    hub.handle(
        1_000,
        HubInput::Shared {
            input: LinkInput::SetNoiseGate {
                threshold: 0.01,
                hold_ms: 5_000,
                window_ms: None,
            },
        },
    );
    hub
}

/// Parent `link` sends `text` over its DataChannel at `now`.
pub(super) fn deliver(hub: &mut BabyHub, link: LinkId, now: u64, text: &str) -> Vec<HubAction> {
    let attempt = member_mut(hub, link)
        .live_attempt()
        .expect("a trusted link has an attempt");
    hub.handle(
        now,
        HubInput::Link {
            link,
            input: LinkInput::AttemptDataMessage {
                attempt,
                text: text.into(),
            },
        },
    )
}

pub(super) fn params(hub: &BabyHub, link: u8) -> (f64, u64) {
    let p = hub.gates[usize::from(link)].params_for_test();
    (p.threshold, p.hold.as_millis())
}

/// The window (ms) the gate of link `link` uses.
pub(super) fn window(hub: &BabyHub, link: u8) -> u64 {
    hub.gates[usize::from(link)]
        .params_for_test()
        .window
        .as_millis()
}

/// The last status the hub sent to link `to` in `actions`, as text on the wire.
pub(super) fn status_text(actions: &[HubAction], to: LinkId) -> Option<String> {
    of_link(actions, to)
        .into_iter()
        .rev()
        .find_map(|a| match a {
            LinkAction::SendData { text, .. } if text.contains("\"device_status\"") => {
                Some(text.clone())
            }
            _ => None,
        })
}

// spec: audio-monitoring/parent-makes-its-own-gate-less-sensitive
// spec: link-supervision/status-carries-the-hold-time
#[test]
fn a_request_with_both_fields_sets_the_threshold_and_the_hold_time_of_its_own_link() {
    let mut hub = trusted_hub();
    let out = deliver(
        &mut hub,
        id(0),
        2_000,
        r#"{"type":"set_noise_gate","v":3,"threshold":0.0316,"hold_ms":10000}"#,
    );
    assert_eq!(params(&hub, 0), (0.0316, 10_000));
    let status = status_text(&out, id(0)).expect("the link answers with its status");
    assert!(status.contains("\"noise_threshold\":0.0316"), "{status}");
    assert!(status.contains("\"noise_hold_ms\":10000"), "{status}");
}

// spec: audio-monitoring/only-the-threshold-is-sent
#[test]
fn a_request_with_only_the_threshold_keeps_the_hold_time() {
    let mut hub = trusted_hub();
    deliver(
        &mut hub,
        id(0),
        2_000,
        r#"{"type":"set_noise_gate","v":3,"threshold":0.0316}"#,
    );
    assert_eq!(params(&hub, 0), (0.0316, 5_000));
}

// spec: audio-monitoring/parent-makes-its-own-gate-more-sensitive
#[test]
fn a_request_with_only_the_hold_time_keeps_the_threshold() {
    let mut hub = trusted_hub();
    deliver(
        &mut hub,
        id(0),
        2_000,
        r#"{"type":"set_noise_gate","v":3,"hold_ms":3000}"#,
    );
    assert_eq!(params(&hub, 0), (0.01, 3_000));
}

// spec: audio-monitoring/the-other-parent-is-unchanged
// spec: link-supervision/two-links-two-gates
#[test]
fn a_request_changes_the_gate_and_the_status_of_that_link_only() {
    let mut hub = trusted_hub();
    let out = deliver(
        &mut hub,
        id(0),
        2_000,
        r#"{"type":"set_noise_gate","v":3,"threshold":0.0316,"hold_ms":10000}"#,
    );
    assert_eq!(params(&hub, 0), (0.0316, 10_000));
    assert_eq!(params(&hub, 1), (0.01, 5_000), "B's gate is its own");
    // B learns only the relation (A is less sensitive now), never A's values.
    if let Some(text) = status_text(&out, id(1)) {
        assert!(text.contains("less_sensitive"), "{text}");
        assert!(!text.contains("0.0316"), "{text}");
    }
    let later = tick(&mut hub, 3_000);
    assert!(sent(&later, id(1)).iter().all(|m| !matches!(
        m,
        DataMessage::DeviceStatus(s) if s.noise_threshold == Some(0.0316)
    )));
}

/// Tests write a gate as `(threshold, hold_ms)`.
impl From<(f64, u64)> for GateParams {
    fn from((threshold, hold_ms): (f64, u64)) -> Self {
        GateParams {
            threshold,
            hold: crate::time::DurationMs::new(hold_ms),
            window: crate::noise::DEFAULT_WINDOW,
        }
    }
}

/// Parent `link` asks for these gate values at `now`; the actions the hub answers with.
pub(super) fn parent_sets(
    hub: &mut BabyHub,
    link: LinkId,
    now: u64,
    values: impl Into<GateParams>,
) -> Vec<HubAction> {
    let GateParams {
        threshold, hold, ..
    } = values.into();
    let hold_ms = hold.as_millis();
    let text =
        format!(r#"{{"type":"set_noise_gate","v":3,"threshold":{threshold},"hold_ms":{hold_ms}}}"#);
    deliver(hub, link, now, &text)
}
