//! The level stays on the device (`adapt-alert-volume-to-surroundings`, requirement "The ambient
//! level never leaves the device"): dropped with the event, not in any action, event or debug
//! text, and no message is delayed by the measurement.

use super::ambient_scene::Scene;
use crate::link::*;

/// Frames with distinctive values, so their digits cannot appear by chance.
fn marked_frames() -> Vec<f64> {
    vec![
        0.271828, 0.271901, 0.272047, 0.271755, 0.272118, 0.271832, 0.272006, 0.271794, 0.272153,
        0.271968,
    ]
}

#[test]
// spec: parent-alerts/level-is-dropped-with-the-event
fn the_value_is_gone_when_the_event_ends_and_the_next_alert_asks_again() {
    let mut s = Scene::adapting();
    s.input(LinkInput::SetFixedStartLevel { step: 1 });
    s.noise(0);
    s.run_to(1_000);
    s.input(LinkInput::AmbientFrames {
        values: marked_frames(),
    });
    s.run_to(10_000);
    let first = s.steps().first().map(|(_, i)| *i);
    // Loud (about 0.27): the start is well above the fixed step.
    assert!(first.is_some_and(|i| i > 1), "{first:?}");
    // The noise stops; the event ends after 120 s of quiet; a new event comes 60 s later.
    s.quiet();
    s.run_to(200_000);
    s.noise(200_000);
    // No answer this time: the old level must not carry over, the fixed step is used.
    s.run_to(210_000);
    assert_eq!(s.requests(), vec![0, 200_000]);
    let second: Vec<_> = s
        .steps()
        .into_iter()
        .filter(|(t, _)| *t > 200_000)
        .collect();
    assert_eq!(second.first().map(|(_, i)| *i), Some(1), "{second:?}");
}

#[test]
// spec: parent-alerts/acknowledgement-not-delayed-by-the-measurement
fn what_the_core_sends_for_a_noise_message_is_the_same_with_and_without_the_setting() {
    // No message to the baby answers a noise message today; whatever leaves must leave at the
    // same time with the setting on, and nothing may leave in a batch after the request.
    let sends = |adapt: bool| {
        let mut s = Scene::adapting();
        s.input(LinkInput::SetAdaptStartVolume { enabled: adapt });
        s.noise(0);
        s.run_to(2_000);
        s.input(LinkInput::AmbientFrames {
            values: marked_frames(),
        });
        s.run_to(10_000);
        s.log
            .iter()
            .enumerate()
            .filter(|(_, (_, a))| matches!(a, LinkAction::SendData { .. }))
            .map(|(_, (t, a))| (*t, format!("{a:?}")))
            .collect::<Vec<_>>()
    };
    assert_eq!(sends(true), sends(false));

    let mut s = Scene::adapting();
    s.noise(0);
    s.run_to(2_000);
    let ask = s
        .log
        .iter()
        .position(|(_, a)| matches!(a, LinkAction::MeasureAmbient { .. }))
        .expect("a request");
    assert!(
        s.log[ask..]
            .iter()
            .all(|(t, a)| !matches!(a, LinkAction::SendData { .. }) || *t > 0),
        "a message left in the batch of the request, after it"
    );
}

#[test]
// spec: parent-alerts/level-never-leaves-the-device-failure
fn no_action_event_or_debug_text_carries_a_frame_value() {
    let mut s = Scene::adapting();
    s.noise(0);
    s.run_to(1_000);
    let input = LinkInput::AmbientFrames {
        values: marked_frames(),
    };
    let input_text = format!("{input:?}");
    s.input(input);
    s.run_to(30_000);
    let mut texts: Vec<String> = s.log.iter().map(|(_, a)| format!("{a:?}")).collect();
    texts.push(input_text);
    assert_no_frame_value_in(&texts);
    let sent: Vec<&str> = s
        .log
        .iter()
        .filter_map(|(_, a)| match a {
            LinkAction::SendData { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    for text in sent {
        assert!(
            !text.contains("ambient") && !text.contains("2718"),
            "sent to the baby"
        );
    }
}

/// No marked frame value shows in any of the log texts.
fn assert_no_frame_value_in(texts: &[String]) {
    for v in marked_frames() {
        let digits = format!("{v}").replace("0.", "");
        for t in texts {
            assert!(!t.contains(&digits), "a frame value shows in a log text");
        }
    }
}
