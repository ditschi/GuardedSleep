//! The baby's own window: the local `SetNoiseGate` carries an optional window through the same
//! rule as a parent's request (`alarm-on-intermittent-crying` slice 6, the web baby's row).

use super::super::test_support::*;
use super::super::*;
use super::remote_gate::{status_text, trusted_hub};
use crate::link::LinkInput;

/// The baby's own settings: threshold 0.0316, `hold_ms` and `window_ms` at 5 s.
fn baby_sets(hub: &mut BabyHub, hold_ms: u64, window_ms: Option<u64>) -> Vec<HubAction> {
    hub.handle(
        5_000,
        HubInput::Shared {
            input: LinkInput::SetNoiseGate {
                threshold: 0.0316,
                hold_ms,
                window_ms,
            },
        },
    )
}

fn window(hub: &BabyHub, link: usize) -> u64 {
    hub.gates[link].window_for_test().as_millis()
}

#[test]
fn a_local_window_of_10_seconds_reaches_the_gates_and_the_status() {
    let mut hub = trusted_hub();
    let out = baby_sets(&mut hub, 5_000, Some(10_000));

    assert_eq!((window(&hub, 0), window(&hub, 1)), (10_000, 10_000));
    let status = status_text(&out, id(0)).expect("a status");
    assert!(status.contains("\"noise_window_ms\":10000"), "{status}");
}

#[test]
fn a_local_window_below_twice_the_hold_is_rejected() {
    let mut hub = trusted_hub();
    let out = baby_sets(&mut hub, 5_000, Some(8_000));

    assert_eq!((window(&hub, 0), window(&hub, 1)), (20_000, 20_000));
    assert_eq!(status_text(&out, id(0)), None);
}

#[test]
fn a_local_hold_without_a_window_raises_the_window_to_twice_the_hold() {
    let mut hub = trusted_hub();
    baby_sets(&mut hub, 15_000, None);

    assert_eq!(window(&hub, 0), 30_000);
}
