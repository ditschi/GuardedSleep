//! A parent's remote change of its own gate decides alerts exactly like the baby's local change
//! of the same values at the same moment (`parent-adjusts-sensitivity` D10, slice 9).
// aihealth: disable=primitive_obsession -- the helpers take a clock reading in ms and a level, like the fake-clock tests they serve

use proptest::prelude::*;

use super::super::test_support::*;
use super::super::*;
use super::remote_gate::{deliver, params, trusted_hub};
use crate::link::LinkInput;
use crate::protocol::DataMessage;

/// What link 0 showed after one step: its gate values and the noise alerts it sent.
type Seen = ((f64, u64), Vec<String>);

/// The values of the change, from the slider's four-decimal steps and the hold choices.
struct Change {
    threshold: f64,
    hold_ms: u64,
}

fn run(levels: &[(u64, f64)], change_at: usize, change: &Change, remote: bool) -> Vec<Seen> {
    let mut hub = trusted_hub();
    let mut now = 1_000;
    let mut seen = Vec::new();
    for (i, (dt, rms)) in levels.iter().enumerate() {
        now += dt;
        let mut actions = Vec::new();
        if i == change_at {
            if remote {
                let text = format!(
                    r#"{{"type":"set_noise_gate","v":3,"threshold":{},"hold_ms":{}}}"#,
                    change.threshold, change.hold_ms
                );
                actions.extend(deliver(&mut hub, id(0), now, &text));
            } else {
                actions.extend(hub.handle(
                    now,
                    HubInput::Shared {
                        input: LinkInput::SetNoiseGate {
                            threshold: change.threshold,
                            hold_ms: change.hold_ms,
                            window_ms: None,
                        },
                    },
                ));
            }
        }
        actions.extend(hub.handle(now, HubInput::AudioLevel { rms: *rms }));
        actions.extend(tick(&mut hub, now));
        let alerts = sent(&actions, id(0))
            .into_iter()
            .filter(|m| matches!(m, DataMessage::NoiseAlert { .. }))
            .map(|m| format!("{m:?}"))
            .collect();
        seen.push((params(&hub, 0), alerts));
    }
    seen
}

proptest! {
    // The property of D10; it has no scenario of its own in the spec.
    #[test]
    fn a_remote_change_gives_the_same_gate_and_alerts_as_a_local_one(
        levels in proptest::collection::vec(
            (50u64..=500, prop::sample::select(vec![0.001, 0.005, 0.02, 0.05, 0.2, 0.9])),
            20..120,
        ),
        change_at in 0usize..20,
        threshold in prop::sample::select(vec![0.0032, 0.01, 0.0316, 0.1, 0.1778]),
        hold_ms in prop::sample::select(vec![1_000u64, 2_000, 3_000, 5_000, 10_000, 15_000]),
    ) {
        let change = Change { threshold, hold_ms };
        prop_assert_eq!(
            run(&levels, change_at, &change, true),
            run(&levels, change_at, &change, false)
        );
    }
}
