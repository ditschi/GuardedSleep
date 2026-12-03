//! Events the parent missed during an outage.

use crate::common::*;
use guardedsleep_core::link::{LinkEvent, LinkInput};

#[test]
fn missed_events_after_an_outage_cover_the_whole_gap() {
    // spec: link-supervision/noise-during-a-fully-covered-outage
    let mut w = World::connected();
    w.advance(3_000);
    w.set_net(BABY, false);
    quiet(&mut w, 35_000);
    quiet(&mut w, 500);
    loud(&mut w, 1_000);
    quiet(&mut w, 1_000);
    w.input(BABY, LinkInput::AudioLevel { rms: 0.9 });
    loud(&mut w, 1_000);
    w.set_net(BABY, true);
    quiet(&mut w, 30_000);
    let ev = w.nodes[PARENT]
        .events
        .iter()
        .find_map(|e| match e {
            LinkEvent::MissedEvents {
                count,
                max_rms,
                complete,
                down_ms,
            } => Some((*count, *max_rms, *complete, *down_ms)),
            _ => None,
        })
        .expect("parent got missed_events");
    assert!(ev.0 >= 1);
    assert!(ev.1 >= 0.5);
    assert!(ev.2, "complete");
    assert!(ev.3 >= 30_000);
}

fn missed_summary(w: &World) -> Option<(u32, bool)> {
    w.nodes[PARENT].events.iter().find_map(|e| match e {
        LinkEvent::MissedEvents {
            count, complete, ..
        } => Some((*count, *complete)),
        _ => None,
    })
}

/// The baby is offline for 40 s of quiet samples and then recovers; the parent's summary.
fn quiet_outage_summary(w: &mut World) -> Option<(u32, bool)> {
    w.set_net(BABY, false);
    quiet(w, 40_000);
    w.set_net(BABY, true);
    quiet(w, 30_000);
    missed_summary(w)
}

#[test]
fn missed_events_report_zero_complete_for_a_quiet_outage_with_continuous_samples() {
    let mut w = World::connected();
    assert_eq!(quiet_outage_summary(&mut w), Some((0, true)));
}

#[test]
fn missed_events_without_any_samples_during_the_outage_are_incomplete() {
    // spec: link-supervision/no-samples-at-all-failure
    let mut w = World::connected();
    quiet(&mut w, 2_000);
    w.outage(BABY, 40_000, 30_000);
    assert_eq!(missed_summary(&w), Some((0, false)));
}

#[test]
fn missed_events_with_one_three_second_gap_are_incomplete() {
    let mut w = World::connected();
    w.set_net(BABY, false);
    quiet(&mut w, 30_000);
    w.advance_by(3_000, 100);
    quiet(&mut w, 10_000);
    w.set_net(BABY, true);
    quiet(&mut w, 30_000);
    assert_eq!(missed_summary(&w), Some((0, false)));
}

#[test]
fn missed_events_gap_is_reset_per_outage() {
    let mut w = World::connected();
    w.set_net(BABY, false);
    w.advance(40_000);
    w.set_net(BABY, true);
    quiet(&mut w, 30_000);
    assert_eq!(missed_summary(&w), Some((0, false)));
    w.nodes[PARENT].events.clear();
    assert_eq!(quiet_outage_summary(&mut w), Some((0, true)));
}

#[test]
fn missed_events_after_a_baby_restart_are_incomplete() {
    // spec: link-supervision/baby-process-restarted-during-the-outage
    let mut w = World::connected();
    w.nodes[PARENT].events.clear();
    w.set_net(PARENT, false);
    w.restart(BABY, 5);
    loud(&mut w, 1_000);
    w.set_net(PARENT, true);
    w.advance(40_000);
    assert!(
        w.nodes[PARENT].events.iter().any(|e| matches!(
            e,
            LinkEvent::MissedEvents { complete: false, count, .. } if *count >= 1
        )),
        "{:?}",
        w.nodes[PARENT].events
    );
}
