//! The copies of alert events for the user's own outputs, through a real parent `Link`
//! (`add-local-alert-outputs`, design D1).

use crate::common::*;
use guardedsleep_core::output::OutputEvent;

fn parent_outputs(w: &World) -> &[OutputEvent] {
    &w.nodes[PARENT].outputs
}

#[test]
fn a_loud_noise_reaches_the_outputs_after_the_alert_effects() {
    // spec: alert-outputs/noise-alert-started-payload
    let mut w = World::connected();
    loud(&mut w, 60_000);
    let started = parent_outputs(&w)
        .iter()
        .filter(|e| matches!(e, OutputEvent::NoiseAlertStarted { .. }))
        .count();
    assert_eq!(
        started,
        1,
        "one start copy per event: {:?}",
        parent_outputs(&w)
    );
    let level = parent_outputs(&w).iter().find_map(|e| match e {
        OutputEvent::NoiseAlertStarted { level } => Some(*level),
        _ => None,
    });
    assert_eq!(level, Some(guardedsleep_core::output::meter_level(0.5)));
    let n = &w.nodes[PARENT];
    assert_eq!(
        n.output_order_violations, 0,
        "outputs follow the alert effects"
    );
    assert!(
        n.batches_with_alert_and_output > 0,
        "at least one input held an alert effect and an output copy"
    );
}

#[test]
fn a_pause_from_an_alert_ends_the_alert_first() {
    // spec: alert-outputs/alert-ended-by-pause
    let mut w = World::connected();
    loud(&mut w, 30_000);
    pause_for(&mut w, 1_800_000);
    let tail: Vec<&OutputEvent> = parent_outputs(&w).iter().rev().take(2).rev().collect();
    assert_eq!(
        tail,
        [
            &OutputEvent::NoiseAlertEnded { reacted: true },
            &OutputEvent::PauseStarted { in_ms: 1_800_000 }
        ]
    );
}

#[test]
fn a_node_without_alerts_has_no_outputs() {
    let w = World::connected();
    assert!(w.nodes[BABY].outputs.is_empty());
    assert!(parent_outputs(&w).is_empty());
}
