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
