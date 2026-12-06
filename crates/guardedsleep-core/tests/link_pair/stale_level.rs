//! A level that is not fresh is never sent (`fix-field-test-audio`, `audio-monitoring`): after 3 s
//! without capture buffers the heartbeat carries no `rms`, after 30 s without buffers the baby
//! states `mic_silent`. Times come from the fake clock of the world, in 100 ms steps.

use crate::common::*;
use guardedsleep_core::link::{LinkInput, LinkState};
use serde_json::{Value, json};

/// The 3 s after which a level counts as stale (boundary: exactly 3000 ms is stale).
const LEVEL_STALE_MS: u64 = 3_000;
/// The 30 s of capture silence after which the baby states `mic_silent`.
const MIC_SILENT_MS: u64 = 30_000;

/// The baby's microphone buffers at `rms` for `ms`, in 100 ms steps.
fn feed(w: &mut World, ms: u64, rms: f64) {
    for _ in 0..ms / 100 {
        w.advance_by(100, 100);
        w.input(BABY, LinkInput::AudioLevel { rms });
    }
}

/// The time of a baby heartbeat well after the start, found on a reference run that heard a
/// steady room. The cadence does not depend on the level, so every run of the test lines up.
fn heartbeat_slot() -> u64 {
    let mut w = World::connected();
    feed(&mut w, 40_000, 0.01);
    let beats = beats(&w);
    assert!(beats.len() >= 4, "the reference run has heartbeats");
    beats[3].0
}

fn beats(w: &World) -> Vec<(u64, Value)> {
    w.nodes[BABY]
        .data_sent
        .iter()
        .filter(|(_, m)| m["type"] == "heartbeat")
        .cloned()
        .collect()
}

/// The status messages of the baby that state `mic_silent`, with the time and the value.
fn mic_silent_statuses(w: &World) -> Vec<(u64, bool)> {
    w.nodes[BABY]
        .data_sent
        .iter()
        .filter(|(_, m)| m["type"] == "device_status")
        .filter_map(|(t, m)| m["mic_silent"].as_bool().map(|v| (*t, v)))
        .collect()
}

/// `mic_silent` is still false one step before `at`, and true is sent exactly at `at`.
fn assert_mic_silent_edge(w: &mut World, at: u64) {
    assert!(
        mic_silent_statuses(w).iter().all(|(_, v)| !v),
        "mic_silent is still false one step before {at} ms"
    );
    w.advance_by(100, 100);
    assert_eq!(
        mic_silent_statuses(w)
            .iter()
            .find(|(_, v)| *v)
            .map(|(t, _)| *t),
        Some(at),
        "mic_silent true is sent at {at} ms"
    );
}

/// Runs a connected pair whose baby heard buffers (`rms`) up to `last_buffer`, then nothing, and
/// returns the world once time has passed `until`.
fn world_with_last_buffer(last_buffer: u64, rms: f64, until: u64) -> World {
    let mut w = World::connected();
    let ms = last_buffer - w.now;
    feed(&mut w, ms, rms);
    let rest = until - w.now;
    w.advance_by(rest, 100);
    w
}

fn beat_at(w: &World, t: u64) -> Value {
    beats(w)
        .into_iter()
        .find(|(at, _)| *at == t)
        .unwrap_or_else(|| panic!("no baby heartbeat at {t} ms: {:?}", beats(w)))
        .1
}

#[test]
fn capture_stops_after_a_quiet_start() {
    // spec: audio-monitoring/capture-stops-after-a-quiet-start
    let slot = heartbeat_slot();
    let w = world_with_last_buffer(slot, 0.0312, slot + 10_000);
    assert_eq!(
        beat_at(&w, slot)["rms"],
        json!(0.0312),
        "the heartbeat at the last buffer carries its level"
    );
    assert!(
        beat_at(&w, slot + 10_000).get("rms").is_none(),
        "10 s after the last buffer the heartbeat carries no level, got {}",
        beat_at(&w, slot + 10_000)
    );
}

#[test]
fn a_gap_under_3_s_is_not_stale() {
    // spec: audio-monitoring/a-gap-under-3-s-is-not-stale
    let slot = heartbeat_slot();
    let inside = world_with_last_buffer(slot - (LEVEL_STALE_MS - 100), 0.0312, slot);
    assert_eq!(
        beat_at(&inside, slot)["rms"],
        json!(0.0312),
        "2.9 s without a buffer still carries the last level"
    );
    let boundary = world_with_last_buffer(slot - LEVEL_STALE_MS, 0.0312, slot);
    assert!(
        beat_at(&boundary, slot).get("rms").is_none(),
        "exactly 3.0 s without a buffer is stale, got {}",
        beat_at(&boundary, slot)
    );
}

#[test]
fn no_buffer_ever_arrives() {
    // spec: audio-monitoring/no-buffer-ever-arrives
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start_both();
    // The 30 s count from the start of the trusted connection, which takes a few steps.
    let trusted_at = first_trusted_step(&mut w);
    w.advance_by(trusted_at + MIC_SILENT_MS - 200 - w.now, 100);
    assert!(
        beats(&w).iter().all(|(_, m)| m.get("rms").is_none()),
        "heartbeats without any buffer carry no level: {:?}",
        beats(&w)
    );
    assert!(
        mic_silent_statuses(&w).iter().all(|(_, v)| !v),
        "not silent before 30 s"
    );
    w.advance_by(300, 100);
    let edge = mic_silent_statuses(&w)
        .iter()
        .find(|(_, v)| *v)
        .map(|(t, _)| *t);
    assert!(
        edge.is_some_and(|t| t.abs_diff(trusted_at + MIC_SILENT_MS) <= 100),
        "mic_silent true about 30 s after the trusted start {trusted_at}: {edge:?}"
    );
}

/// Steps until the baby first opens its microphone path (a trusted connection) and returns that time.
fn first_trusted_step(w: &mut World) -> u64 {
    for _ in 0..1_200 {
        if w.state(BABY) == LinkState::Connected {
            return w.now;
        }
        w.advance_by(100, 100);
    }
    panic!("the pair never connected");
}

#[test]
fn mic_silent_comes_after_30_s_without_buffers() {
    // spec: audio-monitoring/capture-stops-after-a-quiet-start
    let slot = heartbeat_slot();
    let mut w = world_with_last_buffer(slot, 0.0312, slot + MIC_SILENT_MS - 100);
    assert_mic_silent_edge(&mut w, slot + MIC_SILENT_MS);
}

#[test]
fn buffers_return() {
    // spec: audio-monitoring/buffers-return
    let slot = heartbeat_slot();
    let mut w = world_with_last_buffer(slot, 0.0312, slot + MIC_SILENT_MS + 5_000);
    assert!(
        mic_silent_statuses(&w).iter().any(|(_, v)| *v),
        "the baby stated mic_silent after 30 s without buffers"
    );
    let back = w.now + 100;
    feed(&mut w, 100, 0.02);
    assert_eq!(
        mic_silent_statuses(&w).last().copied(),
        Some((back, false)),
        "mic_silent false is sent in the step the buffer arrives"
    );
    feed(&mut w, 10_000, 0.02);
    let last = beats(&w).pop().expect("a heartbeat").1;
    assert_eq!(
        last["rms"],
        json!(0.02),
        "the next heartbeat carries the level"
    );
}

/// Waits for the trusted connection, lets the first buffer come 1 s later and checks that no
/// `mic_silent` true was sent around it.
fn assert_no_flash_at_the_connection(mut w: World, what: &str) {
    first_trusted_step(&mut w);
    w.advance_by(900, 100);
    feed(&mut w, 5_100, 0.02);
    assert!(
        mic_silent_statuses(&w).iter().all(|(_, v)| !v),
        "no mic_silent true {what}: {:?}",
        mic_silent_statuses(&w)
    );
}

#[test]
fn an_outage_is_not_a_silent_microphone() {
    // spec: audio-monitoring/outage-is-not-a-silent-microphone
    let mut w = World::connected();
    feed(&mut w, 5_000, 0.02);
    w.set_net(BABY, false);
    w.advance_by(60_000, 100);
    w.set_net(BABY, true);
    // No buffers arrive while there is no trusted connection (Android capture may pause).
    assert_no_flash_at_the_connection(w, "around the reconnect");
}

#[test]
fn a_late_first_parent_is_not_a_silent_microphone() {
    // spec: audio-monitoring/outage-is-not-a-silent-microphone
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    // The parent starts a minute later; capture delivers nothing before the first trusted link.
    w.advance_by(60_000, 100);
    w.start(PARENT, 2);
    assert_no_flash_at_the_connection(w, "when the first parent comes late");
}
