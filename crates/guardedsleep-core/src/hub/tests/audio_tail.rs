use super::super::test_support::*;
use super::super::*;

/// The hub's microphone calls per link up to now.
fn mic_calls(actions: &[HubAction], link: u8) -> Vec<bool> {
    actions
        .iter()
        .filter_map(|a| match a {
            HubAction::SetMic { link: l, enabled } if *l == id(link) => Some(*enabled),
            _ => None,
        })
        .collect()
}

/// `ms` of one level in 100 ms steps from `*now`, with a tick each; all the actions.
fn levels(hub: &mut BabyHub, now: &mut u64, ms: u64, rms: f64) -> Vec<HubAction> {
    let mut out = Vec::new();
    for _ in 0..ms / 100 {
        *now += 100;
        out.extend(hub.handle(*now, HubInput::AudioLevel { rms }));
        out.extend(tick(hub, *now));
    }
    out
}

#[test]
fn one_tail_started_by_the_shared_gate_keeps_the_audio_open_for_both_links() {
    // spec: audio-monitoring/several-parents-share-one-tail
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    trust(&mut hub, id(1));
    let mut now = 0;
    let mut out = levels(&mut hub, &mut now, 3_000, 0.01);
    out.extend(levels(&mut hub, &mut now, 8_000, 0.9));
    for link in [0, 1] {
        assert_eq!(mic_calls(&out, link), vec![true], "link {link} opens");
    }
    // One setting for the hub: both links follow it.
    out = hub.handle(
        now,
        HubInput::Shared {
            input: crate::link::LinkInput::SetAudioTail { tail_ms: 5_000 },
        },
    );
    out.extend(levels(&mut hub, &mut now, 20_000, 0.01));
    for link in [0, 1] {
        assert_eq!(mic_calls(&out, link), vec![false], "link {link} closes");
    }
}

#[test]
fn the_noise_gate_and_the_audio_tail_are_hub_wide_and_other_inputs_stay_with_their_link() {
    // spec: audio-monitoring/several-parents-share-one-tail
    use crate::link::LinkInput;
    for input in [
        LinkInput::SetAudioTail { tail_ms: 5_000 },
        LinkInput::SetNoiseGate {
            threshold: 0.5,
            hold_ms: 5_000,
            window_ms: None,
        },
    ] {
        assert!(
            matches!(HubInput::from_link(id(1), input), HubInput::Shared { .. }),
            "shared by every link"
        );
    }
    assert!(matches!(
        HubInput::from_link(id(1), LinkInput::AcknowledgeAlarm),
        HubInput::Link { .. }
    ));
}

#[test]
fn the_microphone_path_of_a_test_tone_closes_exactly_when_the_tone_ends() {
    // spec: audio-monitoring/the-tail-never-changes-gates-or-alerts
    use crate::protocol::DataMessage;
    let mut hub = started_hub(1);
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    member_mut(&mut hub, id(0)).baby_message_for_test(DataMessage::ProbeTest { t: 1_000.0 });
    // The open call went out with the message; from here only the close is visible.
    let before = tick(&mut hub, 1_000 + crate::link::PROBE_TONE_MS - 1);
    assert!(
        mic_calls(&before, 0).is_empty(),
        "open while the tone plays"
    );
    let at_end = tick(&mut hub, 1_000 + crate::link::PROBE_TONE_MS);
    assert_eq!(mic_calls(&at_end, 0), vec![false], "closed at the end");
}
