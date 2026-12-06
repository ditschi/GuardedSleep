//! A talk's noise pause is not a stale microphone (`fix-field-test-audio`, `audio-monitoring`).

use crate::common::*;
use crate::support::{chime_done, level, press, start_talk, talk_world};
use guardedsleep_core::link::LinkInput;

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

#[test]
fn talk_pause_without_buffers_is_not_a_silent_microphone() {
    // spec: audio-monitoring/talk-pause-is-not-a-stale-microphone
    let mut w = talk_world();
    // Capture delivers nothing for 10 s, then through the whole chime and talk: more than 30 s
    // without a buffer, all but the first 10 s inside the talk's noise pause.
    w.advance_by(10_000, 100);
    press(&mut w);
    w.advance_by(600, 100);
    chime_done(&mut w);
    w.input(PARENT, LinkInput::TalkMicAttached);
    for _ in 0..250 {
        w.advance_by(100, 100);
        w.input(BABY, LinkInput::TalkLevel { rms: 0.3 });
    }
    assert!(
        w.nodes[BABY]
            .data_sent
            .iter()
            .all(|(_, m)| m["mic_silent"] != serde_json::json!(true)),
        "mic_silent stays false during the talk's noise pause even without buffers"
    );
}
