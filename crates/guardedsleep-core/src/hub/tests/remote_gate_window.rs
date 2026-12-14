//! The window W of a parent's own link: set by a request, checked against the hold time, shown in
//! the status, kept apart per parent and reaching the gate (`alarm-on-intermittent-crying`,
//! slice 2).
// aihealth: disable=primitive_obsession -- the helpers take a link number and a clock reading in ms, like the fake-clock tests they serve

use super::super::test_support::*;
use super::super::*;
use super::remote_gate::{deliver, params, status_text, trusted_hub};
use crate::protocol::DataMessage;

/// The window (ms) the gate of link `link` uses.
fn window(hub: &BabyHub, link: usize) -> u64 {
    hub.gates[link].window_for_test().as_millis()
}

/// Link 0 asks for `body` (the fields after `"v":3`) at 2 s; the gate window it ends with, the
/// gate hold, and whether it answered with a status.
fn ask(hub: &mut BabyHub, body: &str) -> (u64, u64, Option<String>) {
    let text = format!(r#"{{"type":"set_noise_gate","v":3{body}}}"#);
    let out = deliver(hub, id(0), 2_000, &text);
    (window(hub, 0), params(hub, 0).1, status_text(&out, id(0)))
}

/// After `body`: the gate window and hold, and the status carries `noise_window_ms` `shown`.
fn assert_window(body: &str, expect: (u64, u64), shown: u64) {
    let mut hub = trusted_hub();
    let (w, h, status) = ask(&mut hub, body);
    assert_eq!((w, h), expect, "{body}");
    let status = status.expect("an answer");
    let wanted = format!("\"noise_window_ms\":{shown}");
    assert!(status.contains(&wanted), "{status}");
}

// spec: audio-monitoring/fresh-baby-unit
#[test]
fn a_fresh_baby_unit_has_a_window_of_20_seconds_and_says_so() {
    let mut hub = trusted_hub();
    assert_eq!(window(&hub, 0), 20_000);
    let (_, _, status) = ask(&mut hub, r#","threshold":0.02"#);
    let status = status.expect("an answer");
    assert!(status.contains("\"noise_window_ms\":20000"), "{status}");
}

// spec: audio-monitoring/setting-stored-before-this-change
#[test]
fn a_stored_setting_without_a_window_reads_as_20_seconds() {
    let mut json = serde_json::to_value(link_config(0)).expect("serialises");
    json.as_object_mut().expect("an object").remove("window_ms");
    let config: LinkConfig = serde_json::from_value(json).expect("an old setting still reads");
    assert_eq!(config.window_ms, 20_000);
}

// spec: audio-monitoring/window-of-twice-the-hold-time-is-accepted
// spec: link-supervision/request-with-a-window
#[test]
fn a_request_with_a_window_sets_it_and_the_status_shows_it() {
    assert_window(
        r#","hold_ms":5000,"window_ms":10000"#,
        (10_000, 5_000),
        10_000,
    );
    assert_window(
        r#","hold_ms":15000,"window_ms":30000"#,
        (30_000, 15_000),
        30_000,
    );
}

// spec: audio-monitoring/window-below-twice-the-hold-time-is-rejected
// spec: link-supervision/invalid-window-rejected
#[test]
fn a_window_below_twice_the_hold_time_changes_nothing_and_gets_no_status() {
    for body in [
        r#","hold_ms":5000,"window_ms":9000"#,
        r#","hold_ms":15000,"window_ms":29000"#,
    ] {
        let mut hub = trusted_hub();
        let (w, h, status) = ask(&mut hub, body);
        assert_eq!((w, h), (20_000, 5_000), "{body}");
        assert_eq!(status, None, "{body}: a rejected request gets no status");
    }
}

// spec: audio-monitoring/window-range
#[test]
fn a_window_of_60000_is_applied_and_60001_is_not() {
    let mut hub = trusted_hub();
    assert_eq!(ask(&mut hub, r#","window_ms":60000"#).0, 60_000);
    let mut hub = trusted_hub();
    assert_eq!(ask(&mut hub, r#","window_ms":60001"#).0, 20_000);
}

// spec: audio-monitoring/window-below-twice-the-stored-hold-time-is-rejected
#[test]
fn a_window_alone_below_twice_the_stored_hold_time_changes_nothing() {
    let mut hub = trusted_hub();
    let (w, h, _) = ask(&mut hub, r#","window_ms":9000"#);
    assert_eq!((w, h), (20_000, 5_000));
}

// spec: audio-monitoring/hold-time-raised-above-half-the-window
#[test]
fn a_hold_alone_of_15_seconds_raises_the_window_to_30_seconds() {
    assert_window(r#","hold_ms":15000"#, (30_000, 15_000), 30_000);
}

// spec: link-supervision/request-without-a-window
#[test]
fn a_request_without_a_window_keeps_the_stored_window() {
    let mut hub = trusted_hub();
    assert_eq!(ask(&mut hub, r#","window_ms":30000"#).0, 30_000);
    // Past the rate limit of 750 ms.
    let text = r#"{"type":"set_noise_gate","v":3,"threshold":0.0316,"hold_ms":5000}"#;
    let out = deliver(&mut hub, id(0), 4_000, text);
    assert_eq!((window(&hub, 0), params(&hub, 0).1), (30_000, 5_000));
    let status = status_text(&out, id(0));
    assert!(status.is_some_and(|s| s.contains("\"noise_window_ms\":30000")));
}

// spec: link-supervision/odd-window-values-rejected
#[test]
fn odd_window_values_change_nothing_and_leave_the_link_up() {
    for odd in ["1e400", "-0.0", "5e-324", r#""20000""#, "60001"] {
        let mut hub = trusted_hub();
        let (w, h, status) = ask(&mut hub, &format!(r#","threshold":0.02,"window_ms":{odd}"#));
        assert_eq!((w, h), (20_000, 5_000), "{odd}");
        assert_eq!(status, None, "{odd}: a rejected request gets no status");
        assert_eq!(params(&hub, 0).0, 0.01, "{odd}: the threshold stays too");
    }
}

// spec: link-supervision/window-of-each-parent-is-separate
// spec: audio-monitoring/two-parents-with-different-windows
#[test]
fn one_parents_window_leaves_the_other_parents_window_alone() {
    let mut hub = trusted_hub();
    let out = deliver(
        &mut hub,
        id(0),
        2_000,
        r#"{"type":"set_noise_gate","v":3,"window_ms":10000}"#,
    );
    assert_eq!((window(&hub, 0), window(&hub, 1)), (10_000, 20_000));
    assert!(status_text(&out, id(1)).is_none_or(|s| !s.contains("\"noise_window_ms\":10000")));
}

/// A hub of two trusted parents with the hold time 5 s and the windows `windows` (ms).
fn hub_with_windows(windows: [u64; 2]) -> BabyHub {
    let links = windows
        .into_iter()
        .zip(0u8..)
        .map(|(window_ms, i)| {
            let mut c = link_config(i);
            c.noise_threshold = 0.01;
            c.noise_hold_ms = 5_000;
            c.window_ms = window_ms;
            c
        })
        .collect();
    let mut hub = BabyHub::new(HubConfig { links }).expect("a valid hub");
    hub.handle(0, HubInput::Start { entropy: 1 });
    for i in [0, 1] {
        pin(&mut hub, id(i));
        trust(&mut hub, id(i));
    }
    hub
}

// spec: audio-monitoring/two-parents-with-different-windows
#[test]
fn each_gate_uses_the_window_of_its_own_link() {
    let mut hub = hub_with_windows([30_000, 10_000]);
    assert_eq!((window(&hub, 0), window(&hub, 1)), (30_000, 10_000));
    // Quiet for 3 s, then a cry of 2 s on and 3 s off, a level every 100 ms.
    let mut first = [None, None];
    for step in 1..=(3_000 + 30_000) / 100u64 {
        let now = step * 100;
        let rms = if now > 3_000 && (now - 3_000) % 5_000 < 2_000 {
            0.9
        } else {
            0.001
        };
        let mut actions = hub.handle(now, HubInput::AudioLevel { rms });
        actions.extend(tick(&mut hub, now));
        for (i, slot) in first.iter_mut().enumerate() {
            let alerted = sent(&actions, id(i as u8))
                .iter()
                .any(|m| matches!(m, DataMessage::NoiseAlert { .. }));
            if alerted {
                slot.get_or_insert(now - 3_000);
            }
        }
    }
    assert!(
        first[0].is_some_and(|t| (10_900..=11_100).contains(&t)),
        "A: {first:?}"
    );
    assert_eq!(first[1], None, "B never turns loud");
}

// spec: audio-monitoring/changing-the-window-fires-no-alert-failure-guard
#[test]
fn changing_the_window_fires_no_alert() {
    let mut hub = trusted_hub();
    let out = deliver(
        &mut hub,
        id(0),
        2_000,
        r#"{"type":"set_noise_gate","v":3,"window_ms":10000}"#,
    );
    assert_eq!(window(&hub, 0), 10_000, "the change was applied");
    assert!(
        sent(&out, id(0))
            .iter()
            .all(|m| !matches!(m, DataMessage::NoiseAlert { .. }))
    );
}
