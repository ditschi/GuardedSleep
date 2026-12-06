//! A parent device for the ambient-start tests: the real `Link`, a clock that ticks every 100 ms,
//! loud reports of one noise event every 5 s and a log of every action with its time.

use super::common::*;
use crate::link::*;

const TICK_MS: u64 = 100;
const LOUD_EVERY_MS: u64 = 5_000;

pub(super) struct Scene {
    pub(super) l: Link,
    pub(super) log: Vec<(u64, LinkAction)>,
    now: u64,
    next_loud: Option<u64>,
}

/// Live-looking frames whose ambient level is `level`.
pub(super) fn live(level: f64) -> Vec<f64> {
    let mut frames = vec![level * 0.5, level];
    frames.extend(std::iter::repeat_n(level * 1.5, 8));
    frames
}

impl Scene {
    /// A parent with the adaptation on and the microphone allowed.
    pub(super) fn adapting() -> Scene {
        let mut l = parent();
        l.handle(0, LinkInput::SetAdaptStartVolume { enabled: true });
        l.handle(0, LinkInput::SetMicrophoneAllowed { allowed: true });
        Scene {
            l,
            log: Vec::new(),
            now: 0,
            next_loud: None,
        }
    }

    /// A parent with the adaptation off (the default) and the microphone allowed.
    pub(super) fn plain() -> Scene {
        let mut l = parent();
        l.handle(0, LinkInput::SetMicrophoneAllowed { allowed: true });
        Scene {
            l,
            log: Vec::new(),
            now: 0,
            next_loud: None,
        }
    }

    /// The local user asks for a test alert; the baby's answer comes with [`Scene::probe_alert`].
    pub(super) fn request_test(&mut self, t: u64) {
        self.run_to(t);
        self.input(LinkInput::RequestProbe);
    }

    /// The test alert of the baby reaches the parent at `t` (digital, no loud reports follow).
    pub(super) fn probe_alert(&mut self, t: u64) {
        self.run_to(t);
        let mut out = Vec::new();
        clocked(&mut self.l, at(t)).on_peer_message(alert_message(at(t), true), &mut out);
        self.log.extend(out.into_iter().map(|a| (t, a)));
        self.tick(t);
    }

    /// The platform's answer to a measurement request.
    pub(super) fn answer(&mut self, t: u64, frames: Vec<f64>) {
        self.run_to(t);
        self.input(LinkInput::AmbientFrames { values: frames });
        self.tick(t);
    }

    /// The start volumes the test alert named, in order.
    pub(super) fn tested(&self) -> Vec<StartVolumeWord> {
        self.log
            .iter()
            .filter_map(|(_, a)| match a {
                LinkAction::Emit {
                    event: LinkEvent::StartVolumeTested { word, .. },
                } => Some(*word),
                _ => None,
            })
            .collect()
    }

    /// The same parent, but built from an already started link.
    pub(super) fn with_link(mut l: Link) -> Scene {
        l.handle(0, LinkInput::SetAdaptStartVolume { enabled: true });
        l.handle(0, LinkInput::SetMicrophoneAllowed { allowed: true });
        Scene {
            l,
            log: Vec::new(),
            now: 0,
            next_loud: None,
        }
    }

    pub(super) fn input(&mut self, input: LinkInput) {
        let now = self.now;
        let acts = self.l.handle(now, input);
        self.log.extend(acts.into_iter().map(|a| (now, a)));
    }

    /// A noise message of the baby at `t`; the loud reports of the event go on from there.
    pub(super) fn noise(&mut self, t: u64) {
        self.run_to(t);
        self.report(t);
        self.next_loud = Some(t + LOUD_EVERY_MS);
        self.tick(t);
    }

    /// The reports stop: the noise is over.
    pub(super) fn quiet(&mut self) {
        self.next_loud = None;
    }

    fn report(&mut self, t: u64) {
        let mut out = Vec::new();
        clocked(&mut self.l, at(t)).on_peer_message(alert_message(at(t), false), &mut out);
        self.log.extend(out.into_iter().map(|a| (t, a)));
    }

    /// The baby reports loud in its heartbeat every 5 s from `from` to `to`, both included (this
    /// is what ends a pause by breakthrough).
    pub(super) fn loud_heartbeats(&mut self, from: u64, to: u64) {
        for t in (from..=to).step_by(LOUD_EVERY_MS as usize) {
            self.run_to(t);
            let mut out = Vec::new();
            clocked(&mut self.l, at(t))
                .on_peer_message(loud_heartbeat_message(at(t), false), &mut out);
            self.log.extend(out.into_iter().map(|a| (t, a)));
            self.tick(t);
        }
    }

    fn tick(&mut self, t: u64) {
        // The link is verified: every tick is a sign of life.
        self.l.outage.last_alive = Some(t);
        let acts = self.l.handle(t, LinkInput::Tick);
        self.log.extend(acts.into_iter().map(|a| (t, a)));
    }

    /// Runs to `to` ms in 100 ms ticks (and at `to` itself).
    pub(super) fn run_to(&mut self, to: u64) {
        while self.now < to {
            self.now = ((self.now / TICK_MS + 1) * TICK_MS).min(to);
            if self.next_loud.is_some_and(|due| self.now >= due) {
                self.report(self.now);
                self.next_loud = Some(self.now + LOUD_EVERY_MS);
            }
            self.tick(self.now);
        }
    }

    /// The times a measurement was requested.
    pub(super) fn requests(&self) -> Vec<u64> {
        self.times(|a| matches!(a, LinkAction::MeasureAmbient { .. }))
    }

    pub(super) fn sound_due(&self) -> Vec<u64> {
        self.times(|a| {
            matches!(
                a,
                LinkAction::Emit {
                    event: LinkEvent::AlertChannelDue {
                        channel: AlertChannel::Sound,
                        ..
                    }
                }
            )
        })
    }

    pub(super) fn vibration_due(&self) -> Vec<u64> {
        self.times(|a| {
            matches!(
                a,
                LinkAction::Emit {
                    event: LinkEvent::AlertChannelDue {
                        channel: AlertChannel::Vibration,
                        ..
                    }
                }
            )
        })
    }

    /// (time, index) of every volume step.
    pub(super) fn steps(&self) -> Vec<(u64, u8)> {
        self.indexed(|e| match e {
            LinkEvent::AlertVolumeStep { index, .. } => Some(*index),
            _ => None,
        })
    }

    /// (time, index) of every warning tone.
    pub(super) fn tones(&self) -> Vec<(u64, u8)> {
        self.indexed(|e| match e {
            LinkEvent::AlertToneDue { index, .. } => Some(*index),
            _ => None,
        })
    }

    fn times(&self, pick: impl Fn(&LinkAction) -> bool) -> Vec<u64> {
        self.log
            .iter()
            .filter(|(_, a)| pick(a))
            .map(|(t, _)| *t)
            .collect()
    }

    fn indexed(&self, pick: impl Fn(&LinkEvent) -> Option<u8>) -> Vec<(u64, u8)> {
        self.log
            .iter()
            .filter_map(|(t, a)| match a {
                LinkAction::Emit { event } => pick(event).map(|i| (*t, i)),
                _ => None,
            })
            .collect()
    }
}
