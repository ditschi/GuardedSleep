//! Two parents on one hub with their own gate values: each link's gate starts from its own
//! configuration and decides on its own (`parent-adjusts-sensitivity`, slice 2a).

use super::super::test_support::*;
use super::super::*;
use crate::protocol::DataMessage;

/// A hub of two links, both at 0.01, with the hold times `hold_a` and `hold_b` (ms).
fn hub_with_holds(holds: [u64; 2]) -> BabyHub {
    let links = holds
        .into_iter()
        .zip(0u8..)
        .map(|(hold, i)| {
            let mut c = link_config(i);
            c.noise_threshold = 0.01;
            c.noise_hold_ms = hold;
            c
        })
        .collect();
    let mut hub = BabyHub::new(HubConfig { links }).expect("a valid hub");
    hub.handle(0, HubInput::Start { entropy: 1 });
    for i in [0, 1] {
        pin(&mut hub, id(i));
        trust(&mut hub, id(i));
    }
    hub
}

/// A loud sound from a quiet start: the time (ms into the sound) each link's alert came and the
/// event it carried.
fn alert_times(hub: &mut BabyHub, sound_ms: u64) -> [Option<(u64, Option<NoiseEventRef>)>; 2] {
    let mut now = 0;
    let mut found = [None, None];
    for step in 0..(3_000 + sound_ms) / 100 {
        now += 100;
        let rms = if step < 30 { 0.001 } else { 0.9 };
        let alerts = one_sample(hub, Sample { at: now, rms });
        for (slot, events) in found.iter_mut().zip(alerts) {
            if let Some(event) = events.first() {
                slot.get_or_insert((now - 3_000, *event));
            }
        }
    }
    found
}

/// A level of the microphone at a time.
struct Sample {
    at: u64,
    rms: f64,
}

/// One level sample and tick at `now`: the events of the noise alerts each link sent.
fn one_sample(hub: &mut BabyHub, sample: Sample) -> [Vec<Option<NoiseEventRef>>; 2] {
    let mut actions = hub.handle(sample.at, HubInput::AudioLevel { rms: sample.rms });
    actions.extend(tick(hub, sample.at));
    [0, 1].map(|i| {
        sent(&actions, id(i))
            .into_iter()
            .filter_map(|m| match m {
                DataMessage::NoiseAlert { event, .. } => Some(event),
                _ => None,
            })
            .collect()
    })
}

#[test]
fn two_parents_with_different_holds_get_their_alerts_after_their_own_hold() {
    // spec: link-supervision/two-parents-with-different-values-from-the-start
    // spec: audio-monitoring/different-hold-times
    let mut hub = hub_with_holds([3_000, 10_000]);
    assert_eq!(hub.gates[0].params_for_test().hold.as_millis(), 3_000);
    assert_eq!(hub.gates[1].params_for_test().hold.as_millis(), 10_000);
    let found = alert_times(&mut hub, 12_000);
    let at = |i: usize| found[i].map(|(t, _)| t);
    // The sample after the hold has passed raises the alert (one 100 ms step of slack).
    assert!(
        (3_000..=3_200).contains(&at(0).expect("A alerts")),
        "A: {:?}",
        at(0)
    );
    assert!(
        (10_000..=10_200).contains(&at(1).expect("B alerts")),
        "B: {:?}",
        at(1)
    );
}

#[test]
fn each_alert_carries_the_event_of_its_own_links_gate() {
    // spec: audio-monitoring/event-numbers-are-per-link
    let mut hub = hub_with_holds([3_000, 7_000]);
    let found = alert_times(&mut hub, 9_000);
    for i in 0..2u8 {
        let carried = found[usize::from(i)].expect("an alert").1;
        assert!(carried.is_some(), "link {i} names its event");
        assert_eq!(carried, hub.link_event(id(i)), "link {i}");
    }
}

#[test]
fn the_audio_ends_a_tail_after_the_last_loud_sample_whatever_the_hold_time() {
    // spec: audio-monitoring/audio-end-does-not-depend-on-the-hold-time
    let mut hub = hub_with_holds([3_000, 10_000]);
    let tail = crate::link::LinkInput::SetAudioTail { tail_ms: 2_000 };
    hub.handle(0, HubInput::Shared { input: tail });
    let mut now = 0;
    let mut closed = [None, None];
    let mut last_loud = 0;
    for step in 0..400 {
        // Quiet for 3 s, loud for 14 s (both gates open), quiet again.
        let loud = (30..170).contains(&step);
        let rms = if loud { 0.9 } else { 0.001 };
        now += 100;
        if loud {
            last_loud = now;
        }
        let mut actions = hub.handle(now, HubInput::AudioLevel { rms });
        actions.extend(tick(&mut hub, now));
        for (i, slot) in closed.iter_mut().enumerate() {
            let link = u8::try_from(i).expect("two links");
            if slot.is_none() && actions.iter().any(|a| matches!(a, HubAction::SetMic { link: l, enabled: false } if *l == id(link))) {
                *slot = Some(now);
            }
        }
    }
    for (i, at) in closed.iter().enumerate() {
        let at = at.unwrap_or_else(|| panic!("link {i} closes its audio"));
        assert!(
            (last_loud + 2_000..=last_loud + 2_300).contains(&at),
            "link {i} closed at {at}, last loud sample at {last_loud}"
        );
    }
}

/// Loud samples for `ms` from `*now`: the times each link's alert came.
fn loud_alerts(hub: &mut BabyHub, now: &mut u64, ms: u64) -> [Vec<u64>; 2] {
    let mut at = [Vec::new(), Vec::new()];
    for _ in 0..ms / 100 {
        *now += 100;
        for (slot, events) in at
            .iter_mut()
            .zip(one_sample(hub, Sample { at: *now, rms: 0.9 }))
        {
            slot.extend(events.iter().map(|_| *now));
        }
    }
    at
}

#[test]
fn a_talk_pauses_every_gate_and_every_gate_restarts_its_hold_when_it_ends() {
    // spec: link-supervision/a-talk-pauses-every-gate
    let mut hub = hub_with_holds([3_000, 3_000]);
    let mut now = 0;
    // Parent A talks: the loud level is the baby's own speaker and opens neither gate.
    hub.talk.begin_pause(crate::time::MonoMs::new(0), 0);
    let during = loud_alerts(&mut hub, &mut now, 10_000);
    assert!(
        during.iter().all(Vec::is_empty),
        "no alert during the talk: {during:?}"
    );
    // The talk ends: each gate counts its hold again from there.
    let ended = now;
    hub.talk.release_owner(0, crate::time::MonoMs::new(ended));
    let after = loud_alerts(&mut hub, &mut now, 6_000);
    for (i, times) in after.iter().enumerate() {
        let first = times.first().copied().unwrap_or_default();
        assert!(
            (ended + 3_000..=ended + 3_300).contains(&first),
            "link {i} alerts a hold after the end: {times:?}"
        );
    }
}
