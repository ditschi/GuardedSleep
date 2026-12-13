//! Probe, case C: a short cry after an alert. The baby link is the one that raises alerts (a gate
//! change to loud, `audio.rs` `on_gate_change`); the parent only continues or starts an event.
//! Asserts what the current code does, at the real 100 ms cadence.

use super::common::*;
use crate::link::*;
use crate::protocol::Role;

/// Feeds `rms` every 100 ms from `from` (exclusive) to `to` (inclusive); counts the rising edges of
/// the streaming flag, one per gate change to loud.
fn feed(l: &mut Link, from: u64, to: u64, rms: f64) -> u32 {
    let mut starts = 0;
    let mut t = from + 100;
    while t <= to {
        let before = l.audio.noise_streaming;
        l.handle(t, LinkInput::AudioLevel { rms });
        if !before && l.audio.noise_streaming {
            starts += 1;
        }
        t += 100;
    }
    starts
}

#[test]
// Case C, suspected gap CONFIRMED: after an alert and a quiet gap over 2 s, a 3 s cry (below the
// 5 s hold) raises no new alert, neither right away nor after the parent's event (120 s) ended.
fn a_short_cry_after_an_alert_raises_nothing_new() {
    let mut l = Link::new(cfg(Role::Baby)).unwrap();
    l.handle(0, LinkInput::Start { entropy: 42 });
    assert_eq!(feed(&mut l, 0, 6_000, 0.9), 1, "the first cry alerts");
    // Quiet for 3 s: the gate releases after 2 s.
    assert_eq!(feed(&mut l, 6_000, 9_000, 0.0), 0);
    assert!(!l.audio.noise_streaming, "released after the 2 s gap");
    // A 3 s cry after the gap: no alert, no streaming.
    assert_eq!(feed(&mut l, 9_000, 12_000, 0.9), 0);
    assert!(!l.audio.noise_streaming);
    // The same 3 s cry much later, after the parent's event is long over.
    assert_eq!(feed(&mut l, 12_000, 140_000, 0.0), 0);
    assert_eq!(feed(&mut l, 140_000, 143_000, 0.9), 0);
    assert!(!l.audio.noise_streaming);
}

#[test]
// Control, NOT a gap: a pause under the release keeps the loud gate, so a cry that resumes within
// 2 s needs no new alert and the stream stays open.
fn a_cry_that_resumes_within_the_release_keeps_the_stream() {
    let mut l = Link::new(cfg(Role::Baby)).unwrap();
    l.handle(0, LinkInput::Start { entropy: 42 });
    assert_eq!(feed(&mut l, 0, 6_000, 0.9), 1);
    assert_eq!(feed(&mut l, 6_000, 7_500, 0.0), 0);
    assert!(l.audio.noise_streaming);
    assert_eq!(feed(&mut l, 7_500, 9_000, 0.9), 0);
    assert!(l.audio.noise_streaming);
}
