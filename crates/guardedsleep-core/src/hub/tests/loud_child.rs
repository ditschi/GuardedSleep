//! `one-quiet-rule` slice 5 (red): the loud-child rule of the baby hub (D6). Parent 0 ("Anna")
//! stays with the child and holds the state; parent 1 ("Ben") is silenced and the hub counts the
//! noise event on Ben's link by Ben's own gate. At 2 min it asks Anna through
//! `child_state_result.ask` and again every 30 s; her tap (a repeated `stay`) covers 15 min from
//! the tap and 3 min without a loud report end the cover; 5 min without a tap end the state with
//! `unconfirmed`. The rule runs only with a second parent connected and only for a stay.
// aihealth: disable=primitive_obsession -- the helpers take a link number and a clock reading in ms, like the fake-clock tests they serve

use super::super::test_support::*;
use super::super::*;
use super::child_state::{T0, others, refresh, results, seen, start};
use super::remote_gate::deliver;
use crate::protocol::{ChildStateReason, DataMessage};

const SEC: u64 = 1_000;
const MIN: u64 = 60 * SEC;
/// The step of the microphone samples.
const STEP: u64 = 100;
const LOUD: f64 = 0.9;
const QUIET: f64 = 0.001;

/// Two trusted parents; Ben's gate threshold is `ben_threshold` (Anna's stays 0.12).
fn hub_with(ben_threshold: f64) -> BabyHub {
    let mut links = Vec::new();
    for (i, name) in ["Anna", "Ben"].into_iter().enumerate() {
        let mut c = link_config(u8::try_from(i).expect("small"));
        c.parent_name = name.into();
        if i == 1 {
            c.noise_threshold = ben_threshold;
        }
        links.push(c);
    }
    let mut hub = trusted_pair(links, 7);
    tick(&mut hub, 1_000);
    hub
}

/// Anna holds a `stay` from `T0`, Ben has seen it.
fn staying(ben_threshold: f64) -> BabyHub {
    let mut hub = hub_with(ben_threshold);
    deliver(&mut hub, id(0), T0, &start(1, "stay"));
    deliver(&mut hub, id(1), T0 + 100, &seen(1));
    hub
}

/// What the hub did over a run of samples.
#[derive(Default)]
struct Log {
    /// When Anna was asked (`child_state_result.ask`).
    asks: Vec<u64>,
    /// When the state ended on Ben's link, and why.
    ends: Vec<(u64, ChildStateReason)>,
    /// When Ben's link got its first full noise alarm of each event.
    ben_alarms: Vec<u64>,
}

impl Log {
    fn take(&mut self, now: u64, actions: &[HubAction]) {
        self.take_asks(now, actions);
        self.take_ends(now, actions);
        self.take_alarms(now, actions);
    }

    fn take_asks(&mut self, now: u64, actions: &[HubAction]) {
        for m in results(actions, 0) {
            if matches!(m, DataMessage::ChildStateResult { ask: true, .. }) {
                self.asks.push(now);
            }
        }
    }

    fn take_ends(&mut self, now: u64, actions: &[HubAction]) {
        for m in others(actions, 1) {
            if let DataMessage::ChildStateOther {
                mode: crate::protocol::ChildStateMode::End,
                reason: Some(r),
                ..
            } = m
            {
                self.ends.push((now, r));
            }
        }
    }

    fn take_alarms(&mut self, now: u64, actions: &[HubAction]) {
        for m in sent(actions, id(1)) {
            if matches!(
                m,
                DataMessage::NoiseAlert {
                    reopen: None,
                    probe: false,
                    ..
                }
            ) {
                self.ben_alarms.push(now);
            }
        }
    }
}

/// Samples at `level` from `from` to `to` (ms), Anna refreshing every 20 s while she holds the
/// state, and her taps (a repeated `stay`) at the times in `taps`.
fn drive(hub: &mut BabyHub, span: (u64, u64), level: f64, taps: &[u64]) -> Log {
    let mut log = Log::default();
    let mut now = span.0;
    while now < span.1 {
        now += STEP;
        let mut actions = Vec::new();
        if hub.child_state_holder() == Some(id(0)) {
            if now.is_multiple_of(20 * SEC) {
                actions.extend(deliver(hub, id(0), now, &refresh(1)));
            }
            if taps.iter().any(|t| (now - STEP..now).contains(t)) {
                actions.extend(deliver(hub, id(0), now, &start(1, "stay")));
                // Ben's device answers every relayed start, a repeat included.
                actions.extend(deliver(hub, id(1), now, &seen(1)));
            }
        }
        actions.extend(hub.handle(now, HubInput::AudioLevel { rms: level }));
        actions.extend(tick(hub, now));
        log.take(now, &actions);
    }
    log
}

/// Quiet lead-in so the gates are settled, then `drive` from there.
fn quiet_lead(hub: &mut BabyHub) -> u64 {
    let lead = T0 + 5 * SEC;
    drive(hub, (T0, lead), QUIET, &[]);
    lead
}

/// A staying hub with loud noise from the quiet lead-in for `span` ms and no tap: the hub, what it
/// did, and when Ben's gate opened.
fn untapped_loud_run(span: u64) -> (BabyHub, Log, u64) {
    let mut hub = staying(0.12);
    let l0 = quiet_lead(&mut hub);
    let log = drive(&mut hub, (l0, l0 + span), LOUD, &[]);
    let event = *log.ben_alarms.first().expect("Ben's gate opened");
    (hub, log, event)
}

#[test]
// spec: parent-alerts/the-staying-device-asks-during-long-noise
fn long_noise_asks_the_holder_2_minutes_after_the_event_starts_and_every_30_seconds() {
    let (_hub, log, event) = untapped_loud_run(4 * MIN);
    assert!(
        matches!(log.asks.first(), Some(t) if (event + 2 * MIN..=event + 2 * MIN + 500).contains(t)),
        "first ask 2 min after Ben's event at {event}: {:?}",
        log.asks
    );
    let gaps: Vec<u64> = log.asks.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(
        !gaps.is_empty() && gaps.iter().all(|g| (30 * SEC..=30 * SEC + 500).contains(g)),
        "then every 30 s: {:?}",
        log.asks
    );
}

#[test]
// spec: parent-alerts/no-answer-alerts-the-other-parent
fn no_tap_for_5_minutes_ends_the_state_as_unconfirmed_and_ben_alerts_at_once() {
    let (hub, log, event) = untapped_loud_run(6 * MIN);
    assert!(
        matches!(&log.ends[..], [(t, ChildStateReason::Unconfirmed)]
            if (event + 5 * MIN..=event + 5 * MIN + 500).contains(t)),
        "end 5 min after the event at {event}: {:?}",
        log.ends
    );
    assert_eq!(hub.child_state_holder(), None, "the hub holds nothing");
}

#[test]
// spec: parent-alerts/a-tap-covers-15-minutes
fn a_tap_covers_15_minutes_then_asks_after_2_and_ends_after_5_more() {
    let mut hub = staying(0.12);
    let l0 = quiet_lead(&mut hub);
    let tap = l0 + 190 * SEC;
    let log = drive(&mut hub, (l0, tap + 21 * MIN), LOUD, &[tap]);
    let cover_end = tap + 15 * MIN;
    let after_tap: Vec<u64> = log.asks.iter().copied().filter(|t| *t > tap).collect();
    assert!(
        matches!(after_tap.first(), Some(t) if (cover_end + 2 * MIN..=cover_end + 2 * MIN + 1_000).contains(t)),
        "no ask under the cover, the next 2 min after it: {after_tap:?}"
    );
    assert!(
        matches!(&log.ends[..], [(t, ChildStateReason::Unconfirmed)]
            if (cover_end + 5 * MIN..=cover_end + 5 * MIN + 1_000).contains(t)),
        "end 5 min after the cover: {:?}",
        log.ends
    );
}

#[test]
// spec: parent-alerts/quiet-ends-the-cover-early
fn three_minutes_of_quiet_end_the_cover_and_the_count_starts_again() {
    let mut hub = staying(0.12);
    let l0 = quiet_lead(&mut hub);
    let tap = l0 + 190 * SEC;
    let first = drive(&mut hub, (l0, tap + 3 * SEC), LOUD, &[tap]);
    assert!(!first.asks.is_empty(), "the first episode asked");
    let quiet_to = tap + 3 * SEC + 6 * MIN;
    let quiet = drive(&mut hub, (tap + 3 * SEC, quiet_to), QUIET, &[]);
    assert!(quiet.asks.is_empty(), "quiet asks nothing");
    let again = drive(&mut hub, (quiet_to, quiet_to + 6 * MIN), LOUD, &[]);
    let event = *again.ben_alarms.first().expect("a new event on Ben's link");
    assert!(
        matches!(again.asks.first(), Some(t) if (event + 2 * MIN..=event + 2 * MIN + 500).contains(t)),
        "the cover is gone: asked 2 min after the new event at {event}: {:?}",
        again.asks
    );
    assert!(
        matches!(&again.ends[..], [(t, ChildStateReason::Unconfirmed)]
            if (event + 5 * MIN..=event + 5 * MIN + 500).contains(t)),
        "{:?}",
        again.ends
    );
}

#[test]
// spec: parent-alerts/confirmations-have-no-upper-limit
fn a_parent_who_taps_every_time_keeps_the_state_through_40_minutes_of_noise() {
    let mut hub = staying(0.12);
    let l0 = quiet_lead(&mut hub);
    let mut log = Log::default();
    let mut from = l0;
    let to = l0 + 40 * MIN;
    while from < to {
        // She taps 5 s after every question; a run ends at its first ask.
        let step = drive(&mut hub, (from, (from + MIN).min(to)), LOUD, &[]);
        from = (from + MIN).min(to);
        if !step.asks.is_empty() {
            log.asks.extend(step.asks);
            drive(&mut hub, (from, from + 5 * SEC), LOUD, &[from + SEC]);
            from += 5 * SEC;
        }
        log.ends.extend(step.ends);
    }
    assert!(log.asks.len() >= 2, "asked more than once: {:?}", log.asks);
    assert!(log.ends.is_empty(), "no end while she taps");
    assert_eq!(hub.child_state_holder(), Some(id(0)));
}

#[test]
// spec: parent-alerts/short-crying-wakes-nobody-failure
fn crying_under_2_minutes_asks_nothing_and_ends_nothing() {
    let mut hub = staying(0.12);
    let mut now = quiet_lead(&mut hub);
    let mut all = Log::default();
    for _ in 0..8 {
        let loud = drive(&mut hub, (now, now + 90 * SEC), LOUD, &[]);
        let calm = drive(&mut hub, (now + 90 * SEC, now + 5 * MIN), QUIET, &[]);
        all.asks.extend(loud.asks.into_iter().chain(calm.asks));
        all.ends.extend(loud.ends.into_iter().chain(calm.ends));
        now += 5 * MIN;
    }
    assert!(all.asks.is_empty());
    assert!(all.ends.is_empty());
}

#[test]
// spec: parent-alerts/the-silenced-parent-s-own-gate-counts
fn the_count_follows_the_silenced_parent_s_gate_not_the_holder_s() {
    // Ben's threshold is 0.4: 0.2 opens Anna's gate (0.12) but not his.
    let mut hub = staying(0.4);
    let l0 = quiet_lead(&mut hub);
    let soft = drive(&mut hub, (l0, l0 + MIN), 0.2, &[]);
    assert!(soft.ben_alarms.is_empty(), "Ben's gate stays closed");
    let loud = drive(&mut hub, (l0 + MIN, l0 + 4 * MIN), LOUD, &[]);
    let event = *loud.ben_alarms.first().expect("Ben's gate opened");
    assert!(
        matches!(loud.asks.first(), Some(t) if (event + 2 * MIN..=event + 2 * MIN + 500).contains(t)),
        "asked 2 min after Ben's event at {event}, not after Anna's: {:?}",
        loud.asks
    );
}

#[test]
// spec: parent-alerts/no-loud-child-rule-with-one-parent-device
fn with_one_parent_device_the_rule_never_asks_and_never_ends() {
    let mut hub = staying(0.12);
    lose(&mut hub, id(1));
    let l0 = quiet_lead(&mut hub);
    let log = drive(&mut hub, (l0, l0 + 20 * MIN), LOUD, &[]);
    assert!(log.asks.is_empty());
    assert!(log.ends.is_empty());
    assert_eq!(hub.child_state_holder(), Some(id(0)));
}

#[test]
// spec: parent-alerts/the-staying-device-asks-during-long-noise
fn a_visit_has_no_loud_child_rule() {
    let mut hub = hub_with(0.12);
    deliver(&mut hub, id(0), T0, &start(1, "visit"));
    deliver(&mut hub, id(1), T0 + 100, &seen(1));
    let l0 = quiet_lead(&mut hub);
    // Anna answers the visit's own 30 minute question with a repeated visit; here only 10 min.
    let log = drive(&mut hub, (l0, l0 + 10 * MIN), LOUD, &[]);
    assert!(log.asks.is_empty());
    assert!(log.ends.is_empty());
}

// spec: parent-alerts/no-answer-alerts-the-other-parent
#[test]
fn a_visit_that_turns_into_a_stay_is_not_a_tap_and_noise_ends_it_after_5_minutes() {
    let mut hub = hub_with(0.12);
    deliver(&mut hub, id(0), T0, &start(1, "visit"));
    deliver(&mut hub, id(1), T0 + 100, &seen(1));
    deliver(&mut hub, id(0), T0 + 1_000, &start(1, "stay"));
    deliver(&mut hub, id(1), T0 + 1_100, &seen(1));
    let l0 = quiet_lead(&mut hub);
    let log = drive(&mut hub, (l0, l0 + 6 * MIN), LOUD, &[]);
    assert!(
        matches!(&log.ends[..], [(_, ChildStateReason::Unconfirmed)]),
        "no tap covered the noise: {:?}",
        log.ends
    );
}

// spec: parent-alerts/quiet-ends-the-cover-early
#[test]
fn under_3_minutes_of_quiet_leave_the_cover_in_place() {
    let mut hub = staying(0.12);
    let l0 = quiet_lead(&mut hub);
    let tap = l0 + 10 * SEC;
    drive(&mut hub, (l0, tap + 3 * SEC), LOUD, &[tap]);
    let quiet_to = tap + 3 * SEC + 170 * SEC;
    let quiet = drive(&mut hub, (tap + 3 * SEC, quiet_to), QUIET, &[]);
    assert!(quiet.asks.is_empty());
    let again = drive(&mut hub, (quiet_to, quiet_to + 7 * MIN), LOUD, &[]);
    assert!(
        again.asks.is_empty(),
        "the tap still covers: {:?}",
        again.asks
    );
    assert!(again.ends.is_empty(), "{:?}", again.ends);
}

// spec: parent-alerts/the-staying-device-asks-during-long-noise
#[test]
fn a_sample_older_than_3_seconds_no_longer_counts_as_the_baby_hearing_noise() {
    // The last loud sample is at S; the 2 minute mark of the noise passes after it, so only a
    // fresh sample can still let the hub ask.
    let asked_after = |gap: u64| {
        let mut hub = staying(0.12);
        let l0 = quiet_lead(&mut hub);
        let first = drive(&mut hub, (l0, l0 + 30 * SEC), LOUD, &[]);
        let event = *first.ben_alarms.first().expect("Ben's gate opened");
        let last = event + 2 * MIN - 1_000;
        let more = drive(&mut hub, (l0 + 30 * SEC, last), LOUD, &[]);
        assert!(first.asks.is_empty() && more.asks.is_empty(), "too early");
        let mut log = Log::default();
        let now = last + gap;
        let actions = tick(&mut hub, now);
        log.take(now, &actions);
        !log.asks.is_empty()
    };
    assert!(asked_after(2_999), "a 2.999 s old sample is fresh");
    assert!(!asked_after(3_000), "a 3 s old sample is stale");
}
