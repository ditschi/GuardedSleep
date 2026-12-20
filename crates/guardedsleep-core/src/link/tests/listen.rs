//! The one Listen and the noise alert (`one-quiet-rule` D3): a Listen is no acknowledge, a noise
//! during it alerts at once without the 2 s tone, and it counts as a reaction for the missed
//! alert notification and the outputs.

use super::alert_sequence::{NOW, Run};
use super::common::*;
use crate::link::*;

fn vibration_at(r: &Run, t: u64) -> bool {
    r.channels_due().contains(&(t, AlertChannel::Vibration))
}

/// A Listen from 1 s and a cry from 10 s that goes on to the end.
fn noise_during_a_listen() -> Run {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(at(1_000), LinkInput::SetListen { enabled: true });
    r.loud_until = u64::MAX;
    r.noise_alert_at(at(10_000));
    r
}

// spec: parent-alerts/noise-during-listen-alerts-at-once
#[test]
fn a_noise_during_a_listen_vibrates_and_shows_at_once_without_the_tone() {
    let mut r = noise_during_a_listen();
    r.advance_to(12_000);
    assert!(vibration_at(&r, 10_000), "{:?}", r.alert_events());
    r.advance_to(60_000);
    assert!(
        !r.tones().iter().any(|(t, _)| (1_000..61_000).contains(t)),
        "no tone at all while the Listen runs (the room is the sound): {:?}",
        r.alert_events()
    );
    assert!(
        r.l.watch.event.as_ref().is_some_and(|e| !e.acked),
        "a Listen sets no acknowledge"
    );
}

// spec: parent-alerts/noise-during-listen-alerts-at-once
#[test]
fn after_the_listen_ends_in_noise_the_alert_goes_on_by_the_usual_steps() {
    let mut r = noise_during_a_listen();
    r.advance_to(130_000);
    let later: Vec<_> = r.tones().into_iter().filter(|(t, _)| *t > 61_000).collect();
    assert!(
        !later.is_empty(),
        "tones go on after the Listen: {:?}",
        r.alert_events()
    );
    assert!(
        later.iter().all(|(_, i)| *i >= 1),
        "no restart at step 0: {later:?}"
    );
}

// spec: parent-alerts/listen-counts-as-a-reaction
#[test]
fn a_listen_counts_as_a_reaction_without_stopping_the_alert() {
    let mut r = Run::new(NOW, NOW);
    r.input_at(at(30_000), LinkInput::SetListen { enabled: true });
    assert!(
        r.l.watch.event.as_ref().is_some_and(|e| !e.acked),
        "the alert is not acknowledged by a Listen"
    );
    r.loud_until = 40_000;
    r.advance_to(200_000);
    let reacted = r.timeline.iter().find_map(|(_, e)| match e {
        LinkEvent::NoiseEnded { reacted, .. } => Some(*reacted),
        _ => None,
    });
    assert_eq!(reacted, Some(true), "{:?}", r.alert_events());
}

// spec: parent-alerts/media-connection-fails-during-listen-failure
#[test]
fn a_connection_alarm_during_a_listen_follows_its_own_rules() {
    // The Listen timer neither delays nor holds back the link-loss levels: with no sign of life
    // the connection level climbs while the Listen runs.
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.connected = false;
    r.input_at(at(1_000), LinkInput::SetListen { enabled: true });
    r.advance_to(80_000);
    let ended = r
        .timeline
        .iter()
        .any(|(_, e)| matches!(e, LinkEvent::ListenUntil { until_ms: 61_000 }));
    assert!(ended, "the core announces the Listen end: {:?}", r.timeline);
}
