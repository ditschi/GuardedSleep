//! The child state from both parent sides and the baby's intake (`one-quiet-rule` D5,
//! `link-supervision` "Child state messages"). The holder parent sends `child_state` (start,
//! refresh every 20 s, end) and hears `child_state_result`; the other parent hears
//! `child_state_other`, answers `child_state_seen` and ends the state after 90 s of silence. The
//! baby's link only takes the holder's messages in (pinned, trusted, at most one a second) and
//! leaves them for the hub, which owns the lease (`crate::hub`).

use super::LinkAction;
use super::constants::{
    CHILD_STATE_LOST_MS, CHILD_STATE_RATE_MS, CHILD_STATE_REFRESH_MS, CHILD_STATE_STALE_MS,
};
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::protocol::{ChildStateMode, ChildStateReason, DataMessage};

/// A child state message of a parent that the baby's hub has not taken yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ChildInbound {
    State {
        id: u64,
        mode: ChildStateMode,
        lease_ms: u64,
        reason: Option<ChildStateReason>,
        ask_in_ms: Option<u64>,
    },
    Seen {
        id: u64,
    },
}

/// What the baby's link keeps for its hub.
#[derive(Default)]
pub(super) struct ChildIntake {
    pub(super) inbound: Option<ChildInbound>,
    /// When the last `child_state` was taken (the limit is one a second per link).
    last_at: Option<u64>,
    /// Messages dropped for their size or their rate, until the hub takes the count.
    dropped: u32,
}

/// The first question when an alert ran as the state started, and after each "yes" (D5).
const QUESTION_AFTER_ALERT_MS: u64 = 15 * 60_000;
/// The first question when no alert ran as the state started.
const QUESTION_FIRST_MS: u64 = 30 * 60_000;
/// The only question of a stay: once after 8 hours, and again 8 hours after each "yes" (D5).
const QUESTION_STAY_MS: u64 = 8 * 60 * 60_000;
/// How long the loud-child question stays on the status after the hub's last ask.
const LOUD_ASK_SHOWN_MS: u64 = 45_000;
/// How long a series of loud-child questions waits for a tap before the holder's state ends.
const LOUD_ASK_UNCONFIRMED_MS: u64 = 3 * 60_000;
/// The time between a "yes" and the next question.
const QUESTION_NEXT_MS: u64 = 15 * 60_000;
/// How long an unanswered question waits before it vibrates a second time.
const SECOND_VIBRATION_MS: u64 = 60_000;
/// How long an unanswered question waits before the state ends (`unanswered`).
const UNANSWERED_MS: u64 = 2 * 60_000;

/// "Still with the child?" and its timers.
struct Question {
    /// When the question is asked.
    due: u64,
    /// When it was asked (the base of the second vibration and the end), once it was.
    asked_at: Option<u64>,
    second_sent: bool,
}

impl Question {
    fn new(due: u64) -> Self {
        Question {
            due,
            asked_at: None,
            second_sent: false,
        }
    }
}

/// What the holder's question timers do at one tick.
enum QuestionStep {
    Ask(u8),
    Unanswered,
    Wait,
}

/// The state this parent holds: what it sends again after a link-up and every 20 s.
struct Holding {
    id: u64,
    mode: ChildStateMode,
    last_sent: u64,
    /// The start, the base of the lost-link end while no sign of life ever came.
    started: u64,
    question: Question,
    /// The hub's loud-child questions (`one-quiet-rule` D6): first of the series and last.
    loud_ask: Option<(u64, u64)>,
}

impl Holding {
    /// The time to the next question after a start or a "yes".
    fn question_after(mode: ChildStateMode, normal_ms: u64) -> u64 {
        if mode == ChildStateMode::Stay {
            QUESTION_STAY_MS
        } else {
            normal_ms
        }
    }

    fn question_step(&mut self, now: u64) -> QuestionStep {
        match self.question.asked_at {
            None if now >= self.question.due => {
                self.question.asked_at = Some(self.question.due);
                QuestionStep::Ask(1)
            }
            Some(at) if now.saturating_sub(at) >= UNANSWERED_MS => QuestionStep::Unanswered,
            Some(at)
                if !self.question.second_sent && now.saturating_sub(at) >= SECOND_VIBRATION_MS =>
            {
                self.question.second_sent = true;
                QuestionStep::Ask(2)
            }
            _ => QuestionStep::Wait,
        }
    }
}

/// The other parent's start or repeat as the hub relayed it.
struct RelayedState {
    id: u64,
    mode: ChildStateMode,
    name: String,
    ask_in_ms: Option<u64>,
}

/// How far the announced time of the next question may drift between refreshes (rounding and
/// the transit time) before the other parent's line is told again.
const UNTIL_DRIFT_MS: u64 = 5_000;

/// Whether the holder's next question moved (a confirmation) or appeared or went.
fn until_moved(before: Option<u64>, after: Option<u64>) -> bool {
    match (before, after) {
        (Some(a), Some(b)) => a.abs_diff(b) > UNTIL_DRIFT_MS,
        (a, b) => a != b,
    }
}

/// The state the other parent holds, as the hub told this parent.
struct PeerChild {
    id: u64,
    mode: ChildStateMode,
    name: String,
    last_at: u64,
    /// When the holder's next question falls due, on this device's clock.
    until: Option<u64>,
    /// "Alerts on" ended the silence for this state on this device.
    released: bool,
}

/// The parent's side of the child state.
#[derive(Default)]
pub(super) struct ChildWatch {
    next_id: u64,
    holding: Option<Holding>,
    peer: Option<PeerChild>,
}

impl Link {
    /// Baby hub member: a parent's child state message. Only a pinned, trusted link counts, only
    /// the holder's reasons pass, and more than one `child_state` a second is dropped and counted.
    pub(super) fn on_peer_child_state(&mut self, msg: DataMessage) {
        if !self.peer_trusted() {
            return;
        }
        match msg {
            DataMessage::ChildState {
                id,
                mode,
                lease_ms,
                reason,
                ask_in_ms,
            } => {
                if matches!(
                    reason,
                    Some(ChildStateReason::Lost | ChildStateReason::Unconfirmed)
                ) {
                    return;
                }
                let intake = &mut self.audio.child;
                if intake
                    .last_at
                    .is_some_and(|t| self.now.saturating_sub(t) < CHILD_STATE_RATE_MS)
                {
                    intake.dropped = intake.dropped.saturating_add(1);
                    return;
                }
                intake.last_at = Some(self.now);
                intake.inbound = Some(ChildInbound::State {
                    id,
                    mode,
                    lease_ms,
                    reason,
                    ask_in_ms,
                });
            }
            DataMessage::ChildStateSeen { id } => {
                self.audio.child.inbound = Some(ChildInbound::Seen { id });
            }
            _ => {}
        }
    }

    /// Baby hub member: a frame over the size limit counts as dropped.
    pub(super) fn count_oversize_child_state(&mut self, text: &str) {
        if self.peer_trusted() && crate::protocol::is_oversize_child_state(text) {
            let intake = &mut self.audio.child;
            intake.dropped = intake.dropped.saturating_add(1);
        }
    }

    /// Hub: the child state message this link received, once.
    pub(crate) fn take_child_inbound(&mut self) -> Option<ChildInbound> {
        self.audio.child.inbound.take()
    }

    /// Hub: the messages this link dropped since the last call.
    pub(crate) fn take_child_dropped(&mut self) -> u32 {
        std::mem::take(&mut self.audio.child.dropped)
    }

    /// Parent: "I'm with the child" (`Visit` or `Stay`). A repeat is a confirmation.
    pub(super) fn on_start_child_state(&mut self, mode: ChildStateMode, out: &mut Vec<LinkAction>) {
        if !matches!(mode, ChildStateMode::Visit | ChildStateMode::Stay) {
            return;
        }
        // The first question comes sooner when an alert ran as the state started.
        let alert_ran = self.watch.event.as_ref().is_some_and(|e| !e.is_test());
        let first = if alert_ran {
            QUESTION_AFTER_ALERT_MS
        } else {
            QUESTION_FIRST_MS
        };
        // The state replaces this device's own Quiet for good.
        self.end_pause_for_child_state(out);
        let now = self.now;
        let child = &mut self.watch.child;
        child.next_id = child.next_id.saturating_add(1);
        let id = child.next_id;
        child.holding = Some(Holding {
            id,
            mode,
            last_sent: now,
            started: now,
            question: Question::new(now.saturating_add(Holding::question_after(mode, first))),
            loud_ask: None,
        });
        self.announce_own_time(out);
        if !self.send_holding(mode, out) {
            emit(
                out,
                LinkEvent::ChildStateResult {
                    id,
                    delivered: false,
                    nobody_else: false,
                    held: false,
                    ask: false,
                    other_name: String::new(),
                },
            );
        }
    }

    /// Parent: the holder ends its state (`Ended` or `Stopped`).
    pub(super) fn on_end_child_state(
        &mut self,
        reason: ChildStateReason,
        out: &mut Vec<LinkAction>,
    ) {
        if !matches!(reason, ChildStateReason::Ended | ChildStateReason::Stopped) {
            return;
        }
        let Some(h) = self.watch.child.holding.take() else {
            return;
        };
        self.send_app(
            &DataMessage::ChildState {
                id: h.id,
                mode: ChildStateMode::End,
                lease_ms: 0,
                reason: Some(reason),
                ask_in_ms: None,
            },
            out,
        );
        emit(out, LinkEvent::ChildStateEnded { reason });
    }

    /// Parent: "Yes, still with the child": a new visit goes to the hub and the next question is
    /// 15 minutes away.
    pub(super) fn on_confirm_child_state(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(h) = self.watch.child.holding.as_mut() else {
            return;
        };
        let next = Holding::question_after(h.mode, QUESTION_NEXT_MS);
        h.question = Question::new(now.saturating_add(next));
        h.loud_ask = None;
        h.last_sent = now;
        let mode = h.mode;
        self.announce_own_time(out);
        self.send_holding(mode, out);
    }

    /// Tells the screen how long the holder's visit runs to its next question; the platform
    /// shows a clock time and does no arithmetic of its own.
    fn announce_own_time(&self, out: &mut Vec<LinkAction>) {
        emit(
            out,
            LinkEvent::OwnChildStateTime {
                next_ask_in_ms: self.ask_in_ms(),
            },
        );
    }

    /// Whether the hub's loud-child question is on the screen right now.
    pub(super) fn loud_child_asked(&self) -> bool {
        self.watch
            .child
            .holding
            .as_ref()
            .is_some_and(|h| h.loud_ask.is_some())
    }

    /// Whether this device holds a child state (its connection alarm is then toneless).
    pub(super) fn holds_child_state(&self) -> bool {
        self.watch.child.holding.is_some()
    }

    /// Whether the other parent's state silences this device.
    pub(super) fn silenced_by_peer(&self) -> bool {
        self.watch.child.peer.as_ref().is_some_and(|p| !p.released)
    }

    /// Parent: "Alerts on" ends the silence on this device only; the other parent's state stays.
    pub(super) fn on_alerts_on(&mut self, out: &mut Vec<LinkAction>) {
        let Some(p) = self.watch.child.peer.as_mut().filter(|p| !p.released) else {
            return;
        };
        p.released = true;
        self.silence_ended(out);
    }

    /// The holder's state ends without its tap: the question went unanswered (the hub hears of
    /// it) or its own link was down for a minute (nobody to tell).
    fn end_holding(&mut self, reason: ChildStateReason, out: &mut Vec<LinkAction>) {
        let Some(h) = self.watch.child.holding.take() else {
            return;
        };
        if reason == ChildStateReason::Unanswered {
            self.send_app(
                &DataMessage::ChildState {
                    id: h.id,
                    mode: ChildStateMode::End,
                    lease_ms: 0,
                    reason: Some(reason),
                    ask_in_ms: None,
                },
                out,
            );
        }
        emit(out, LinkEvent::ChildStateEnded { reason });
    }

    /// A visit's time to its next question, for the other parent's line; a stay names none.
    fn ask_in_ms(&self) -> Option<u64> {
        let h = self.watch.child.holding.as_ref()?;
        (h.mode == ChildStateMode::Visit).then(|| {
            h.question
                .due
                .saturating_sub(self.now)
                .min(crate::protocol::MAX_ASK_IN_MS)
        })
    }

    fn send_holding(&mut self, mode: ChildStateMode, out: &mut Vec<LinkAction>) -> bool {
        let Some(id) = self.watch.child.holding.as_ref().map(|h| h.id) else {
            return false;
        };
        let ask_in_ms = self.ask_in_ms();
        self.send_app(
            &DataMessage::ChildState {
                id,
                mode,
                lease_ms: CHILD_STATE_STALE_MS,
                reason: None,
                ask_in_ms,
            },
            out,
        )
    }

    /// Parent: the link is trusted again; the holder tells the hub again, which forgot the state
    /// if it restarted (and takes a repeat for a confirmation otherwise).
    pub(super) fn child_state_link_up(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(h) = self.watch.child.holding.as_mut() else {
            return;
        };
        h.last_sent = now;
        let mode = h.mode;
        self.send_holding(mode, out);
    }

    /// Parent: the refresh every 20 s, and the end of the other parent's state after 90 s without
    /// a word from the hub.
    pub(super) fn child_state_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        self.holder_housekeeping(out);
        if let Some(h) = self.watch.child.holding.as_mut()
            && now.saturating_sub(h.last_sent) >= CHILD_STATE_REFRESH_MS
        {
            h.last_sent = now;
            let id = h.id;
            let ask_in_ms = self.ask_in_ms();
            self.send_app(
                &DataMessage::ChildState {
                    id,
                    mode: ChildStateMode::Refresh,
                    lease_ms: CHILD_STATE_STALE_MS,
                    reason: None,
                    ask_in_ms,
                },
                out,
            );
        }
        if self
            .watch
            .child
            .peer
            .as_ref()
            .is_some_and(|p| now.saturating_sub(p.last_at) >= CHILD_STATE_STALE_MS)
        {
            self.end_peer_child(Some(ChildStateReason::Lost), out);
        }
    }

    /// The holder's own timers: its link down for a minute from the last sign of life ends the
    /// state (`lost`), and the question asks, vibrates again and ends it (`unanswered`).
    fn holder_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(started) = self.watch.child.holding.as_ref().map(|h| h.started) else {
            return;
        };
        let last_life = self.outage.last_alive.unwrap_or(started);
        if !self.live_verified() && now.saturating_sub(last_life) >= CHILD_STATE_LOST_MS {
            self.end_holding(ChildStateReason::Lost, out);
            return;
        }
        if self.loud_ask_unconfirmed(now) {
            self.end_holding(ChildStateReason::Unconfirmed, out);
            return;
        }
        let Some(step) = self
            .watch
            .child
            .holding
            .as_mut()
            .map(|h| h.question_step(now))
        else {
            return;
        };
        match step {
            QuestionStep::Ask(attempt) => emit(out, LinkEvent::ChildStateAsk { attempt }),
            QuestionStep::Unanswered => self.end_holding(ChildStateReason::Unanswered, out),
            QuestionStep::Wait => {}
        }
    }

    /// Drops a loud-child question that was shown long enough. The hub ends the state itself at
    /// 5 min of noise without a tap; the holder hears nothing of that, so it ends its own side
    /// when its series of questions found no tap in 3 min (the `true` here).
    fn loud_ask_unconfirmed(&mut self, now: u64) -> bool {
        let Some(h) = self.watch.child.holding.as_mut() else {
            return false;
        };
        if h.loud_ask
            .is_some_and(|(_, last)| now.saturating_sub(last) >= LOUD_ASK_SHOWN_MS)
        {
            h.loud_ask = None;
        }
        h.loud_ask
            .is_some_and(|(first, _)| now.saturating_sub(first) >= LOUD_ASK_UNCONFIRMED_MS)
    }

    /// Parent: this phone's own link was lost; what the hub said of the other parent is not known
    /// to hold any more (the hub tells again when the link is open).
    pub(super) fn child_state_link_lost(&mut self, out: &mut Vec<LinkAction>) {
        self.end_peer_child(Some(ChildStateReason::Lost), out);
    }

    fn end_peer_child(&mut self, reason: Option<ChildStateReason>, out: &mut Vec<LinkAction>) {
        if let Some(p) = self.watch.child.peer.take() {
            emit(
                out,
                LinkEvent::OtherChildState {
                    mode: ChildStateMode::None,
                    name: String::new(),
                    reason,
                    until_in_ms: None,
                },
            );
            if !p.released {
                self.silence_ended(out);
            }
        }
    }

    /// Parent: the hub's word on the state this parent holds.
    pub(super) fn on_child_state_result(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        let DataMessage::ChildStateResult {
            id,
            delivered,
            nobody_else,
            held,
            ask,
            other_name,
        } = msg
        else {
            return;
        };
        let child = &mut self.watch.child;
        if child.holding.as_ref().is_none_or(|h| h.id != id) {
            return;
        }
        // The first holder wins: a refused start holds nothing.
        if held {
            child.holding = None;
        }
        // The hub's loud-child question (D6): a stay vibrates and asks again every time.
        if ask
            && let Some(h) = child
                .holding
                .as_mut()
                .filter(|h| h.mode == ChildStateMode::Stay)
        {
            let first = h.loud_ask.map_or(self.now, |(first, _)| first);
            h.loud_ask = Some((first, self.now));
            emit(out, LinkEvent::AskLoudChild { other_name });
            return;
        }
        emit(
            out,
            LinkEvent::ChildStateResult {
                id,
                delivered,
                nobody_else,
                held,
                ask,
                other_name,
            },
        );
    }

    /// Parent: the hub relays the other parent's state (or none).
    pub(super) fn on_other_child_state(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        let DataMessage::ChildStateOther {
            id,
            mode,
            reason,
            ask_in_ms,
            name,
            ..
        } = msg
        else {
            return;
        };
        match mode {
            ChildStateMode::Visit | ChildStateMode::Stay => {
                let state = RelayedState {
                    id,
                    mode,
                    name,
                    ask_in_ms,
                };
                self.peer_state_started(state, out);
            }
            ChildStateMode::Refresh => self.peer_state_refreshed(ask_in_ms, out),
            ChildStateMode::End | ChildStateMode::None => self.end_peer_child(reason, out),
        }
    }

    /// A start or repeat of the other parent's state: confirm it, keep it and tell the UI when
    /// the mode, the name or the time of the next question changed.
    fn peer_state_started(&mut self, state: RelayedState, out: &mut Vec<LinkAction>) {
        let RelayedState {
            id,
            mode,
            name,
            ask_in_ms,
        } = state;
        let now = self.now;
        self.send_app(&DataMessage::ChildStateSeen { id }, out);
        let earlier = self.watch.child.peer.as_ref();
        let until = ask_in_ms.map(|ms| now.saturating_add(ms));
        let changed =
            earlier.is_none_or(|p| p.mode != mode || p.name != name || until_moved(p.until, until));
        // A refresh of the same state keeps "Alerts on"; a new state silences again.
        let same_state = earlier.is_some_and(|p| p.id == id);
        let released = same_state && earlier.is_some_and(|p| p.released);
        self.watch.child.peer = Some(PeerChild {
            id,
            mode,
            name: name.clone(),
            last_at: now,
            until,
            released,
        });
        if !same_state {
            self.silence_running_event();
        }
        if changed {
            emit(
                out,
                LinkEvent::OtherChildState {
                    mode,
                    name,
                    reason: None,
                    until_in_ms: ask_in_ms,
                },
            );
        }
    }

    /// A refresh keeps the state alive and tells the UI only when the question moved.
    fn peer_state_refreshed(&mut self, ask_in_ms: Option<u64>, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let until = ask_in_ms.map(|ms| now.saturating_add(ms));
        let Some(p) = self.watch.child.peer.as_mut() else {
            return;
        };
        p.last_at = now;
        if !until_moved(p.until, until) {
            return;
        }
        p.until = until;
        let (mode, name) = (p.mode, p.name.clone());
        emit(
            out,
            LinkEvent::OtherChildState {
                mode,
                name,
                reason: None,
                until_in_ms: ask_in_ms,
            },
        );
    }
}
