//! The alert sequence of a parent's noise event (`rework-noise-alerting`, design D2 and D3): the
//! channels start from the event start and the setting, the warning tone repeats and the volume
//! rises in steps. Everything is computed at the poll, so a changed setting needs no timers.

use serde::{Deserialize, Serialize};

use super::ambient::{ANSWER_LIMIT_MS, MEASURE_WINDOW_MS, Phase, StartVolumeWord};
use super::constants::{
    ALERT_DELAYS_MS, ALERT_TONE_MS, NOTIFICATION_REALERT_MS, NOTIFICATION_REALERTS, SOFT_LOUD_MS,
    SOFT_LOUD_SPAN_MS, STILL_LOUD_MS, TEST_COMPRESS_MS, VOLUME_STEP_MS, VOLUME_STEPS,
};
use super::event::{LinkEvent, emit};
use super::loud_accumulator::LoudAccumulator;
use super::state::{Link, NoiseEvent};
use super::{AlertChannel, ChannelPlan, LinkAction};

/// The parent's alert setting: when vibration and sound start. The display is always on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct AlertSetting {
    pub vibration: ChannelPlan,
    pub sound: ChannelPlan,
}

/// Why a custom setting is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum AlertSettingError {
    /// A channel is on, but none of the channels that are on starts Now.
    NoChannelNow,
    /// A delay that is not one of [`super::constants::ALERT_DELAYS_MS`], or an off channel with a delay.
    DelayNotOffered,
}

/// The five presets; "Custom" is any [`AlertSetting::custom`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum AlertPreset {
    SoundAndVibration,
    VibrateFirst,
    ScreenAndSound,
    VibrateOnly,
    ScreenOnly,
}

const ON_NOW: ChannelPlan = ChannelPlan {
    on: true,
    delay_ms: 0,
};
const OFF: ChannelPlan = ChannelPlan {
    on: false,
    delay_ms: 0,
};

impl AlertPreset {
    /// The plans of the preset (the display is always on and has no plan).
    pub fn setting(self) -> AlertSetting {
        let (vibration, sound) = match self {
            AlertPreset::SoundAndVibration => (ON_NOW, ON_NOW),
            AlertPreset::VibrateFirst => (
                ON_NOW,
                ChannelPlan {
                    on: true,
                    delay_ms: ALERT_DELAYS_MS[2],
                },
            ),
            AlertPreset::ScreenAndSound => (OFF, ON_NOW),
            AlertPreset::VibrateOnly => (ON_NOW, OFF),
            AlertPreset::ScreenOnly => (OFF, OFF),
        };
        AlertSetting { vibration, sound }
    }
}

impl AlertSetting {
    /// How long a test of this setting runs: every interval compressed to [`TEST_COMPRESS_MS`],
    /// the last step plays one more interval, then the test ends by itself.
    pub(super) fn test_length_ms(self) -> u64 {
        let sound = if self.sound.on {
            compress(self.sound.delay_ms, true) + (u64::from(VOLUME_STEPS) - 1) * TEST_COMPRESS_MS
        } else {
            0
        };
        TEST_COMPRESS_MS + sound.max(compress(self.vibration.delay_ms, true))
    }

    /// A setting without sound is risky: the parent is assumed to be awake. The platform shows
    /// the warning once per setting (design D6).
    pub fn risks(self) -> bool {
        !self.sound.on
    }
}

impl AlertSettingError {
    /// The snake_case key of the refusal.
    pub fn as_str(self) -> &'static str {
        match self {
            AlertSettingError::NoChannelNow => "no_channel_now",
            AlertSettingError::DelayNotOffered => "delay_not_offered",
        }
    }
}

impl ChannelPlan {
    fn offered(self) -> bool {
        if self.on {
            ALERT_DELAYS_MS.contains(&self.delay_ms)
        } else {
            self.delay_ms == 0
        }
    }

    fn starts_now(self) -> bool {
        self.on && self.delay_ms == 0
    }
}

impl AlertSetting {
    /// Checks a custom setting: delays only from [`super::constants::ALERT_DELAYS_MS`], and if a
    /// channel is on, one that is on starts Now. Both channels off is valid (display only).
    pub fn custom(
        vibration: ChannelPlan,
        sound: ChannelPlan,
    ) -> Result<AlertSetting, AlertSettingError> {
        if !vibration.offered() || !sound.offered() {
            return Err(AlertSettingError::DelayNotOffered);
        }
        let setting = AlertSetting { vibration, sound };
        if setting.waits_for_every_channel() {
            return Err(AlertSettingError::NoChannelNow);
        }
        Ok(setting)
    }

    /// A channel is on, but none that is on starts Now.
    fn waits_for_every_channel(self) -> bool {
        let any_on = self.vibration.on || self.sound.on;
        let any_now = self.vibration.starts_now() || self.sound.starts_now();
        any_on && !any_now
    }
}

impl Default for AlertSetting {
    /// The built-in default: "Sound and vibration", both at once.
    fn default() -> Self {
        let now = ChannelPlan {
            on: true,
            delay_ms: 0,
        };
        AlertSetting {
            vibration: now,
            sound: now,
        }
    }
}

/// A delay or step interval as a test plays it: 0 stays 0, anything else is one test interval.
fn compress(ms: u64, test: bool) -> u64 {
    if test && ms > 0 { TEST_COMPRESS_MS } else { ms }
}

/// What of the sequence a noise event already emitted; each item goes out once.
#[derive(Debug, Default, Clone)]
pub(super) struct AlertProgress {
    /// A soft alert (after a pause or inside the soft window): display and vibration at once,
    /// the sound channel waits for [`SOFT_LOUD_MS`] of loud time within [`SOFT_LOUD_SPAN_MS`].
    pub(super) soft: SoftGate,
    vibration_started: bool,
    /// The sequence clock of the sound channel, once it started.
    sound: Option<SequenceClock>,
    /// The measurement of this event; the sound starts when it is decided.
    pub(super) ambient: Phase,
    /// The local user's own test alert: it measures like a real alert and names the outcome.
    pub(super) local_test: bool,
    /// The step the audio starts at; tones and steps count on from it.
    start: u8,
    /// Tones and steps emitted so far (the next index to emit).
    tones: u8,
    steps: u8,
    /// Another parent claimed the event: tone and vibration wait for the claim's end
    /// (`multi-parent-pairings`). What came due meanwhile is held, newest only.
    silenced: bool,
    held_tone: Option<u8>,
    held_step: Option<u8>,
    /// Notification re-alerts emitted so far (the next index to emit).
    realerts: u8,
}

impl AlertProgress {
    /// A restarted alert of the same event keeps the re-alerts already used.
    pub(super) fn carry_realerts(&mut self, earlier: &AlertProgress) {
        self.realerts = earlier.realerts;
    }

    /// Another parent device claimed the event.
    pub(super) fn silence(&mut self) {
        self.silenced = true;
    }

    /// Whether another parent's claim holds this alert back.
    pub(super) fn is_silenced(&self) -> bool {
        self.silenced
    }

    /// The claim ended. Returns whether the alert was silenced.
    pub(super) fn resume(&mut self) -> bool {
        std::mem::take(&mut self.silenced)
    }
}

/// The loud time a soft alert waits for before tone and audio; a normal alert has none.
#[derive(Debug, Default, Clone)]
pub(super) struct SoftGate(Option<LoudAccumulator>);

impl SoftGate {
    pub(super) fn is_soft(&self) -> bool {
        self.0.is_some()
    }

    /// A loud report of the event.
    pub(super) fn note_loud(&mut self, now: u64) {
        if let Some(acc) = self.0.as_mut() {
            acc.report(now);
        }
    }

    /// Is there loud time enough for tone and audio? Always true for a normal alert.
    fn loud_enough(&self, now: u64) -> bool {
        self.0.as_ref().is_none_or(|acc| acc.reached(now))
    }
}

/// Time since the sound started that counts only while the noise is still loud: it freezes when
/// the last loud report is older than `STILL_LOUD_MS` and resumes from the frozen value when
/// reports return, so a quiet gap neither climbs the volume nor bursts steps on resume.
#[derive(Debug, Clone, Copy)]
struct SequenceClock {
    elapsed: u64,
    /// The core clock of the last poll.
    polled_at: u64,
    /// The end of the still-loud window as of the last poll.
    window_end: u64,
}

impl SequenceClock {
    fn started(poll: Poll) -> SequenceClock {
        SequenceClock {
            elapsed: 0,
            polled_at: poll.now,
            window_end: poll.last_loud.saturating_add(STILL_LOUD_MS),
        }
    }

    /// Counts the part of `polled_at..now` that lay inside a still-loud window: the window
    /// known at the last poll, then the one a newer report opened (from the report on, or from
    /// the old window's end when they overlap).
    fn advance(&mut self, poll: Poll) {
        let Poll { now, last_loud, .. } = poll;
        let old_end = self.window_end;
        let new_end = last_loud.saturating_add(STILL_LOUD_MS);
        self.elapsed += now.min(old_end).saturating_sub(self.polled_at);
        // Nothing counts here when the newer window ends no later than the old one.
        let from = self.polled_at.max(old_end).max(last_loud);
        self.elapsed += now.min(new_end).saturating_sub(from);
        self.window_end = old_end.max(new_end);
        self.polled_at = now;
    }
}

impl NoiseEvent {
    /// The parent acknowledged or paused: the alert chain stops. A Listen or a talk does not stop
    /// it (`one-quiet-rule` D3); see [`Self::responded`].
    pub(super) fn reacted(&self) -> bool {
        self.acked || self.pause_acked
    }

    /// The parent reacted in any way: acknowledged, paused, listened or talked. This is what the
    /// missed-alert decision, the outputs and `NoiseEnded` use.
    pub(super) fn responded(&self) -> bool {
        self.reacted() || self.listened || self.talked
    }
}

/// One poll of the alert sequence: the core clock, the last loud report and the setting.
#[derive(Debug, Clone, Copy)]
struct Poll {
    now: u64,
    last_loud: u64,
    setting: AlertSetting,
    /// A measurement may be asked for this event now (setting, permission, limiter, no test).
    ask: bool,
    /// The start step without a usable measurement.
    fixed: u8,
    /// Headphones or Bluetooth: the audio starts at the minimum step.
    off_speaker: bool,
    /// A Listen runs or a talk holds the microphone: no tone is emitted (the room audio is the
    /// sound), but the clock goes on so the tones resume at their step afterwards.
    mute: bool,
}

impl AlertProgress {
    /// Nothing emitted yet; a `soft` alert holds back tone and audio until enough loud time.
    pub(super) fn new(soft: bool) -> AlertProgress {
        AlertProgress {
            soft: SoftGate(soft.then(|| LoudAccumulator::new(SOFT_LOUD_MS, SOFT_LOUD_SPAN_MS))),
            ..Default::default()
        }
    }

    /// Offset of the next tone from the sound start: tone 0 plays at once, the later tones with
    /// their step.
    fn next_tone_offset(&self, test: bool) -> u64 {
        u64::from(self.tones - self.start) * compress(VOLUME_STEP_MS, test)
    }

    /// The audio starts after the first tone (`ALERT_TONE_MS`); step `index` from 1 on comes
    /// `index * VOLUME_STEP_MS` after the sound start.
    fn next_step_offset(&self, test: bool) -> u64 {
        match self.steps - self.start {
            0 => ALERT_TONE_MS,
            i => u64::from(i) * compress(VOLUME_STEP_MS, test),
        }
    }
}

impl NoiseEvent {
    /// Is the plan on and its delay over, counted from the event start?
    fn plan_due(&self, plan: ChannelPlan, poll: Poll) -> bool {
        plan.on
            && poll.now
                >= self
                    .started
                    .saturating_add(compress(plan.delay_ms, self.is_test()))
    }

    /// The sound has not started, its plan is due and a soft alert has loud time enough.
    fn sound_due(&self, poll: Poll) -> bool {
        self.alert.sound.is_none()
            && self.plan_due(poll.setting.sound, poll)
            && self.alert.soft.loud_enough(poll.now)
    }

    /// Starts the channels whose delay is over; only while the noise is still loud.
    fn start_due_channels(&mut self, poll: Poll, out: &mut Vec<LinkAction>) {
        let Poll { now, .. } = poll;
        if self.alert.silenced {
            return;
        }
        // Soft: vibration at once, whatever the setting says; the sound keeps its own delay.
        let setting = if self.alert.soft.is_soft() {
            AlertSetting {
                vibration: ON_NOW,
                ..poll.setting
            }
        } else {
            poll.setting
        };
        if now.saturating_sub(poll.last_loud) > STILL_LOUD_MS {
            return;
        }
        if !self.alert.vibration_started && self.plan_due(setting.vibration, poll) {
            self.alert.vibration_started = true;
            let event_id = self.id;
            let channel = AlertChannel::Vibration;
            emit(out, LinkEvent::AlertChannelDue { event_id, channel });
        }
        if self.sound_due(poll) {
            self.start_sound(poll, out);
        }
    }

    /// The sound is due: ask once for the measurement (it holds the sound back for at most
    /// `ANSWER_LIMIT_MS`) or start at the step that needs none.
    fn start_sound(&mut self, poll: Poll, out: &mut Vec<LinkAction>) {
        let Some(start) = self.sound_start_step(poll, out) else {
            return;
        };
        let start = start.min(VOLUME_STEPS - 1);
        if self.alert.local_test {
            let word = self.local_test_word();
            let event_id = self.id;
            emit(out, LinkEvent::StartVolumeTested { event_id, word });
        }
        self.alert.start = start;
        self.alert.tones = start;
        self.alert.steps = start;
        self.alert.sound = Some(SequenceClock::started(poll));
        let event_id = self.id;
        let channel = AlertChannel::Sound;
        emit(out, LinkEvent::AlertChannelDue { event_id, channel });
    }

    /// The step the sound starts at, or `None` while it waits for the measurement (asking for it
    /// on the first call).
    fn sound_start_step(&mut self, poll: Poll, out: &mut Vec<LinkAction>) -> Option<u8> {
        match self.alert.ambient {
            Phase::Idle if self.may_measure(poll) => {
                emit_measure(out);
                self.alert.ambient = Phase::Waiting { asked_at: poll.now };
                None
            }
            // A soft alert starts at the minimum step, a test or a blocked request at the fixed one.
            Phase::Idle if self.alert.soft.is_soft() || poll.off_speaker => Some(0),
            Phase::Idle => Some(poll.fixed),
            Phase::Waiting { asked_at } if poll.now.saturating_sub(asked_at) >= ANSWER_LIMIT_MS => {
                Some(poll.fixed)
            }
            Phase::Waiting { .. } => None,
            Phase::Answered(step) => Some(step.step),
        }
    }

    /// The measurement may be asked for: the parent allowed it, the alert is not soft, and it is a
    /// real alert or the local test of this very feature.
    fn may_measure(&self, poll: Poll) -> bool {
        poll.ask && !self.alert.soft.is_soft() && (!self.is_test() || self.alert.local_test)
    }

    /// What the local test alert says: the band, or that the capture gave nothing usable (no
    /// answer in time counts), or that the start is fixed because nothing was asked.
    fn local_test_word(&self) -> StartVolumeWord {
        match self.alert.ambient {
            Phase::Answered(step) => StartVolumeWord::of(step),
            Phase::Waiting { .. } => StartVolumeWord::NotWorking,
            Phase::Idle => StartVolumeWord::Fixed,
        }
    }

    /// Emits the tones and steps that are due on the sequence clock, each once.
    fn advance_sequence(&mut self, poll: Poll, out: &mut Vec<LinkAction>) {
        let Some(clock) = self.alert.sound.as_mut() else {
            return;
        };
        clock.advance(poll);
        let elapsed = clock.elapsed;
        self.advance_tones(elapsed, poll.mute, out);
        self.advance_steps(elapsed, out);
        if !self.alert.silenced && !poll.mute {
            self.emit_held(poll, out);
        }
    }

    /// The notification re-alerts that came due, from the event start and whatever the preset:
    /// each once, none while a claim silences the alert or the noise is no longer loud (a step
    /// that came due then is skipped, not replayed; `add-watch-and-assistive-alerts` D0).
    fn advance_realerts(&mut self, now: u64, last_loud: u64, out: &mut Vec<LinkAction>) {
        let age = now.saturating_sub(self.started);
        let loud = now.saturating_sub(last_loud) <= STILL_LOUD_MS;
        while self.alert.realerts < NOTIFICATION_REALERTS
            && age >= u64::from(self.alert.realerts) * NOTIFICATION_REALERT_MS
        {
            let index = self.alert.realerts;
            self.alert.realerts += 1;
            if loud && !self.alert.silenced {
                let event_id = self.id;
                emit(out, LinkEvent::NotificationRealertDue { event_id, index });
            }
        }
    }

    /// The tones that came due: emitted, or held while a claim silences the alert.
    fn advance_tones(&mut self, elapsed: u64, mute: bool, out: &mut Vec<LinkAction>) {
        let (event_id, test) = (self.id, self.is_test());
        while self.alert.tones < VOLUME_STEPS && elapsed >= self.alert.next_tone_offset(test) {
            let index = self.alert.tones;
            self.alert.tones += 1;
            if self.alert.silenced {
                self.alert.held_tone = Some(index);
            } else if !mute {
                emit(out, LinkEvent::AlertToneDue { event_id, index });
            }
        }
    }

    /// The volume steps that came due, like [`Self::advance_tones`].
    fn advance_steps(&mut self, elapsed: u64, out: &mut Vec<LinkAction>) {
        let (event_id, test) = (self.id, self.is_test());
        while self.alert.steps < VOLUME_STEPS && elapsed >= self.alert.next_step_offset(test) {
            let index = self.alert.steps;
            self.alert.steps += 1;
            if self.alert.silenced {
                self.alert.held_step = Some(index);
            } else {
                emit(out, LinkEvent::AlertVolumeStep { event_id, index });
            }
        }
    }

    /// After a claim: the newest tone and step that came due meanwhile resume the alert, if the
    /// noise is still loud (a missed tone is not replayed).
    fn emit_held(&mut self, poll: Poll, out: &mut Vec<LinkAction>) {
        let (tone, step) = (self.alert.held_tone.take(), self.alert.held_step.take());
        if poll.now.saturating_sub(poll.last_loud) > STILL_LOUD_MS {
            return;
        }
        let event_id = self.id;
        if let Some(index) = tone {
            emit(out, LinkEvent::AlertToneDue { event_id, index });
        }
        if let Some(index) = step {
            emit(out, LinkEvent::AlertVolumeStep { event_id, index });
        }
    }
}

fn emit_measure(out: &mut Vec<LinkAction>) {
    out.push(LinkAction::MeasureAmbient {
        window_ms: MEASURE_WINDOW_MS,
    });
}

impl Link {
    /// Starts due channels, repeats the tone and advances the volume step of the running event.
    /// Channels start only while the noise is still loud; tones and steps go on until a reaction,
    /// on a clock that counts only still-loud time.
    pub(super) fn alert_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        let (now, setting, policy) = (self.now, self.watch.setting, self.watch.ambient);
        let talking = self.parent_talking();
        let mute = talking || self.watch.listen_intent;
        let Some(e) = self.watch.event.as_mut().filter(|e| !e.reacted()) else {
            return;
        };
        // A test has no loud reports: it counts as loud for its whole length.
        let last_loud = if e.is_test() { now } else { e.last_loud };
        let poll = Poll {
            now,
            last_loud,
            setting,
            // Never while talk-back holds the microphone or a Listen runs (the room is the sound).
            ask: policy.may_ask(now) && !mute,
            fixed: policy.fixed,
            off_speaker: policy.off_speaker,
            mute,
        };
        e.advance_realerts(now, last_loud, out);
        let before = e.alert.ambient;
        if !talking {
            e.start_due_channels(poll, out);
        }
        e.advance_sequence(poll, out);
        let asked = matches!(
            (before, e.alert.ambient),
            (Phase::Idle, Phase::Waiting { .. })
        );
        if asked {
            self.watch.ambient.last_request = Some(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poll(now: u64, last_loud: u64) -> Poll {
        Poll {
            now,
            last_loud,
            setting: AlertSetting {
                vibration: ON_NOW,
                sound: ON_NOW,
            },
            ask: false,
            fixed: 0,
            off_speaker: false,
            mute: false,
        }
    }

    #[test]
    fn the_refusals_have_their_snake_case_keys() {
        assert_eq!(AlertSettingError::NoChannelNow.as_str(), "no_channel_now");
        assert_eq!(
            AlertSettingError::DelayNotOffered.as_str(),
            "delay_not_offered"
        );
    }

    #[test]
    fn the_sequence_clock_counts_the_window_a_newer_report_opened() {
        // Started at 0 with a report at 0: the window ends at STILL_LOUD_MS.
        let mut clock = SequenceClock::started(poll(0, 0));
        // The next report at 30 s came after a gap; polled at 35 s, 5 s of its window passed.
        clock.advance(poll(35_000, 30_000));
        assert_eq!(clock.elapsed, STILL_LOUD_MS + 5_000);
        assert_eq!(clock.window_end, 30_000 + STILL_LOUD_MS);
    }

    #[test]
    fn the_sequence_clock_freezes_when_the_reports_stop() {
        let mut clock = SequenceClock::started(poll(0, 0));
        clock.advance(poll(60_000, 0));
        assert_eq!(clock.elapsed, STILL_LOUD_MS);
        clock.advance(poll(90_000, 0));
        assert_eq!(clock.elapsed, STILL_LOUD_MS);
        assert_eq!(clock.window_end, STILL_LOUD_MS);
    }
}
