//! The parent's noise event and the controls that act on it: listening, pausing and the
//! acknowledgement.

use super::alert_sequence::AlertProgress;
use super::constants::{
    NOISE_EVENT_QUIET_MS, PAUSE_MAX_MS, PAUSE_UNDO_A11Y_MS, PAUSE_UNDO_MS, STILL_LOUD_MS,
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
                    reacted: e.reacted() || e.talked,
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

    /// The parent is on the event already, or another parent holds it.
    fn re_report_is_calm(&self, e: &NoiseEvent) -> bool {
        let listening = self.watch.listen_intent || self.talk.after_listen_running();
        let busy = listening || self.parent_talking() || self.pause_active();
        busy || e.reacted() || e.alert.is_silenced()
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
    fn end_test_by_reaction(&mut self, out: &mut Vec<LinkAction>) -> bool {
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
        // The listen of the after-talk window is not a deliberate one.
        let covered = self.talk.after_listen_running();
        self.watch.last_event_id += 1;
        let id = self.watch.last_event_id;
        self.watch.event = Some(NoiseEvent {
            id,
            started: now,
            last_loud: now,
            // Already listening: the parent is on it. A test runs its alert regardless.
            acked: self.watch.listen_intent && !test && !covered,
            talk_covered: covered && !test,
            talked: false,
            start_pending: false,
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
        let covered = self.talk.after_listen_running();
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
                acked: self.watch.listen_intent && !covered,
                talk_covered: covered,
                talked: e.talked,
                start_pending: false,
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

    /// Ends the pause by the first of its rules: the connection is down (level 1 or more), quiet
    /// for [`NOISE_EVENT_QUIET_MS`] since the last loud report (only once noise was seen, and only
    /// while reports come in: a missing report is not quiet), or the end of its duration. It runs
    /// with no noise event too.
    fn pause_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        let Some(pause) = self.watch.pause.as_ref() else {
            return;
        };
        let (until, last_loud) = (pause.until, pause.last_loud);
        if self.current_level() >= 1 {
            self.end_pause(PauseEndReason::LinkLoss, out);
        } else if self.quiet_since(last_loud) {
            self.end_pause(PauseEndReason::Quiet, out);
        } else if self.now >= until {
            self.end_pause(PauseEndReason::Duration, out);
        }
    }

    /// The last loud report is [`NOISE_EVENT_QUIET_MS`] old and the baby reported lately.
    fn quiet_since(&self, last_loud: Option<u64>) -> bool {
        let reporting = self
            .watch
            .last_report
            .is_some_and(|t| self.now.saturating_sub(t) <= STILL_LOUD_MS);
        let quiet = last_loud.is_some_and(|t| self.now.saturating_sub(t) >= NOISE_EVENT_QUIET_MS);
        reporting && quiet
    }

    /// A loud report during a pause counts for its quiet rule and its breakthrough.
    fn note_pause_loud(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(p) = self.watch.pause.as_mut() else {
            return;
        };
        p.last_loud = Some(now);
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
        self.claim_housekeeping(out);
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

    /// The talk and its after-talk listen are over: the event is no longer covered. If it still
    /// runs, its alert starts over from step 0 like a fresh event, following the alert setting.
    pub(super) fn drop_talk_cover(&mut self, out: &mut Vec<LinkAction>) {
        let soft = self.soft_window_open();
        let now = self.now;
        let Some(e) = self.watch.event.as_mut().filter(|e| e.talk_covered) else {
            return;
        };
        e.talk_covered = false;
        if e.is_test() || e.reacted() {
            return;
        }
        let mut alert = AlertProgress::new(soft);
        alert.soft.note_loud(e.last_loud);
        alert.carry_realerts(&e.alert);
        e.started = now;
        e.alert = alert;
        e.start_pending = true;
        self.alert_housekeeping(out);
    }

    /// A cover that dropped announces the restarted alert once, as soon as the child is loud.
    pub(super) fn announce_pending_start(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(e) = self.watch.event.as_mut().filter(|e| e.start_pending) else {
            return;
        };
        if e.reacted() {
            e.start_pending = false;
        } else if now.saturating_sub(e.last_loud) <= STILL_LOUD_MS {
            e.start_pending = false;
            let (event_id, soft) = (e.id, e.alert.soft.is_soft());
            let test = false;
            emit(
                out,
                LinkEvent::NoiseAlertStarted {
                    event_id,
                    soft,
                    test,
                },
            );
        }
    }

    /// Parent: the listen intent changed. Listening acknowledges the running event.
    pub(super) fn on_set_listen(&mut self, enabled: bool, out: &mut Vec<LinkAction>) {
        self.watch.listen_intent = enabled;
        self.talk_listen_taken_over();
        if !enabled {
            self.drop_talk_cover(out);
        }
        if enabled {
            self.end_test_by_reaction(out);
        }
        if enabled && let Some(e) = self.watch.event.as_mut() {
            e.acked = true;
            e.talk_covered = false;
        }
        self.send_app(&DataMessage::Listen { enabled }, out);
    }

    /// Parent: ask the baby for one synthetic alert (unavailable while a talk runs).
    pub(super) fn on_request_probe(&mut self, out: &mut Vec<LinkAction>) {
        if !self.parent_talking() {
            let t = self.now as f64;
            self.watch.ambient.local_test_asked = Some(self.now);
            self.send_app(&DataMessage::ProbeTest { t }, out);
        }
    }

    /// Parent: pause noise alerts for `duration_ms` from now. It acknowledges a running event; a
    /// pause on the monitor (no event) can be undone for a short while.
    pub(super) fn on_start_pause(
        &mut self,
        duration_ms: u64,
        undo_extended: bool,
        out: &mut Vec<LinkAction>,
    ) {
        // A pause during a test ends the test as a reaction and starts no real pause.
        if self.end_test_by_reaction(out) {
            return;
        }
        let until = self.now.saturating_add(duration_ms.min(PAUSE_MAX_MS));
        let mut undo_until = None;
        let mut last_loud = None;
        if let Some(e) = self.watch.event.as_mut() {
            e.pause_acked = true;
            last_loud = Some(e.last_loud);
        } else {
            let window = if undo_extended {
                PAUSE_UNDO_A11Y_MS
            } else {
                PAUSE_UNDO_MS
            };
            undo_until = Some(self.now.saturating_add(window));
        }
        self.watch.pause = Some(Pause::new(until, undo_until, last_loud));
        self.close_soft_window(out);
        emit(
            out,
            LinkEvent::PauseStarted {
                until_ms: until,
                undo_until_ms: undo_until,
            },
        );
    }

    /// Parent: the stored pause of an earlier run comes back after a restart. An end time that has
    /// passed restores nothing. The time of the last loud report is not stored, so a restored
    /// pause that saw noise counts its 2 quiet minutes from now.
    pub(super) fn on_restore_pause(
        &mut self,
        until_ms: u64,
        noise_seen: bool,
        out: &mut Vec<LinkAction>,
    ) {
        if until_ms <= self.now {
            return;
        }
        // A stored end time is never trusted past the limit, counted from the restart.
        let until_ms = until_ms.min(self.now.saturating_add(PAUSE_MAX_MS));
        let last_loud = noise_seen.then_some(self.now);
        self.watch.pause = Some(Pause::new(until_ms, None, last_loud));
        emit(
            out,
            LinkEvent::PauseStarted {
                until_ms,
                undo_until_ms: None,
            },
        );
    }

    /// Parent: the banner picks a new duration, counted from now. Only a running pause changes.
    pub(super) fn on_change_pause(&mut self, duration_ms: u64, out: &mut Vec<LinkAction>) {
        if !self.pause_active() {
            return;
        }
        let until_ms = self.now.saturating_add(duration_ms.min(PAUSE_MAX_MS));
        if let Some(p) = self.watch.pause.as_mut() {
            p.until = until_ms;
            p.undo_until = None;
        }
        emit(out, LinkEvent::PauseChanged { until_ms });
    }

    /// Parent: end the running pause (banner "End").
    pub(super) fn on_end_pause(&mut self, out: &mut Vec<LinkAction>) {
        self.end_pause(PauseEndReason::Manual, out);
    }

    /// Parent: undo a pause started on the monitor, inside its undo window.
    pub(super) fn on_undo_pause(&mut self, out: &mut Vec<LinkAction>) {
        let open = self
            .watch
            .pause
            .as_ref()
            .and_then(|p| p.undo_until)
            .is_some_and(|until| self.now <= until);
        if open {
            self.end_pause(PauseEndReason::Undo, out);
        }
    }

    /// Every end of a pause goes through here. When the duration ran out while the noise went
    /// on, the event starts again with a vibration-only alert; any other end starts the full one.
    fn end_pause(&mut self, reason: PauseEndReason, out: &mut Vec<LinkAction>) {
        if self.watch.pause.take().is_none() {
            return;
        }
        emit(out, LinkEvent::PauseEnded { reason });
        if reason == PauseEndReason::Quiet {
            self.open_soft_window(out);
        }
        let soft = matches!(
            reason,
            PauseEndReason::Duration | PauseEndReason::Breakthrough
        );
        self.restart_paused_noise_event(soft, out);
    }

    /// Parent: the user reacted to the current noise event.
    pub(super) fn on_acknowledge_noise(&mut self) {
        if let Some(e) = self.watch.event.as_mut() {
            e.acked = true;
        }
    }
}
