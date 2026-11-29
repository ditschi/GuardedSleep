//! The parent's noise event and the controls that act on it: listening, snoozing, the
//! escalation delay and the acknowledgement.

use super::action::LinkAction;
use super::constants::{MIN_NOISE_ESCALATION_MS, NOISE_EVENT_QUIET_MS, NOISE_RECENT_MS};
use super::event::LinkEvent;
use super::state::{Link, NoiseEvent};
use super::*;
use crate::protocol::{DataMessage, Role};

impl NoiseEvent {
    /// Nobody reacted to the event yet and it has not raised `noise_escalated`.
    fn awaits_escalation(&self) -> bool {
        if self.acked || self.snooze_acked {
            return false;
        }
        !self.escalated
    }
}

impl Link {
    /// A non-probe noise alert starts a noise event, or continues the running one.
    pub(super) fn on_noise_alert(&mut self, snoozed: bool) {
        let now = self.now;
        match self.watch.event.as_mut() {
            Some(e) if now.saturating_sub(e.last_loud) < NOISE_EVENT_QUIET_MS => {
                e.last_loud = now;
                e.snooze_acked |= snoozed;
            }
            _ => {
                self.watch.event = Some(NoiseEvent {
                    started: now,
                    last_loud: now,
                    // Already listening: the parent is on it.
                    acked: self.watch.listen_intent,
                    snooze_acked: snoozed,
                    escalated: false,
                });
            }
        }
    }

    /// The snooze ended or was cleared during a noise event: a still loud event starts over
    /// unacknowledged (the full alert starts then), a quiet one is over.
    pub(super) fn restart_snoozed_noise_event(&mut self) {
        let now = self.now;
        let recent = NOISE_RECENT_MS + self.cfg.heartbeat_interval_ms;
        let Some(e) = self.watch.event.as_mut() else {
            return;
        };
        if !e.snooze_acked {
            return;
        }
        if now.saturating_sub(e.last_loud) <= recent {
            *e = NoiseEvent {
                started: now,
                last_loud: e.last_loud,
                acked: self.watch.listen_intent,
                snooze_acked: false,
                escalated: false,
            };
        } else {
            self.watch.event = None;
        }
    }

    pub(super) fn snooze_active(&self) -> bool {
        self.watch
            .snooze_until
            .is_some_and(|until| self.now < until)
    }

    /// Ends a quiet event, restarts one whose snooze is over and raises `noise_escalated`.
    pub(super) fn noise_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Parent {
            return;
        }
        let Some(event) = self.watch.event.as_ref() else {
            return;
        };
        if self.now.saturating_sub(event.last_loud) >= NOISE_EVENT_QUIET_MS {
            self.watch.event = None;
            return;
        }
        if event.snooze_acked && !self.snooze_active() {
            self.restart_snoozed_noise_event();
            return;
        }
        self.escalate_noise_event(out);
    }

    /// An event nobody reacted to for the configured delay raises `noise_escalated`, once.
    fn escalate_noise_event(&mut self, out: &mut Vec<LinkAction>) {
        let Some(after) = self.watch.escalate_after else {
            return;
        };
        let (now, armed_at) = (self.now, self.watch.armed_at);
        let Some(event) = self.watch.event.as_mut() else {
            return;
        };
        let waited = now.saturating_sub(event.started.max(armed_at));
        if event.awaits_escalation() && waited >= after {
            event.escalated = true;
            emit(out, LinkEvent::NoiseEscalated { after_ms: after });
        }
    }

    /// Parent: the listen intent changed. Listening acknowledges the running event.
    pub(super) fn on_set_listen(&mut self, enabled: bool, out: &mut Vec<LinkAction>) {
        self.watch.listen_intent = enabled;
        self.talk_listen_taken_over();
        if enabled && let Some(e) = self.watch.event.as_mut() {
            e.acked = true;
        }
        self.send_app(&DataMessage::Listen { enabled }, out);
    }

    /// Parent: ask the baby for one synthetic alert (unavailable while a talk runs).
    pub(super) fn on_request_probe(&mut self, out: &mut Vec<LinkAction>) {
        if !self.parent_talking() {
            let t = self.now as f64;
            self.send_app(&DataMessage::ProbeTest { t }, out);
        }
    }

    /// Parent: suppress noise alerts until `until_ms`, or clear the snooze.
    pub(super) fn on_set_snooze(&mut self, until_ms: Option<u64>) {
        self.watch.snooze_until = until_ms;
        if until_ms.is_none() {
            return self.restart_snoozed_noise_event();
        }
        if let Some(e) = self.watch.event.as_mut() {
            e.snooze_acked = true;
        }
    }

    /// Parent: the delay after which an unacknowledged event raises `noise_escalated`; a delay
    /// under one second switches the timer off. A delay set in the middle of an event counts from
    /// that moment.
    pub(super) fn on_set_noise_escalation(&mut self, after_ms: Option<u64>) {
        let after_ms = after_ms.filter(|d| *d >= MIN_NOISE_ESCALATION_MS);
        if after_ms != self.watch.escalate_after {
            self.watch.escalate_after = after_ms;
            self.watch.armed_at = self.now;
        }
    }

    /// Parent: the user reacted to the current noise event.
    pub(super) fn on_acknowledge_noise(&mut self) {
        if let Some(e) = self.watch.event.as_mut() {
            e.acked = true;
        }
    }
}
