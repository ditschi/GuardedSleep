//! The baby's noise gate and the probe, as the parent sees them.

use super::common::*;
use crate::protocol::{DataMessage, parse_data_message};
use crate::session::{Action, Input, SessionEvent};

#[test]
fn noise_reaches_parent_as_alert() {
    let mut pair = Pair::verified();
    pair.baby.handle(100, Input::AudioLevel { rms: 0.5 });
    let loud = pair.baby.handle(500, Input::AudioLevel { rms: 0.5 });
    assert!(loud.contains(&Action::SetMicEnabled { enabled: true }));
    let alert = data_texts(&loud).pop().unwrap();
    assert!(matches!(
        parse_data_message(&alert),
        Some(DataMessage::NoiseAlert { probe: false, .. })
    ));
    let p = pair.parent.handle(501, data_message(alert));
    assert!(has_event(&p, |e| matches!(
        e,
        SessionEvent::NoiseAlert { probe: false, .. }
    )));
}

#[test]
fn probe_is_answered_with_a_probe_alert() {
    let mut pair = Pair::verified();
    let req = data_texts(&pair.parent.handle(100, Input::RequestProbe))
        .pop()
        .unwrap();
    let reply = data_texts(&pair.baby.handle(101, data_message(req)))
        .pop()
        .unwrap();
    assert!(matches!(
        parse_data_message(&reply),
        Some(DataMessage::NoiseAlert { probe: true, .. })
    ));
}
