//! The baby's own notice that its core sent a noise event (`audio-monitoring`).

use crate::common::*;
use guardedsleep_core::link::{LinkEvent, LinkInput, LinkState};

/// The levels of the "noise event sent" notices the baby emitted.
fn notices(w: &World) -> Vec<f64> {
    w.nodes[BABY]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::NoiseAlertSent { rms } => Some(*rms),
            _ => None,
        })
        .collect()
}

#[test]
fn loud_with_a_trusted_link_gives_a_notice() {
    // spec: audio-monitoring/loud-with-a-trusted-link-gives-a-notice
    let mut w = World::connected();
    quiet(&mut w, 1_000);
    // At exactly the threshold (0.2), sustained for the gate's hold time.
    for _ in 0..20 {
        w.advance_by(100, 100);
        w.input(BABY, LinkInput::AudioLevel { rms: 0.2 });
    }
    w.advance(1_000);
    assert_eq!(noise_alerts(&w), 1, "the parent got the noise event");
    assert_eq!(notices(&w), vec![0.2]);
}

#[test]
fn no_trusted_link_gives_no_notice() {
    // spec: audio-monitoring/no-trusted-link-gives-no-notice
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    loud(&mut w, 3_000);
    quiet(&mut w, 3_000);
    // Only now a parent shows up; the noise is over.
    w.start(PARENT, 2);
    w.advance(5_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(noise_alerts(&w), 0, "no noise event was sent");
    assert_eq!(notices(&w), Vec::<f64>::new());
}

#[test]
fn link_coming_up_during_noise_gives_a_notice() {
    // spec: audio-monitoring/link-coming-up-during-noise-gives-a-notice
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    loud(&mut w, 3_000);
    assert_eq!(notices(&w), Vec::<f64>::new());
    w.start(PARENT, 2);
    w.advance(5_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(noise_alerts(&w), 1);
    assert_eq!(notices(&w).len(), 1, "the notice comes with the late event");
}

#[test]
fn probe_gives_no_notice() {
    // spec: audio-monitoring/probe-gives-no-notice
    // The positive control in the same run: a real noise event does give one, so the absence
    // for the probe cannot come from a notice that is never emitted at all.
    let mut w = World::connected();
    w.input(PARENT, LinkInput::RequestProbe);
    w.advance(2_000);
    assert!(
        w.nodes[PARENT]
            .events
            .iter()
            .any(|e| matches!(e, LinkEvent::NoiseAlert { probe: true, .. })),
        "the probe reached the parent"
    );
    assert_eq!(notices(&w), Vec::<f64>::new(), "a probe is no notice");
    quiet(&mut w, 1_000);
    loud(&mut w, 1_500);
    assert_eq!(notices(&w).len(), 1, "a real noise event does");
}
