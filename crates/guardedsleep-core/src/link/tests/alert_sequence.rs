//! The alert sequence: warning tone, then the live audio at volume steps, with the 90 s bound
//! (`rework-noise-alerting`, requirements "Alert sequence", "Alert volume steps" and "Reaction to
//! an alert"). Red until task 1.2: the stubs accept the setting and emit nothing.

use super::common::*;
use crate::link::constants::{ALERT_TONE_MS, FULL_VOLUME_BOUND_MS, VOLUME_STEP_MS, VOLUME_STEPS};
use crate::link::*;

/// Loud reports come this often: well inside the 13 s "still loud" window.
const LOUD_EVERY_MS: u64 = 5_000;
const TICK_MS: u64 = 500;

const NOW: ChannelPlan = ChannelPlan {
    on: true,
    delay_ms: 0,
};

fn after(delay_ms: u64) -> ChannelPlan {
    ChannelPlan { on: true, delay_ms }
}

/// A parent with the given setting and one noise event that starts at 0 and stays loud. Times
/// in `timeline` are the core clock of the input or tick that produced the event.
struct Run {
    l: Link,
    timeline: Vec<(u64, LinkEvent)>,
    next_tick: u64,
}

impl Run {
    fn new(vibration: ChannelPlan, sound: ChannelPlan) -> Run {
        let mut l = parent();
        l.handle(0, LinkInput::SetAlertSetting { vibration, sound });
        let mut run = Run {
            l,
            timeline: Vec::new(),
            next_tick: 0,
        };
        let mut out = Vec::new();
        clocked(&mut run.l, at(0)).on_peer_message(alert_message(at(0), false), &mut out);
        run.record(0, events(out));
        run
    }

    fn record(&mut self, now: u64, evs: Vec<LinkEvent>) {
        self.timeline.extend(evs.into_iter().map(|e| (now, e)));
    }

    /// Ticks every 500 ms up to `until_ms` (inclusive), with a loud report every 5 s.
    fn advance_to(&mut self, until_ms: u64) {
        let mut now = self.next_tick;
        while now <= until_ms {
            if now > 0 && now % LOUD_EVERY_MS == 0 {
                let mut out = Vec::new();
                clocked(&mut self.l, at(now))
                    .on_peer_message(loud_heartbeat_message(at(now), false), &mut out);
                self.record(now, events(out));
            }
            let evs = events(self.l.handle(now, LinkInput::Tick));
            self.record(now, evs);
            now += TICK_MS;
        }
        self.next_tick = now;
    }

    /// The `(time, index)` of every event `pick` maps to an index.
    fn times(&self, pick: impl Fn(&LinkEvent) -> Option<u64>) -> Vec<(u64, u64)> {
        self.timeline
            .iter()
            .filter_map(|(t, e)| pick(e).map(|v| (*t, v)))
            .collect()
    }

    /// The events of the alert only, for failure messages.
    fn alert_events(&self) -> Vec<&(u64, LinkEvent)> {
        let alerty = |e: &LinkEvent| {
            matches!(
                e,
                LinkEvent::NoiseAlert { .. }
                    | LinkEvent::AlertChannelDue { .. }
                    | LinkEvent::AlertToneDue { .. }
                    | LinkEvent::AlertVolumeStep { .. }
            )
        };
        self.timeline.iter().filter(|(_, e)| alerty(e)).collect()
    }

    fn steps(&self) -> Vec<(u64, u64)> {
        self.times(|e| match e {
            LinkEvent::AlertVolumeStep { index, .. } => Some(u64::from(*index)),
            _ => None,
        })
    }

    fn tones(&self) -> Vec<(u64, u64)> {
        self.times(|e| match e {
            LinkEvent::AlertToneDue { index, .. } => Some(u64::from(*index)),
            _ => None,
        })
    }

    fn channels_due(&self) -> Vec<(u64, AlertChannel)> {
        self.timeline
            .iter()
            .filter_map(|(t, e)| match e {
                LinkEvent::AlertChannelDue { channel, .. } => Some((*t, *channel)),
                _ => None,
            })
            .collect()
    }
}

#[test]
fn constants_match_the_decided_values() {
    assert_eq!(ALERT_TONE_MS, 2_000);
    assert_eq!(VOLUME_STEPS, 5);
    assert_eq!(VOLUME_STEP_MS, 20_000);
    // The last step starts within the bound, tone included.
    assert!(ALERT_TONE_MS + u64::from(VOLUME_STEPS - 1) * VOLUME_STEP_MS <= FULL_VOLUME_BOUND_MS);
}

#[test]
// spec: parent-alerts/tone-then-the-nursery
fn the_tone_plays_at_the_start_and_the_audio_follows_two_seconds_later() {
    let mut r = Run::new(NOW, NOW);
    r.advance_to(3_000);
    // Both channels start with the alert; the tone plays at 0 s, the audio starts at 2 s.
    let due = r.channels_due();
    assert!(
        due.contains(&(0, AlertChannel::Sound)),
        "{:?}",
        r.alert_events()
    );
    assert!(
        due.contains(&(0, AlertChannel::Vibration)),
        "{:?}",
        r.alert_events()
    );
    assert_eq!(r.tones().first(), Some(&(0, 0)), "{:?}", r.alert_events());
    assert_eq!(
        r.steps().first(),
        Some(&(ALERT_TONE_MS, 0)),
        "{:?}",
        r.alert_events()
    );
}

#[test]
// spec: parent-alerts/volume-rises-every-20-s
fn the_audio_steps_up_every_20_seconds_and_stays_at_step_4() {
    let mut r = Run::new(NOW, NOW);
    r.advance_to(110_000);
    assert_eq!(
        r.steps(),
        vec![
            (2_000, 0),
            (22_000, 1),
            (42_000, 2),
            (62_000, 3),
            (82_000, 4)
        ],
        "{:?}",
        r.alert_events()
    );
}

#[test]
// spec: parent-alerts/never-silent-at-the-start-failure
fn the_audio_never_starts_below_step_0() {
    // The core decides the step, the platform maps it to a gain (greater than zero and lower than
    // step 1: Android task 5.x). Here: step 0 is the first step, it comes before step 1 and no
    // step exists below it.
    let mut r = Run::new(NOW, NOW);
    r.advance_to(25_000);
    let steps = r.steps();
    assert_eq!(
        steps.first().map(|(_, i)| *i),
        Some(0),
        "{:?}",
        r.alert_events()
    );
    assert!(steps.windows(2).all(|w| w[0].1 < w[1].1), "{steps:?}");
}

#[test]
// spec: parent-alerts/full-volume-within-90-s-of-the-sound
fn a_delayed_sound_still_reaches_full_volume_82_seconds_after_it_started() {
    let mut r = Run::new(NOW, after(60_000));
    r.advance_to(150_000);
    let sound_at = r
        .channels_due()
        .iter()
        .find(|(_, c)| *c == AlertChannel::Sound)
        .map(|(t, _)| *t);
    assert_eq!(sound_at, Some(60_000), "{:?}", r.alert_events());
    let step4 = r.steps().into_iter().find(|(_, i)| *i == 4);
    assert_eq!(step4, Some((142_000, 4)), "{:?}", r.alert_events());
    assert!(142_000 - 60_000 <= FULL_VOLUME_BOUND_MS);
}

#[test]
// spec: parent-alerts/warning-tone-repeats-at-every-step
fn the_warning_tone_repeats_at_every_step_until_a_reaction() {
    let mut r = Run::new(NOW, NOW);
    r.advance_to(110_000);
    assert_eq!(
        r.tones(),
        vec![(0, 0), (22_000, 1), (42_000, 2), (62_000, 3), (82_000, 4)],
        "{:?}",
        r.alert_events()
    );
}

#[test]
// spec: parent-alerts/opening-the-app-is-no-reaction-failure
fn opening_the_app_does_not_stop_the_steps_or_the_tone() {
    let mut r = Run::new(NOW, NOW);
    r.advance_to(30_000);
    // The parent unlocks the phone and opens the app: the platform feeds a wall clock and a
    // listen state of "off", but never Listen, Pause or AcknowledgeNoise.
    r.l.handle(30_000, LinkInput::WallClock { unix_s: 1_000_000 });
    r.l.handle(30_000, LinkInput::SetListen { enabled: false });
    r.advance_to(110_000);
    let after_open = |v: Vec<(u64, u64)>| v.into_iter().filter(|(t, _)| *t > 30_000).count();
    assert_eq!(after_open(r.steps()), 3, "{:?}", r.alert_events());
    assert_eq!(after_open(r.tones()), 3, "{:?}", r.alert_events());
}
