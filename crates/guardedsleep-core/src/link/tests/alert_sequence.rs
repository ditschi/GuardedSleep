//! The alert sequence: warning tone, then the live audio at volume steps, with the 90 s bound
//! (`rework-noise-alerting`, requirements "Alert sequence", "Alert volume steps" and "Reaction to
//! an alert"). Red until task 1.2: the stubs accept the setting and emit nothing.

use super::common::*;
use crate::link::constants::{
    ALERT_DELAYS_MS, ALERT_TONE_MS, FULL_VOLUME_BOUND_MS, VOLUME_STEP_MS, VOLUME_STEPS,
};
use crate::link::*;
use crate::time::MonoMs;

/// Loud reports come this often: well inside the 13 s "still loud" window.
const LOUD_EVERY_MS: u64 = 5_000;
const TICK_MS: u64 = 500;

pub(super) const AFTER_30: ChannelPlan = ChannelPlan {
    on: true,
    delay_ms: 30_000,
};
pub(super) const AFTER_60: ChannelPlan = ChannelPlan {
    on: true,
    delay_ms: 60_000,
};

pub(super) const NOW: ChannelPlan = ChannelPlan {
    on: true,
    delay_ms: 0,
};

/// A parent with the given setting and one noise event that starts at 0 and stays loud. Times
/// in `timeline` are the core clock of the input or tick that produced the event.
pub(super) struct Run {
    pub(super) l: Link,
    pub(super) timeline: Vec<(u64, LinkEvent)>,
    next_tick: u64,
    /// Loud reports stop after this time (the noise has stopped).
    pub(super) loud_until: u64,
    loud_every: u64,
    /// The link is verified: every tick is a sign of life, so the connection level stays 0. Set
    /// it to false to let the level climb as it does on a link that never connected.
    pub(super) connected: bool,
    /// The baby also sends a quiet heartbeat this often (from the first interval on).
    quiet_every: Option<u64>,
}

impl Run {
    pub(super) fn new(vibration: ChannelPlan, sound: ChannelPlan) -> Run {
        Run::after_settings(&[(vibration, sound)])
    }

    /// The settings are sent in order before the noise event starts.
    pub(super) fn after_settings(settings: &[(ChannelPlan, ChannelPlan)]) -> Run {
        let mut run = Run::quiet(settings);
        run.loud_until = u64::MAX;
        run.noise_alert_at(at(0));
        run
    }

    /// The settings are sent in order; no noise yet and no loud reports until `noise_alert_at`.
    pub(super) fn quiet(settings: &[(ChannelPlan, ChannelPlan)]) -> Run {
        let mut l = parent();
        for &(vibration, sound) in settings {
            l.handle(0, LinkInput::SetAlertSetting { vibration, sound });
        }
        Run {
            l,
            timeline: Vec::new(),
            next_tick: 0,
            loud_until: 0,
            loud_every: LOUD_EVERY_MS,
            connected: true,
            quiet_every: None,
        }
    }

    /// The baby's noise alert arrives at `now`.
    pub(super) fn noise_alert_at(&mut self, now: MonoMs) {
        // The link clock never runs backwards: tick up to just before the report first.
        if let Some(before) = now.as_millis().checked_sub(1) {
            self.advance_to(before);
        }
        let mut out = Vec::new();
        clocked(&mut self.l, now).on_peer_message(alert_message(now, false), &mut out);
        self.record(now.as_millis(), events(out));
    }

    /// Runs to `now`, then feeds `input` and records its events.
    pub(super) fn input_at(&mut self, now: MonoMs, input: LinkInput) {
        self.advance_to(now.as_millis());
        let evs = events(self.l.handle(now.as_millis(), input));
        self.record(now.as_millis(), evs);
    }

    fn record(&mut self, now: u64, evs: Vec<LinkEvent>) {
        self.timeline.extend(evs.into_iter().map(|e| (now, e)));
    }

    fn loud_report_at(&self, now: u64) -> bool {
        let in_noise = now > 0 && now <= self.loud_until;
        in_noise && now.is_multiple_of(self.loud_every)
    }

    /// From now on the baby sends a quiet heartbeat every 10 s when no loud report is due.
    pub(super) fn quiet_reports_every_10_s(&mut self) {
        self.quiet_every = Some(10_000);
    }

    fn quiet_report_at(&self, now: u64) -> bool {
        let due = self
            .quiet_every
            .is_some_and(|e| now > 0 && now.is_multiple_of(e));
        due && !self.loud_report_at(now)
    }

    /// Ticks every 500 ms up to `until_ms` (inclusive), with a loud report every 5 s.
    pub(super) fn advance_to(&mut self, until_ms: u64) {
        let mut now = self.next_tick;
        while now <= until_ms {
            if self.connected {
                self.l.outage.last_alive = Some(now);
            }
            if self.quiet_report_at(now) {
                let mut out = Vec::new();
                clocked(&mut self.l, at(now))
                    .on_peer_message(quiet_heartbeat_message(at(now)), &mut out);
                self.record(now, events(out));
            }
            if self.loud_report_at(now) {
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
    pub(super) fn alert_events(&self) -> Vec<&(u64, LinkEvent)> {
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

    pub(super) fn steps(&self) -> Vec<(u64, u64)> {
        self.times(|e| match e {
            LinkEvent::AlertVolumeStep { index, .. } => Some(u64::from(*index)),
            _ => None,
        })
    }

    /// The volume steps so far are exactly `expected`, as (time, index).
    pub(super) fn assert_steps(&self, expected: &[(u64, u64)]) {
        assert_eq!(self.steps(), expected, "{:?}", self.alert_events());
    }

    pub(super) fn tones(&self) -> Vec<(u64, u64)> {
        self.times(|e| match e {
            LinkEvent::AlertToneDue { index, .. } => Some(u64::from(*index)),
            _ => None,
        })
    }

    pub(super) fn channels_due(&self) -> Vec<(u64, AlertChannel)> {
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
    // The last step starts within the bound.
    assert!(u64::from(VOLUME_STEPS - 1) * VOLUME_STEP_MS <= FULL_VOLUME_BOUND_MS);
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
    r.assert_steps(&[
        (2_000, 0),
        (20_000, 1),
        (40_000, 2),
        (60_000, 3),
        (80_000, 4),
    ]);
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
fn a_delayed_sound_still_reaches_full_volume_80_seconds_after_it_started() {
    let mut r = Run::new(NOW, AFTER_60);
    r.advance_to(150_000);
    let sound_at = r
        .channels_due()
        .iter()
        .find(|(_, c)| *c == AlertChannel::Sound)
        .map(|(t, _)| *t);
    assert_eq!(sound_at, Some(60_000), "{:?}", r.alert_events());
    let step4 = r.steps().into_iter().find(|(_, i)| *i == 4);
    assert_eq!(step4, Some((140_000, 4)), "{:?}", r.alert_events());
    const { assert!(140_000 - 60_000 <= FULL_VOLUME_BOUND_MS) };
}

#[test]
// spec: parent-alerts/warning-tone-repeats-at-every-step
fn the_warning_tone_repeats_at_every_step_until_a_reaction() {
    let mut r = Run::new(NOW, NOW);
    r.advance_to(110_000);
    assert_eq!(
        r.tones(),
        vec![(0, 0), (20_000, 1), (40_000, 2), (60_000, 3), (80_000, 4)],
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

fn assert_no_tone_and_no_audio(r: &Run) {
    assert!(r.tones().is_empty(), "{:?}", r.alert_events());
    assert!(r.steps().is_empty(), "{:?}", r.alert_events());
}

/// The parent taps Listen at 30 s (it runs to 90 s); the run goes on to 130 s.
fn listen_at_30_s(r: &mut Run) {
    r.advance_to(30_000);
    r.l.handle(30_000, LinkInput::SetListen { enabled: true });
    r.advance_to(130_000);
}

fn tones_while_listening(r: &Run) -> Vec<(u64, u64)> {
    r.tones()
        .into_iter()
        .filter(|(t, _)| (30_000..90_000).contains(t))
        .collect()
}

#[test]
// spec: parent-alerts/noise-during-listen-alerts-at-once
fn listening_before_the_delayed_sound_plays_no_tone_during_the_listen() {
    let mut r = Run::after_settings(&[(NOW, AFTER_60)]);
    listen_at_30_s(&mut r);
    assert!(
        tones_while_listening(&r).is_empty(),
        "{:?}",
        r.alert_events()
    );
}

#[test]
// spec: parent-alerts/noise-during-listen-alerts-at-once
fn listening_during_the_ramp_plays_no_tone_and_the_alert_goes_on_after_it() {
    let mut r = Run::new(NOW, NOW);
    listen_at_30_s(&mut r);
    assert!(
        tones_while_listening(&r).is_empty(),
        "{:?}",
        r.alert_events()
    );
    let before: Vec<_> = r.tones().into_iter().filter(|(t, _)| *t < 30_000).collect();
    assert_eq!(before, vec![(0, 0), (20_000, 1)], "{:?}", r.alert_events());
}

fn noise_alert(r: &Run) -> Option<(u64, bool)> {
    r.timeline.iter().find_map(|(_, e)| match e {
        LinkEvent::NoiseAlert {
            event_id,
            continued,
            probe: false,
            ..
        } => Some((*event_id, *continued)),
        _ => None,
    })
}

#[test]
// spec: parent-alerts/phone-locked-in-a-pocket
fn sound_and_vibration_start_together_with_the_alert_and_the_audio_follows_the_tone() {
    // The core part of the scenario: the display alert (`NoiseAlert`), the vibration and the
    // sound channel start at once, then the tone and the audio. The lock screen is the
    // platform's (Android DSL, task 5.x).
    let mut r = Run::new(NOW, NOW);
    r.advance_to(3_000);
    assert!(
        matches!(noise_alert(&r), Some((_, false))),
        "{:?}",
        r.alert_events()
    );
    let due = r.channels_due();
    assert_eq!(
        due,
        vec![(0, AlertChannel::Vibration), (0, AlertChannel::Sound)],
        "{:?}",
        r.alert_events()
    );
    assert_eq!(r.tones(), vec![(0, 0)], "{:?}", r.alert_events());
    assert_eq!(
        r.steps(),
        vec![(ALERT_TONE_MS, 0)],
        "{:?}",
        r.alert_events()
    );
}

#[test]
// spec: parent-alerts/back-to-normal-during-an-event
fn switching_to_sound_and_vibration_mid_event_plays_the_tone_at_once_and_the_audio_2_s_later() {
    let vibrate_only = AlertPreset::VibrateOnly.setting();
    let mut r = Run::new(vibrate_only.vibration, vibrate_only.sound);
    r.advance_to(39_000);
    assert!(
        r.tones().is_empty() && r.steps().is_empty(),
        "{:?}",
        r.alert_events()
    );
    let normal = AlertPreset::SoundAndVibration.setting();
    r.input_at(
        at(40_000),
        LinkInput::SetAlertSetting {
            vibration: normal.vibration,
            sound: normal.sound,
        },
    );
    r.advance_to(43_000);
    assert_eq!(
        r.tones().first(),
        Some(&(40_000, 0)),
        "{:?}",
        r.alert_events()
    );
    assert_eq!(
        r.steps().first(),
        Some(&(40_000 + ALERT_TONE_MS, 0)),
        "{:?}",
        r.alert_events()
    );
}

#[test]
// spec: parent-alerts/delayed-channel-skipped-after-the-noise-stopped-failure
fn a_delayed_sound_is_skipped_when_the_noise_stopped_before_it_was_due() {
    let mut r = Run::new(NOW, AFTER_60);
    r.loud_until = 20_000;
    r.advance_to(130_000);
    // At 60 s the last loud report is 40 s old, over the 13 s window: no tone, no audio, ever.
    assert_eq!(
        r.channels_due(),
        vec![(0, AlertChannel::Vibration)],
        "{:?}",
        r.alert_events()
    );
    assert_no_tone_and_no_audio(&r);
}

#[test]
// spec: parent-alerts/baby-fusses-again-after-a-minute
fn a_returning_noise_continues_the_event_at_the_step_it_had_reached() {
    // Noise stops at 45 s: step 2 (40 s) is reached, the still-loud window closes at 58 s before
    // step 3, so the sequence clock freezes there. The platform resumes the audio at the last
    // `AlertVolumeStep`; the noise returning at 110 s continues the same event (`continued`,
    // which is what makes the platform vibrate once and show no new full-screen alert).
    let mut r = Run::new(NOW, NOW);
    r.loud_until = 45_000;
    r.advance_to(109_500);
    let top = r.steps().iter().map(|(_, i)| *i).max();
    assert_eq!(top, Some(2), "{:?}", r.alert_events());
    let first_id = noise_alert(&r).map(|(id, _)| id);
    let mut out = Vec::new();
    clocked(&mut r.l, at(110_000)).on_peer_message(alert_message(at(110_000), false), &mut out);
    let back = events(out);
    let again = back.iter().find_map(|e| match e {
        LinkEvent::NoiseAlert {
            event_id,
            continued,
            ..
        } => Some((*event_id, *continued)),
        _ => None,
    });
    assert_eq!(again, first_id.map(|id| (id, true)), "{back:?}");
    r.record(110_000, back);
    r.loud_until = u64::MAX;
    r.advance_to(111_500);
    assert_eq!(r.channels_due().len(), 2, "{:?}", r.alert_events());
    assert_eq!(r.steps().iter().map(|(_, i)| *i).max(), Some(2));
    // The sequence clock froze at 58 s when the still-loud window closed (45 s of noise + 13 s),
    // and step 3 is due at 60 s of sequence time: it follows 2 s after the return at 110 s, as one
    // step, not a burst of the steps missed meanwhile. The spec does not fix this offset.
    r.advance_to(125_000);
    let later: Vec<_> = r
        .steps()
        .into_iter()
        .filter(|(t, _)| *t >= 110_000)
        .collect();
    assert_eq!(later, vec![(112_000, 3)], "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/volume-rises-every-20-s
fn continuous_noise_with_reports_every_10_seconds_does_not_stall_the_steps() {
    let mut r = Run::new(NOW, NOW);
    r.loud_every = 10_000;
    r.advance_to(90_000);
    assert_eq!(
        r.steps().last(),
        Some(&(80_000, 4)),
        "{:?}",
        r.alert_events()
    );
    assert_eq!(r.steps().len(), 5, "{:?}", r.alert_events());
}

const OFF: ChannelPlan = ChannelPlan {
    on: false,
    delay_ms: 0,
};

/// What a setting makes the parent do until `until_ms`: `(time, channel)` starts, `(time, index)`
/// tones and `(time, index)` steps. The screen alert is always there, once, at 0 s.
struct Plays<'a> {
    until_ms: u64,
    channels: &'a [(u64, AlertChannel)],
    tones: &'a [(u64, u64)],
    steps: &'a [(u64, u64)],
}

fn assert_plays(s: AlertSetting, want: Plays) {
    let mut r = Run::new(s.vibration, s.sound);
    r.advance_to(want.until_ms);
    let shown = format!("{:?}", r.alert_events());
    let screen = r
        .timeline
        .iter()
        .filter(|(t, e)| *t == 0 && matches!(e, LinkEvent::NoiseAlert { .. }));
    assert_eq!(screen.count(), 1, "{shown}");
    assert_eq!(r.channels_due(), want.channels, "{shown}");
    assert_eq!(r.tones(), want.tones, "{shown}");
    assert_eq!(r.steps(), want.steps, "{shown}");
}

const VIB: AlertChannel = AlertChannel::Vibration;
const SND: AlertChannel = AlertChannel::Sound;
const AT_ONCE: Plays = Plays {
    until_ms: 3_000,
    channels: &[(0, VIB), (0, SND)],
    tones: &[(0, 0)],
    steps: &[(2_000, 0)],
};
const AFTER_60_S: Plays = Plays {
    until_ms: 65_000,
    channels: &[(0, VIB), (60_000, SND)],
    tones: &[(60_000, 0)],
    steps: &[(62_000, 0)],
};
const AFTER_30_S: Plays = Plays {
    until_ms: 35_000,
    channels: &[(0, VIB), (30_000, SND)],
    tones: &[(30_000, 0)],
    steps: &[(32_000, 0)],
};
const NOTHING: Plays = Plays {
    until_ms: 130_000,
    channels: &[],
    tones: &[],
    steps: &[],
};

#[test]
// spec: parent-alerts/sound-and-vibration-starts-everything-at-once
fn sound_and_vibration_starts_screen_vibration_and_tone_at_0_and_the_audio_at_2_s() {
    assert_plays(AlertPreset::SoundAndVibration.setting(), AT_ONCE);
}

#[test]
// spec: parent-alerts/vibrate-first-sound-after-1-minute
fn vibrate_first_vibrates_at_0_and_the_tone_comes_at_60_s_with_the_audio_at_62_s() {
    assert_plays(AlertPreset::VibrateFirst.setting(), AFTER_60_S);
}

#[test]
// spec: parent-alerts/screen-and-sound-without-vibration
fn screen_and_sound_plays_the_tone_at_0_and_never_vibrates() {
    let want = Plays {
        channels: &[(0, SND)],
        ..AT_ONCE
    };
    assert_plays(AlertPreset::ScreenAndSound.setting(), want);
}

#[test]
// spec: parent-alerts/vibrate-only
fn vibrate_only_vibrates_at_0_and_plays_nothing_at_any_time() {
    let want = Plays {
        channels: &[(0, VIB)],
        ..NOTHING
    };
    assert_plays(AlertPreset::VibrateOnly.setting(), want);
}

#[test]
// spec: parent-alerts/screen-only
fn screen_only_shows_the_alert_and_starts_no_channel() {
    assert_plays(AlertPreset::ScreenOnly.setting(), NOTHING);
}

#[test]
// spec: parent-alerts/custom-sound-after-30-s
fn a_custom_sound_after_30_s_plays_the_tone_at_30_s_and_the_audio_at_32_s() {
    let s = AlertSetting::custom(NOW, AFTER_30).expect("a valid custom setting");
    assert_plays(s, AFTER_30_S);
}

#[test]
// spec: parent-alerts/both-delayed-is-refused-failure
fn a_setting_with_every_channel_that_is_on_delayed_is_refused_and_changes_nothing() {
    assert_eq!(
        AlertSetting::custom(AFTER_30, AFTER_60),
        Err(AlertSettingError::NoChannelNow)
    );
    // A delayed channel next to an off one has no channel that starts Now either.
    assert_eq!(
        AlertSetting::custom(AFTER_30, OFF),
        Err(AlertSettingError::NoChannelNow)
    );
    assert!(AlertSetting::custom(NOW, AFTER_60).is_ok());
    // The input refuses it silently (no event): the active setting stays, here vibration and
    // sound at once, so both channels start at 0 s.
    let mut r = Run::after_settings(&[(NOW, NOW), (AFTER_30, AFTER_60)]);
    r.advance_to(1_000);
    assert_eq!(
        r.channels_due(),
        vec![(0, AlertChannel::Vibration), (0, AlertChannel::Sound)],
        "{:?}",
        r.alert_events()
    );
}

#[test]
// spec: parent-alerts/no-delay-beyond-1-minute
fn a_custom_channel_offers_off_now_30_s_and_1_minute_and_nothing_else() {
    assert_eq!(ALERT_DELAYS_MS, [0, 30_000, 60_000]);
    for delay in ALERT_DELAYS_MS {
        assert!(
            AlertSetting::custom(
                NOW,
                ChannelPlan {
                    on: true,
                    delay_ms: delay
                }
            )
            .is_ok(),
            "{delay}"
        );
    }
    assert_eq!(AlertSetting::custom(NOW, OFF).map(|s| s.sound), Ok(OFF));
    for delay in [45_000, 61_000, 90_000, 120_000] {
        assert_eq!(
            AlertSetting::custom(
                NOW,
                ChannelPlan {
                    on: true,
                    delay_ms: delay
                }
            ),
            Err(AlertSettingError::DelayNotOffered),
            "{delay}"
        );
    }
    // Refused by the input too: the sound stays at once.
    let mut r = Run::after_settings(&[
        (NOW, NOW),
        (
            NOW,
            ChannelPlan {
                on: true,
                delay_ms: 90_000,
            },
        ),
    ]);
    r.advance_to(1_000);
    assert!(
        r.channels_due().contains(&(0, AlertChannel::Sound)),
        "{:?}",
        r.alert_events()
    );
}
