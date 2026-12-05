//! A talk's noise pause is not a stale microphone (`fix-field-test-audio`, `audio-monitoring`).

use crate::common::*;
use crate::support::{level, start_talk, talk_world};

#[test]
fn talk_pause_is_not_a_stale_microphone() {
    // spec: audio-monitoring/talk-pause-is-not-a-stale-microphone
    let mut w = talk_world();
    let from = w.now;
    start_talk(&mut w, 0.01);
    level(&mut w, 25_000, 0.01, Some(0.3));
    let during = |m: &serde_json::Value| m["type"] == "heartbeat";
    let beats: Vec<_> = w.nodes[BABY]
        .data_sent
        .iter()
        .filter(|(t, m)| *t > from + 1_000 && during(m))
        .collect();
    assert!(
        !beats.is_empty(),
        "the baby sent heartbeats during the talk"
    );
    assert!(
        beats.iter().all(|(_, m)| m.get("rms").is_none()),
        "heartbeats carry no level during the talk: {beats:?}"
    );
    assert!(
        w.nodes[BABY]
            .data_sent
            .iter()
            .all(|(_, m)| m["mic_silent"] != serde_json::json!(true)),
        "mic_silent stays false while the buffers keep arriving"
    );
}
