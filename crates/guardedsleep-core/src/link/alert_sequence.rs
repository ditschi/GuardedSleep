//! The alert sequence of a parent's noise event (`rework-noise-alerting`, design D2 and D3): the
//! channels start from the event start and the setting, the warning tone repeats and the volume
//! rises in steps. Everything is computed at the poll, so a changed setting needs no timers.

use super::constants::{ALERT_TONE_MS, STILL_LOUD_MS, VOLUME_STEP_MS, VOLUME_STEPS};
use super::event::{LinkEvent, emit};
use super::state::{Link, NoiseEvent};
use super::{AlertChannel, ChannelPlan, LinkAction};

/// The parent's alert setting: when vibration and sound start. The display is always on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct AlertSetting {
    pub(super) vibration: ChannelPlan,
    pub(super) sound: ChannelPlan,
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

/// What of the sequence a noise event already emitted; each item goes out once.
#[derive(Debug, Default, Clone, Copy)]
pub(super) struct AlertProgress {
    vibration_started: bool,
    /// The core clock at which the sound channel started.
    sound_started_at: Option<u64>,
    /// Tones and steps emitted so far (the next index to emit).
    tones: u8,
    steps: u8,
}

impl NoiseEvent {
    fn reacted(&self) -> bool {
        self.acked || self.snooze_acked
    }
}

/// One poll of the alert sequence: the core clock and the parent's setting.
#[derive(Debug, Clone, Copy)]
struct Poll {
    now: u64,
    setting: AlertSetting,
}

impl AlertProgress {
    /// Offset of the next tone from the sound start: tone 0 plays at once, the later tones with
    /// their step.
    fn next_tone_offset(&self) -> u64 {
        u64::from(self.tones) * VOLUME_STEP_MS
    }

    /// The audio starts after the first tone (`ALERT_TONE_MS`); step `index` from 1 on comes
    /// `index * VOLUME_STEP_MS` after the sound start.
    fn next_step_offset(&self) -> u64 {
        match self.steps {
            0 => ALERT_TONE_MS,
            i => u64::from(i) * VOLUME_STEP_MS,
        }
    }
}

impl NoiseEvent {
    /// Is the plan on and its delay over, counted from the event start?
    fn plan_due(&self, plan: ChannelPlan, poll: Poll) -> bool {
        plan.on && poll.now >= self.started.saturating_add(plan.delay_ms)
    }

    /// Starts the channels whose delay is over; only while the noise is still loud.
    fn start_due_channels(&mut self, poll: Poll, out: &mut Vec<LinkAction>) {
        let Poll { now, setting } = poll;
        if now.saturating_sub(self.last_loud) > STILL_LOUD_MS {
            return;
        }
        if !self.alert.vibration_started && self.plan_due(setting.vibration, poll) {
            self.alert.vibration_started = true;
            let event_id = self.id;
            let channel = AlertChannel::Vibration;
            emit(out, LinkEvent::AlertChannelDue { event_id, channel });
        }
        if self.alert.sound_started_at.is_none() && self.plan_due(setting.sound, poll) {
            self.alert.sound_started_at = Some(now);
            let event_id = self.id;
            let channel = AlertChannel::Sound;
            emit(out, LinkEvent::AlertChannelDue { event_id, channel });
        }
    }

    /// Emits the tones and steps that are due since the sound started, each once.
    fn advance_sequence(&mut self, poll: Poll, out: &mut Vec<LinkAction>) {
        let Some(started) = self.alert.sound_started_at else {
            return;
        };
        let elapsed = poll.now.saturating_sub(started);
        let event_id = self.id;
        while self.alert.tones < VOLUME_STEPS && elapsed >= self.alert.next_tone_offset() {
            let index = self.alert.tones;
            self.alert.tones += 1;
            emit(out, LinkEvent::AlertToneDue { event_id, index });
        }
        while self.alert.steps < VOLUME_STEPS && elapsed >= self.alert.next_step_offset() {
            let index = self.alert.steps;
            self.alert.steps += 1;
            emit(out, LinkEvent::AlertVolumeStep { event_id, index });
        }
    }
}

impl Link {
    /// Starts due channels, repeats the tone and advances the volume step of the running event.
    /// Channels start only while the noise is still loud; tones and steps go on until a reaction.
    pub(super) fn alert_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        let poll = Poll {
            now: self.now,
            setting: self.watch.setting,
        };
        let Some(e) = self.watch.event.as_mut().filter(|e| !e.reacted()) else {
            return;
        };
        e.start_due_channels(poll, out);
        e.advance_sequence(poll, out);
    }
}
