//! The parent's noise event and the controls that act on it: listening, pausing and the
//! acknowledgement.

use super::alert_sequence::AlertProgress;
use super::constants::{
    NOISE_EVENT_QUIET_MS, PAUSE_DEFAULT_MS, PAUSE_EXTEND_MS, PAUSE_MAX_MS, STILL_LOUD_MS,
};
use super::event::{LinkEvent, emit};
use super::state::{Link, NoiseEvent, Pause};
use super::{LinkAction, PauseEndReason};
use crate::protocol::{DataMessage, Role};

impl NoiseEvent {
    /// A loud report keeps the event alive and counts for a soft alert's loud time.
    pub(super) fn note_loud(&mut self, now: u64) {
        self.last_loud = now;
        self.alert.soft.note_loud(now);
    }

    /// The one end rule: quiet for [`NOISE_EVENT_QUIET_MS`] since the last loud report. A test
    /// event ends at its own end time instead.
    pub(super) fn expired(&self, now: u64) -> bool {
        match self.test_end {
            Some(end) => now >= end,
            None => now.saturating_sub(self.last_loud) >= NOISE_EVENT_QUIET_MS,
        }
    }

    pub(super) fn is_test(&self) -> bool {
        self.test_end.is_some()
    }
}

impl Link {
    /// Every end of a noise event goes through here, so the platform hears of each one.
    pub(super) fn end_event(&mut self, out: &mut Vec<LinkAction>) {
        if let Some(e) = self.watch.event.take() {
            emit(
                out,
                LinkEvent::NoiseEnded {
                    event_id: e.id,
                    last_loud_ms: e.last_loud,
                    ended_ms: self.now,
                    reacted: e.responded(),
                },
            );
        }
    }

    /// A loud heartbeat keeps the running event alive; one that finds it expired ends it.
    pub(super) fn extend_event(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        match self.watch.event.as_mut() {
            Some(e) if !e.expired(now) => e.note_loud(now),
            Some(_) => self.end_event(out),
            None => {}
        }
        self.note_pause_loud(out);
    }

    /// A non-probe noise alert starts a noise event, or continues the running one; an expired
    /// event ends first. Returns the event id and whether the event was continued.
    pub(super) fn on_noise_alert(
        &mut self,
        paused: bool,
        out: &mut Vec<LinkAction>,
    ) -> (u64, bool) {
        let now = self.now;
        // A real event replaces a running test.
        if (self.watch.event.as_ref()).is_some_and(|e| e.is_test() || e.expired(now)) {
            self.end_event(out);
        }
        let started = match self.watch.event.as_mut() {
            Some(e) => {
                e.note_loud(now);
                e.pause_acked |= paused;
                (e.id, true)
            }
            None => (self.start_event(paused, None, out), false),
        };
        // After the event exists: a breakthrough restarts it.
        if paused {
            self.note_pause_loud(out);
        }
        // The report itself may be due: a soft alert's tone, or the first channels.
        self.alert_housekeeping(out);
        started
    }

    /// A known re-report is one short vibration for the running event and nothing else: no
    /// window of its own, no loud time for a pause. A parent that reacted, listens, talks, pauses
    /// or whom another parent silenced stays calm.
    pub(super) fn on_re_report(&mut self, out: &mut Vec<LinkAction>) {
        let Some(e) = self.watch.event.as_ref() else {
            return;
        };
        if self.re_report_is_calm(e) {
            return;
        }
        emit(out, LinkEvent::ShortVibration { event_id: e.id });
    }

    /// The parent is on the event already, or the other parent is with the child. A Quiet that
    /// is running has marked the event as reacted to, so `responded` covers it.
    fn re_report_is_calm(&self, e: &NoiseEvent) -> bool {
        let busy = self.watch.listen_intent || self.parent_talking() || self.silenced_by_peer();
        busy || e.responded()
    }

    /// A test alert of the baby (`probe`): a real event with the active setting and every interval
    /// compressed to [`TEST_COMPRESS_MS`], ending by itself. A running real event stays as it
    /// is; a running test is replaced. Returns the event id and whether it was continued.
    pub(super) fn on_test_alert(&mut self, out: &mut Vec<LinkAction>) -> (u64, bool) {
        let now = self.now;
        if let Some(e) = self.watch.event.as_ref() {
            if !e.is_test() && !e.expired(now) {
                return (e.id, true);
            }
            self.end_event(out);
        }
        let end = now.saturating_add(self.watch.setting.test_length_ms());
        let local = self.watch.ambient.take_local_test(now);
        let id = self.start_event(false, Some(end), out);
        if let Some(e) = self.watch.event.as_mut() {
            e.alert.local_test = local;
        }
        self.alert_housekeeping(out);
        (id, false)
    }

    /// Pause or Listen reacts to a running test: it ends at once. Returns true if one ended.
    pub(super) fn end_test_by_reaction(&mut self, out: &mut Vec<LinkAction>) -> bool {
        let Some(e) = self.watch.event.as_mut().filter(|e| e.is_test()) else {
            return false;
        };
        e.acked = true;
        self.end_event(out);
        true
    }

    fn start_event(
        &mut self,
        paused: bool,
        test_end: Option<u64>,
        out: &mut Vec<LinkAction>,
    ) -> u64 {
        let now = self.now;
        let test = test_end.is_some();
        // A paused event shows no alert; it starts one when the pause ends. A test is never soft.
        let soft = !paused && !test && self.soft_window_open();
        let mut alert = AlertProgress::new(soft);
        alert.soft.note_loud(now);
        self.watch.last_event_id += 1;
        let id = self.watch.last_event_id;
        self.watch.event = Some(NoiseEvent {
            id,
            started: now,
            last_loud: now,
            // A running Listen is a reaction, no acknowledge: the alert goes on (a test runs its
            // alert regardless).
            acked: false,
            listened: self.watch.listen_intent && !test,
            talked: false,
            pause_acked: paused,
            test_end,
            alert,
        });
        if !paused {
            let event = LinkEvent::NoiseAlertStarted {
                event_id: id,
                soft,
                test,
            };
            emit(out, event);
        }
        id
    }

    /// The pause ended or was cleared during a noise event: a still loud event starts over
    /// unacknowledged (the full alert, or only vibration if `soft`), a quiet one is over.
    pub(super) fn restart_paused_noise_event(&mut self, soft: bool, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let listening = self.watch.listen_intent;
        let Some(e) = self.watch.event.as_mut() else {
            return;
        };
        if !e.pause_acked {
            return;
        }
        if now.saturating_sub(e.last_loud) <= STILL_LOUD_MS {
            let mut alert = AlertProgress::new(soft);
            alert.soft.note_loud(e.last_loud);
            // One cap per event: the restart does not re-alert the notification again.
            alert.carry_realerts(&e.alert);
            let event_id = e.id;
            *e = NoiseEvent {
                id: e.id,
                started: now,
                last_loud: e.last_loud,
                acked: false,
                listened: listening,
                talked: e.talked,
                pause_acked: false,
                test_end: None,
                alert,
            };
            emit(
                out,
                LinkEvent::NoiseAlertStarted {
                    event_id,
                    soft,
                    test: false,
                },
            );
        } else {
            self.end_event(out);
        }
    }

    pub(super) fn pause_active(&self) -> bool {
        self.watch
            .pause
            .as_ref()
            .is_some_and(|p| self.now < p.until)
    }

    /// Quiet ends at its time. It runs with no noise event too; a weak or lost connection does
    /// not end it (the connection alarm is separate), and neither does quiet in the room.
    fn pause_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        if self
            .watch
            .pause
            .as_ref()
            .is_some_and(|p| self.now >= p.until)
        {
            self.end_pause(PauseEndReason::Duration, out);
        }
    }

    /// A loud report during Quiet counts for its breakthrough.
    fn note_pause_loud(&mut self, out: &mut Vec<LinkAction>) {
        // The other parent's state freezes the count (`one-quiet-rule` D5).
        if self.silenced_by_peer() {
            return;
        }
        let now = self.now;
        let Some(p) = self.watch.pause.as_mut() else {
            return;
        };
        p.loud.report(now);
        if p.loud.reached(now) {
            self.end_pause(PauseEndReason::Breakthrough, out);
        }
    }

    /// Ends a quiet event; the pause ends first.
    pub(super) fn noise_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Parent {
            return;
        }
        self.child_state_housekeeping(out);
        self.pause_housekeeping(out);
        let Some(event) = self.watch.event.as_ref() else {
            return;
        };
        if event.expired(self.now) {
            self.end_event(out);
            return;
        }
        self.alert_housekeeping(out);
    }

    /// Parent: ask the baby for one synthetic alert (unavailable while a talk runs).
    pub(super) fn on_request_probe(&mut self, out: &mut Vec<LinkAction>) {
        if !self.parent_talking() {
            let t = self.now as f64;
            self.watch.ambient.local_test_asked = Some(self.now);
            self.send_app(&DataMessage::ProbeTest { t }, out);
        }
    }

    /// Parent: Quiet for [`PAUSE_DEFAULT_MS`] from now. It acknowledges a running event and
    /// closes an open gentle start.
    pub(super) fn on_start_pause(&mut self, out: &mut Vec<LinkAction>) {
        // A pause during a test ends the test as a reaction and starts no real pause.
        if self.end_test_by_reaction(out) {
            return;
        }
        let until = self.now.saturating_add(PAUSE_DEFAULT_MS);
        if let Some(e) = self.watch.event.as_mut() {
            e.pause_acked = true;
        }
        self.watch.pause = Some(Pause::new(until));
        self.close_soft_window(out);
        emit(out, LinkEvent::PauseStarted { until_ms: until });
    }

    /// Parent: the stored pause of an earlier run comes back after a restart. An end time that has
    /// passed restores nothing.
    pub(super) fn on_restore_pause(&mut self, until_ms: u64, out: &mut Vec<LinkAction>) {
        if until_ms <= self.now {
            return;
        }
        // A stored end time is never trusted past the limit, counted from the restart.
        let until_ms = until_ms.min(self.now.saturating_add(PAUSE_MAX_MS));
        self.watch.pause = Some(Pause::new(until_ms));
        emit(out, LinkEvent::PauseStarted { until_ms });
    }

    /// Parent: "+10 min": the end moves by [`PAUSE_EXTEND_MS`] but stays within [`PAUSE_MAX_MS`]
    /// of now. Only a running Quiet changes.
    pub(super) fn on_extend_pause(&mut self, out: &mut Vec<LinkAction>) {
        if !self.pause_active() {
            return;
        }
        let cap = self.now.saturating_add(PAUSE_MAX_MS);
        if let Some(p) = self.watch.pause.as_mut() {
            p.until = p.until.saturating_add(PAUSE_EXTEND_MS).min(cap);
            let until_ms = p.until;
            emit(out, LinkEvent::PauseChanged { until_ms });
        }
    }

    /// Parent: end the running pause (banner "End").
    pub(super) fn on_end_pause(&mut self, out: &mut Vec<LinkAction>) {
        self.end_pause(PauseEndReason::Manual, out);
    }

    /// Every end of Quiet goes through here. At its time the gentle start opens and a noise
    /// event that still runs starts again gentle; the breakthrough starts the full alert and
    /// opens nothing; the user's tap starts a full alert for a running event and opens nothing.
    fn end_pause(&mut self, reason: PauseEndReason, out: &mut Vec<LinkAction>) {
        if self.watch.pause.take().is_none() {
            return;
        }
        emit(out, LinkEvent::PauseEnded { reason });
        // Under the other parent's state the event stays silent; it alerts when the state ends.
        if self.silenced_by_peer() {
            return;
        }
        let at_its_time = reason == PauseEndReason::Duration;
        if at_its_time {
            self.open_soft_window(out);
        }
        self.restart_paused_noise_event(at_its_time, out);
    }

    /// Starting a child state ends this device's own Quiet for good: no gentle start, and a
    /// running event stays acknowledged.
    pub(super) fn end_pause_for_child_state(&mut self, out: &mut Vec<LinkAction>) {
        if self.watch.pause.take().is_some() {
            emit(
                out,
                LinkEvent::PauseEnded {
                    reason: PauseEndReason::Manual,
                },
            );
        }
    }

    /// The other parent's state began: a running alert that nobody reacted to stops here and
    /// comes back when the state ends.
    pub(super) fn silence_running_event(&mut self) {
        if let Some(e) = self
            .watch
            .event
            .as_mut()
            .filter(|e| !e.is_test() && !e.reacted())
        {
            e.pause_acked = true;
        }
    }

    /// The other parent's state ended, or "Alerts on" ended its silence here: a running event
    /// alerts at once and normally, never gently; a running Quiet counts fresh.
    pub(super) fn silence_ended(&mut self, out: &mut Vec<LinkAction>) {
        if !self.pause_active() {
            self.restart_paused_noise_event(false, out);
        } else if let Some(p) = self.watch.pause.as_mut() {
            p.loud = Pause::new(p.until).loud;
        }
    }

    /// Parent: the user reacted to the current noise event.
    pub(super) fn on_acknowledge_noise(&mut self) {
        if let Some(e) = self.watch.event.as_mut() {
            e.acked = true;
        }
    }
}
