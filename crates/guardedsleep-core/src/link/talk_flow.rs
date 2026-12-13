//! The talk-back flow of the [`Link`] (`add-talk-back`, specs `talk-back`, `audio-monitoring`,
//! `link-supervision`, `parent-alerts`): the parent's press, request and microphone, the baby's
//! trust gate, arbitration, chime, playback lease, noise pause and playback check.
//!
//! The decisions of the arbitration live in [`TalkArbiter`] and [`PlaybackCheck`] (`talk.rs`); this
//! file wires them to the link's inputs, actions and events. All baby-side arbitration state is in
//! one [`TalkCore`] value next to the noise gate, so `multi-parent-pairings` can lift it into the
//! hub. Every path that drops the live attempt passes `Link::close_live`, which calls
//! [`Link::teardown_talk`] first.

use std::collections::VecDeque;

use super::LinkAction;
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::protocol::{DataMessage, DeviceStatus, Role};
use crate::protocol::{
    PlaybackResult, TalkAudible, TalkDenyReason, TalkEndWire, TalkStatus, Talker,
};
use crate::talk::{
    CheckStart, PlaybackCheck, RateLimit, TALK_AFTER_LISTEN_MS, TALK_ANSWER_TIMEOUT_MS,
    TALK_BASELINE_MS, TALK_CHIME_TIMEOUT_MS, TALK_DRAIN_MS, TALK_FADE_IN_MS, TALK_MAX_MS,
    TALK_RATE_MS, TALK_UNCONFIRMED_STREAK, TalkArbiter, TalkEndReason, TalkLevel, TalkState,
};
use crate::time::{DurationMs, MonoMs};

/// The warning key of talk audio that arrives outside a grant (`talk-back` "Playback only for the
/// granted link"). Its copy belongs to `add-talk-back` task 3.4.
const WARN_TALK_AUDIO_OUTSIDE_GRANT: &str = "talk_audio_outside_grant";
/// A talk level older than this does not describe the voice that plays now.
const TALK_LEVEL_FRESH_MS: u64 = 1_000;
/// A `talk_end` this close before the deadline is the baby's limit, not an early stop.
const TALK_LIMIT_SLACK_MS: u64 = 1_000;
/// The gate levels kept for a baseline: the window plus a margin, so a talk that starts a moment
/// late still finds its whole window.
const TALK_BASELINE_KEEP_MS: u64 = TALK_BASELINE_MS + 500;

/// The baby's talk-back settings (`set_talk_back`): local to the baby, no message changes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TalkSettings {
    enabled: bool,
    level: TalkLevel,
    chime: bool,
}

impl TalkSettings {
    pub(super) fn new(enabled: bool, level: TalkLevel, chime: bool) -> Self {
        Self {
            enabled,
            // Any platform value lands on the step grid.
            level: level.normalized(),
            chime,
        }
    }
}

impl Default for TalkSettings {
    fn default() -> Self {
        // On, at 50 % and with the chime: the defaults of the `talk-back` settings requirement.
        Self {
            enabled: true,
            level: TalkLevel::default(),
            chime: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParentPhase {
    /// The request is out; neither a grant nor a denial yet.
    Requesting { deadline: u64 },
    /// The baby said `rate` while the button is still held: one silent retry at `at`.
    RateWait { at: u64 },
    /// Granted; the microphone was asked to attach.
    Granted { until: u64 },
    /// The microphone is attached ("Speak now").
    Talking { until: u64 },
}

#[derive(Debug, Clone, Copy)]
struct ParentTalk {
    id: u64,
    phase: ParentPhase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BabyPhase {
    /// The chime plays; the voice starts at `talk_chime_done` or at the deadline.
    Chime { deadline: u64 },
    /// The playback lease runs until `until`; `drain_until` is set once the parent ended the talk.
    Playing {
        until: u64,
        drain_until: Option<u64>,
    },
}

struct BabyTalk {
    attempt: u32,
    id: u64,
    /// The talk's length limit: 30 s, or less when the budget of the noise pauses is nearly used.
    max_ms: u64,
    phase: BabyPhase,
    /// When the voice started (the grant), for the duration the baby unit shows.
    voice_at: Option<u64>,
    check: PlaybackCheck,
    result_sent: bool,
}

/// What ended a parent talk, as the UI sees it.
#[derive(Debug, Clone, Copy)]
enum Outcome {
    Ended(TalkEndReason),
    Denied(Option<TalkDenyReason>),
}

/// Everything the link keeps for talk-back, both roles.
#[derive(Default)]
pub(super) struct TalkCore {
    // ---- baby ----
    settings: TalkSettings,
    /// The baby platform cannot make a talk audible right now (`set_talk_muted`).
    muted: bool,
    /// The baby platform captures without echo cancellation (`set_raw_capture`).
    raw: bool,
    arb: TalkArbiter,
    /// The per-link rate of talk requests.
    rate: RateLimit,
    baby: Option<BabyTalk>,
    /// Gate samples of the last seconds while the gate is not paused: the baseline of the check.
    levels: VecDeque<(u64, f64)>,
    talk_level: Option<(u64, f64)>,
    unconfirmed_streak: u32,
    /// The attempt whose parent proved the pinned secret (or sent it). Talk needs it.
    pinned_attempt: Option<u32>,
    warned_attempt: Option<u32>,
    /// Whether a budget wait was shown in the last status.
    blocked_shown: bool,
    /// The slot of this link in its baby hub (0 without a hub).
    slot: u8,
    /// The pause of the noise gate as this link last saw it (a talk of any link of the hub).
    pause_seen: bool,
    /// Whether the last status of this link said that another link talks.
    other_talker_shown: bool,
    // ---- parent ----
    parent: Option<ParentTalk>,
    next_id: u64,
    last_id: Option<u64>,
    rate_retried: bool,
    /// The after-talk listen of the parent ends at this time.
    listen_until: Option<u64>,
}

impl TalkCore {
    /// The after-talk listen of the parent is on (it is not a deliberate listen).
    pub(super) fn after_listen_running(&self) -> bool {
        self.listen_until.is_some()
    }

    /// What survives a `stop` and `start` of the link: settings and the arbitration. Anything that
    /// belongs to an attempt is gone with it.
    pub(super) fn carry_over(&self) -> TalkCore {
        TalkCore {
            settings: self.settings,
            muted: self.muted,
            raw: self.raw,
            arb: self.arb.clone(),
            rate: self.rate,
            unconfirmed_streak: self.unconfirmed_streak,
            slot: self.slot,
            pause_seen: self.pause_seen,
            next_id: self.next_id,
            ..TalkCore::default()
        }
    }

    pub(super) fn paused(&self) -> bool {
        self.arb.is_paused()
    }
}

impl Link {
    /// Remember that the live attempt's parent proved the pinned secret (or sent it): only then it
    /// may talk (design 3, trust gate).
    pub(super) fn mark_talk_trusted(&mut self) {
        self.talk.pinned_attempt = self.live_handle();
    }

    /// The live attempt's parent proved the pinned secret (or sent it) on this very attempt.
    pub(super) fn parent_proven(&self) -> bool {
        self.live_handle()
            .is_some_and(|h| self.talk.pinned_attempt == Some(h))
    }

    /// The baby acts on a parent's request only from a verified attempt of a pinned, not removed
    /// parent whose proof passed (or whose pin arrived) on this attempt. Talk requests and gate
    /// requests (`parent-adjusts-sensitivity` D2) share this one rule.
    pub(super) fn peer_trusted(&self) -> bool {
        self.cfg.role == Role::Baby
            && self.removed_at_s().is_none()
            && self.live_verified()
            && self.trust.pin.is_some()
            && self
                .live_handle()
                .is_some_and(|h| self.talk.pinned_attempt == Some(h))
    }

    fn talk_line_ok(&self) -> bool {
        self.flow
            .live
            .as_ref()
            .is_some_and(|l| l.attempt.talk_line_accepted() == Some(true))
    }

    fn talk_muted(&self) -> bool {
        self.talk.muted || self.audio.platform_status.alarms_allowed == Some(false)
    }

    fn talk_status(&self) -> TalkStatus {
        if !self.talk_line_ok() {
            TalkStatus::Unsupported
        } else if !self.talk.settings.enabled {
            TalkStatus::Off
        } else if self.talk_muted() {
            TalkStatus::Muted
        } else {
            TalkStatus::On
        }
    }

    /// Who talks, as this link's parent sees it: its own talk, another link's talk of the hub, or
    /// nobody.
    fn talk_talker(&self) -> Talker {
        if self.talk.baby.is_some() {
            Talker::You
        } else {
            self.talk.arb.talker_for(self.talk.slot)
        }
    }

    /// A baby hub lends its arbitration to this link for one call: the hub owns the one talker
    /// and the budget, and every link decides through it. Swapped back by the hub
    /// afterwards, so the state is in one place between calls.
    pub(crate) fn swap_talk_arbiter(&mut self, arb: &mut TalkArbiter, slot: u8) {
        std::mem::swap(&mut self.talk.arb, arb);
        self.talk.slot = slot;
    }

    /// The talk-back fields of the baby's `device_status`.
    pub(super) fn talk_status_fields(&self, s: &mut DeviceStatus) {
        s.talk = Some(self.talk_status());
        s.talker = Some(self.talk_talker());
        s.noise_paused = self.talk.paused().then_some(true);
        s.talk_retry_in_ms = match self.talk.arb.blocked(self.clock()) {
            Some(TalkDenyReason::Budget { retry_in_ms }) => Some(retry_in_ms),
            _ => None,
        };
        s.talk_audible = (self.talk.unconfirmed_streak >= TALK_UNCONFIRMED_STREAK)
            .then_some(TalkAudible::Uncertain);
    }

    // ---- inputs ----------------------------------------------------------------------------

    /// Parent: the talk button went down or up.
    pub(super) fn on_set_talk(&mut self, pressed: bool, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Parent {
            return;
        }
        if pressed {
            self.press_talk(out);
        } else {
            self.end_parent_talk_locally(TalkEndReason::Released, true, out);
        }
    }

    /// Parent: a local cause (release, microphone failure, alert) ends the running talk, if any.
    fn end_parent_talk_locally(
        &mut self,
        reason: TalkEndReason,
        listen: bool,
        out: &mut Vec<LinkAction>,
    ) {
        if let Some(t) = self.talk.parent {
            // A request that the baby already denied has nothing to end on its side.
            let send_end = !matches!(t.phase, ParentPhase::RateWait { .. });
            self.end_parent_talk(Outcome::Ended(reason), send_end, listen, out);
        }
    }

    fn press_talk(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        // Not connected, or a talk is already on: a press sends nothing.
        if self.talk.parent.is_some() || !self.live_verified() {
            return;
        }
        let Some(attempt) = self.live_handle() else {
            return;
        };
        // A press covers the running noise event while the talk and the listen after it last.
        if let Some(e) = self.watch.event.as_mut() {
            e.talk_covered = true;
            e.talked = true;
        }
        self.talk.next_id += 1;
        let id = self.talk.next_id;
        self.talk.rate_retried = false;
        self.talk.parent = Some(ParentTalk {
            id,
            phase: ParentPhase::Requesting {
                deadline: now + TALK_ANSWER_TIMEOUT_MS,
            },
        });
        out.push(LinkAction::SetPlaybackDucked {
            attempt,
            ducked: true,
        });
        self.send_app(&DataMessage::TalkRequest { id }, out);
        emit(
            out,
            LinkEvent::TalkChanged {
                state: TalkState::Requesting,
            },
        );
    }

    /// Parent: the platform attached the microphone to the talk sender.
    pub(super) fn on_talk_mic_attached(&mut self, out: &mut Vec<LinkAction>) {
        if let Some(t) = self.talk.parent.as_mut()
            && let ParentPhase::Granted { until } = t.phase
        {
            t.phase = ParentPhase::Talking { until };
            emit(
                out,
                LinkEvent::TalkChanged {
                    state: TalkState::Talking { until_ms: until },
                },
            );
        }
    }

    /// Parent: the microphone failed or its permission was revoked.
    pub(super) fn on_talk_mic_failed(&mut self, out: &mut Vec<LinkAction>) {
        self.end_parent_talk_locally(TalkEndReason::MicFailed, true, out);
    }

    /// Parent: an alert sound or vibration is due; the talk ends first.
    pub(super) fn on_alert_preempts_talk(&mut self, out: &mut Vec<LinkAction>) {
        self.end_parent_talk_locally(TalkEndReason::Alert, false, out);
    }

    /// A parent talk that holds the microphone, without the handshake (tests of what else the
    /// talk blocks).
    #[cfg(test)]
    pub(super) fn hold_talk_for_test(&mut self) {
        self.talk.parent = Some(ParentTalk {
            id: 1,
            phase: ParentPhase::Talking { until: u64::MAX },
        });
    }

    /// An after-talk listen that ends at `until_ms`, without a talk before it (tests of what ends
    /// it besides the clock).
    #[cfg(test)]
    pub(super) fn arm_after_listen_for_test(&mut self, until_ms: u64) {
        self.talk.listen_until = Some(until_ms);
    }

    /// Whether a parent talk runs (a test alert is unavailable meanwhile).
    pub(super) fn parent_talking(&self) -> bool {
        self.talk.parent.is_some()
    }

    /// Parent: the user took over listening, so the after-talk timer must not end it.
    pub(super) fn talk_listen_taken_over(&mut self) {
        self.talk.listen_until = None;
    }

    /// Baby: the chime ended.
    pub(super) fn on_talk_chime_done(&mut self, attempt: u32, out: &mut Vec<LinkAction>) {
        if self
            .talk
            .baby
            .as_ref()
            .is_some_and(|t| t.attempt == attempt && matches!(t.phase, BabyPhase::Chime { .. }))
        {
            self.start_talk_playback(out);
        }
    }

    /// Baby: new talk-back settings. Switching it off ends a running talk at once.
    pub(super) fn on_set_talk_back(&mut self, settings: TalkSettings, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Baby {
            return;
        }
        self.talk.settings = settings;
        // An adult is at the settings: the warning about three unconfirmed talks has done its job.
        self.talk.unconfirmed_streak = 0;
        if !settings.enabled && self.talk.baby.is_some() {
            self.stop_baby_talk(true, Some(TalkEndWire::SwitchedOff), out);
        }
        self.flush_status(out);
    }

    pub(super) fn on_talk_settings_opened(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role == Role::Baby && self.talk.unconfirmed_streak != 0 {
            self.talk.unconfirmed_streak = 0;
            self.flush_status(out);
        }
    }

    pub(super) fn on_set_talk_muted(&mut self, muted: bool, out: &mut Vec<LinkAction>) {
        if self.cfg.role == Role::Baby && self.talk.muted != muted {
            self.talk.muted = muted;
            self.flush_status(out);
        }
    }

    pub(super) fn on_set_raw_capture(&mut self, raw: bool) {
        if self.cfg.role == Role::Baby {
            self.talk.raw = raw;
        }
    }

    pub(super) fn on_talk_level(&mut self, rms: f64) {
        let now = self.now;
        if self.cfg.role == Role::Baby {
            self.talk.talk_level = Some((now, rms));
        }
    }

    /// Baby: the media layer saw talk RTP outside a lease. Once per attempt, without content.
    pub(super) fn on_talk_rtp_outside_grant(&mut self, attempt: u32, out: &mut Vec<LinkAction>) {
        if self.live_handle() != Some(attempt) || self.talk.warned_attempt == Some(attempt) {
            return;
        }
        if self
            .talk
            .baby
            .as_ref()
            .is_some_and(|t| t.attempt == attempt)
        {
            return;
        }
        self.talk.warned_attempt = Some(attempt);
        emit(
            out,
            LinkEvent::SecurityWarning {
                key: WARN_TALK_AUDIO_OUTSIDE_GRANT.to_owned(),
            },
        );
    }

    // ---- parent: messages from the baby ----------------------------------------------------

    pub(super) fn on_talk_grant(&mut self, id: u64, max_ms: u64, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(attempt) = self.live_handle() else {
            return;
        };
        let Some(t) = self.talk.parent.as_mut() else {
            return;
        };
        if t.id != id || !matches!(t.phase, ParentPhase::Requesting { .. }) {
            return;
        }
        let until = now + max_ms.clamp(1, TALK_MAX_MS);
        t.phase = ParentPhase::Granted { until };
        out.push(LinkAction::SetTalkMic {
            attempt,
            enabled: true,
        });
    }

    pub(super) fn on_talk_deny(
        &mut self,
        id: u64,
        reason: Option<TalkDenyReason>,
        out: &mut Vec<LinkAction>,
    ) {
        let now = self.now;
        let Some(t) = self.talk.parent.as_mut() else {
            return;
        };
        if t.id != id || !matches!(t.phase, ParentPhase::Requesting { .. }) {
            return;
        }
        // `rate` while the button is still held: one silent retry a second later.
        if reason == Some(TalkDenyReason::Rate) && !self.talk.rate_retried {
            self.talk.rate_retried = true;
            t.phase = ParentPhase::RateWait {
                at: now + TALK_RATE_MS,
            };
            return;
        }
        self.end_parent_talk(Outcome::Denied(reason), false, false, out);
    }

    /// The baby ended the talk (its limit, or talk-back was switched off there).
    pub(super) fn on_parent_talk_end(
        &mut self,
        id: u64,
        wire: Option<TalkEndWire>,
        out: &mut Vec<LinkAction>,
    ) {
        let now = self.now;
        let Some(t) = self.talk.parent else {
            return;
        };
        if t.id != id {
            return;
        }
        // The baby says why; a peer that does not is read by the clock: an end within a second of
        // the deadline is the limit, anything earlier an early stop.
        let reason = match wire {
            Some(TalkEndWire::Limit) => TalkEndReason::Limit,
            Some(TalkEndWire::SwitchedOff) => TalkEndReason::SwitchedOff,
            Some(TalkEndWire::Link) => TalkEndReason::Stopped,
            Some(TalkEndWire::Released) => TalkEndReason::Released,
            None => match t.phase {
                ParentPhase::Granted { until } | ParentPhase::Talking { until }
                    if now + TALK_LIMIT_SLACK_MS >= until =>
                {
                    TalkEndReason::Limit
                }
                _ => TalkEndReason::SwitchedOff,
            },
        };
        self.end_parent_talk(Outcome::Ended(reason), false, true, out);
    }

    pub(super) fn on_talk_playback(
        &mut self,
        id: u64,
        result: PlaybackResult,
        out: &mut Vec<LinkAction>,
    ) {
        // The result comes seconds into a talk, so the parent may have let go already.
        if self.talk.parent.is_some_and(|t| t.id == id) || self.talk.last_id == Some(id) {
            emit(out, LinkEvent::TalkPlayback { result });
        }
    }

    // ---- parent: ending a talk -------------------------------------------------------------

    /// Ends the parent's talk: `talk_end` if the baby may still play, microphone and ducking off,
    /// the after-talk listen, the event. Every ending goes through here.
    fn end_parent_talk(
        &mut self,
        outcome: Outcome,
        send_end: bool,
        listen: bool,
        out: &mut Vec<LinkAction>,
    ) {
        let Some(t) = self.talk.parent.take() else {
            return;
        };
        self.talk.last_id = Some(t.id);
        let Some(attempt) = self.live_handle() else {
            self.drop_talk_cover(out);
            return;
        };
        if send_end {
            let reason = match outcome {
                Outcome::Ended(TalkEndReason::Limit) => TalkEndWire::Limit,
                Outcome::Ended(TalkEndReason::Stopped | TalkEndReason::LinkLost) => {
                    TalkEndWire::Link
                }
                _ => TalkEndWire::Released,
            };
            self.send_app(
                &DataMessage::TalkEnd {
                    id: t.id,
                    reason: Some(reason),
                },
                out,
            );
        }
        out.push(LinkAction::SetTalkMic {
            attempt,
            enabled: false,
        });
        out.push(LinkAction::SetPlaybackDucked {
            attempt,
            ducked: false,
        });
        self.after_talk(listen, out);
        let state = match outcome {
            Outcome::Ended(reason) => TalkState::Ended { reason },
            Outcome::Denied(reason) => TalkState::Denied { reason },
        };
        emit(out, LinkEvent::TalkChanged { state });
    }

    /// The talk is over: the after-talk listen starts, or, when none follows (a deliberate listen,
    /// a denied talk), the cover of the noise event ends now.
    fn after_talk(&mut self, listen: bool, out: &mut Vec<LinkAction>) {
        if listen {
            self.start_after_listen(out);
        }
        if !self.talk.after_listen_running() {
            self.drop_talk_cover(out);
        }
    }

    /// A parent that was not listening listens for [`TALK_AFTER_LISTEN_MS`] after a talk, as a
    /// normal listen intent that the user can keep or end.
    fn start_after_listen(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        if !self.live_verified() {
            return;
        }
        let ours = self.talk.listen_until.is_some();
        if self.watch.listen_intent && !ours {
            // The parent listens on purpose: the previous state simply resumes.
            return;
        }
        if !self.watch.listen_intent {
            self.watch.listen_intent = true;
            self.send_app(&DataMessage::Listen { enabled: true }, out);
            emit(out, LinkEvent::ListenChanged { enabled: true });
        }
        let until_ms = now + TALK_AFTER_LISTEN_MS;
        self.talk.listen_until = Some(until_ms);
        // The one clock of the countdown: the platforms only show this end and never compute it.
        emit(out, LinkEvent::AfterTalkListenStarted { until_ms });
    }

    // ---- baby: requests --------------------------------------------------------------------

    /// Baby: a `talk_request` from the (trusted) parent.
    pub(super) fn on_talk_request(&mut self, id: u64, out: &mut Vec<LinkAction>) {
        let now = self.now;
        if !self.peer_trusted() {
            return;
        }
        let Some(attempt) = self.live_handle() else {
            return;
        };
        // A repeat of the running talk's request is nothing new.
        if self.talk.baby.as_ref().is_some_and(|t| t.id == id) {
            return;
        }
        let verdict = self.talk_verdict();
        let max_ms = match verdict {
            Ok(max_ms) => max_ms,
            Err(reason) => {
                self.send_app(
                    &DataMessage::TalkDeny {
                        id,
                        reason: Some(reason),
                    },
                    out,
                );
                // The budget wait just changed what the parents may see.
                self.flush_status(out);
                return;
            }
        };
        // Accepted: the noise gate pauses from the chime on. The room before the talk is the
        // baseline of the playback check; the `mic_silent` count starts over.
        self.talk.arb.begin_pause(MonoMs::new(now), self.talk.slot);
        self.audio.zero_since = None;
        let recent: Vec<(u64, f64)> = self.talk.levels.iter().copied().collect();
        let check = PlaybackCheck::start(
            now,
            CheckStart {
                recent: &recent,
                threshold: self.audio.gate.params().threshold,
                noise_event: self.audio.gate.is_loud(),
                raw: self.talk.raw,
                chime: self.talk.settings.chime,
            },
        );
        let chime = self.talk.settings.chime;
        self.talk.baby = Some(BabyTalk {
            attempt,
            id,
            max_ms,
            phase: BabyPhase::Chime {
                deadline: now + TALK_CHIME_TIMEOUT_MS,
            },
            voice_at: None,
            check,
            result_sent: false,
        });
        self.talk.pause_seen = true;
        emit(out, LinkEvent::NoisePaused { paused: true });
        if chime {
            out.push(LinkAction::PlayTalkChime {
                attempt,
                level: self.talk.settings.level,
            });
            self.flush_status(out);
        } else {
            self.start_talk_playback(out);
        }
    }

    /// The baby's answer to a request, in this order: the per-link rate, a parent without a talk
    /// line, the switch, honest playability, then the arbitration (one talker, budget).
    fn talk_verdict(&mut self) -> Result<u64, TalkDenyReason> {
        let now = self.clock();
        self.talk.rate.admit(now)?;
        if !self.talk_line_ok() {
            return Err(TalkDenyReason::Unsupported);
        }
        if !self.talk.settings.enabled {
            return Err(TalkDenyReason::Off);
        }
        if self.talk_muted() {
            return Err(TalkDenyReason::Muted);
        }
        self.talk.arb.admit(now).map(DurationMs::as_millis)
    }

    /// The voice starts: the lease, the grant and the indicator.
    fn start_talk_playback(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let level = self.talk.settings.level;
        let Some(t) = self.talk.baby.as_mut() else {
            return;
        };
        let max_ms = t.max_ms;
        let until = now + max_ms;
        t.phase = BabyPhase::Playing {
            until,
            drain_until: None,
        };
        t.voice_at = Some(now);
        t.check.voice_started(now);
        let (attempt, id) = (t.attempt, t.id);
        out.push(LinkAction::SetTalkPlayback {
            attempt,
            enabled: true,
            level,
            fade_in_ms: TALK_FADE_IN_MS,
            until_ms: until,
        });
        self.send_app(&DataMessage::TalkGrant { id, max_ms }, out);
        emit(
            out,
            LinkEvent::TalkActive {
                active: true,
                duration_ms: 0,
            },
        );
        self.flush_status(out);
    }

    /// Baby: the parent ended the talk.
    pub(super) fn on_baby_talk_end(&mut self, id: u64, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(t) = self.talk.baby.as_mut() else {
            return;
        };
        if t.id != id {
            return;
        }
        match t.phase {
            // Released before the grant: the chime stops, nothing else plays.
            BabyPhase::Chime { .. } => self.stop_baby_talk(true, None, out),
            BabyPhase::Playing { until, drain_until } => {
                if drain_until.is_none() {
                    t.phase = BabyPhase::Playing {
                        until,
                        // The drain never reaches past the deadline (the budget clamp).
                        drain_until: Some((now + TALK_DRAIN_MS).min(until)),
                    };
                }
            }
        }
    }

    /// Stops the baby's talk: playback off (this also cancels a running chime), `talk_end` to the
    /// parent when asked and the link is up, the playback result, the indicator, and the 2 s tail
    /// of the noise pause.
    fn stop_baby_talk(&mut self, live: bool, end: Option<TalkEndWire>, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(mut t) = self.talk.baby.take() else {
            return;
        };
        out.push(LinkAction::SetTalkPlayback {
            attempt: t.attempt,
            enabled: false,
            level: self.talk.settings.level,
            fade_in_ms: 0,
            until_ms: now,
        });
        if live {
            if let Some(reason) = end {
                self.send_app(
                    &DataMessage::TalkEnd {
                        id: t.id,
                        reason: Some(reason),
                    },
                    out,
                );
            }
            if t.voice_at.is_some() && !t.result_sent {
                let result = t.check.finish();
                self.report_playback(t.id, result, out);
            }
        }
        if let Some(at) = t.voice_at {
            emit(
                out,
                LinkEvent::TalkActive {
                    active: false,
                    duration_ms: now.saturating_sub(at),
                },
            );
        }
        if live {
            self.talk.arb.playback_ended(MonoMs::new(now));
            self.flush_status(out);
        } else {
            self.talk.arb.link_dropped(MonoMs::new(now));
        }
    }

    /// Sends the playback result of a talk and counts it: three unconfirmed talks in a row make
    /// the warning, a heard one clears it, an unknown one counts for nothing.
    fn report_playback(&mut self, id: u64, result: PlaybackResult, out: &mut Vec<LinkAction>) {
        self.send_app(&DataMessage::TalkPlayback { id, result }, out);
        match result {
            PlaybackResult::Heard => self.talk.unconfirmed_streak = 0,
            PlaybackResult::Unconfirmed => {
                self.talk.unconfirmed_streak = self.talk.unconfirmed_streak.saturating_add(1);
            }
            PlaybackResult::Unknown => {}
        }
    }

    // ---- baby: levels ----------------------------------------------------------------------

    /// One level sample of the baby's microphone. While the gate is paused it feeds the playback
    /// check and nothing else; otherwise it is kept as the baseline of the next check. Returns
    /// `true` when the pause consumed the sample.
    pub(super) fn talk_audio_level(&mut self, rms: f64) -> bool {
        let now = self.now;
        if self.talk.arb.is_paused() {
            let voice = self
                .talk
                .talk_level
                .filter(|(t, _)| now.saturating_sub(*t) <= TALK_LEVEL_FRESH_MS)
                .map(|(_, l)| l);
            if let Some(t) = self.talk.baby.as_mut() {
                t.check.sample(now, rms, voice);
            }
            return true;
        }
        self.talk.levels.push_back((now, rms));
        while self
            .talk
            .levels
            .front()
            .is_some_and(|(t, _)| now.saturating_sub(*t) > TALK_BASELINE_KEEP_MS)
        {
            self.talk.levels.pop_front();
        }
        false
    }

    // ---- housekeeping and teardown ---------------------------------------------------------

    /// Timers of both roles: the answer timeout, the limit, the silent `rate` retry, the end of the
    /// after-talk listen (parent); the chime timeout, the drain, the lease deadline, the playback
    /// window and the end of the pause (baby).
    pub(super) fn talk_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        match self.cfg.role {
            Role::Parent => self.parent_talk_housekeeping(out),
            Role::Baby => self.baby_talk_housekeeping(out),
        }
    }

    fn parent_talk_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        self.parent_talk_timers(out);
        let now = self.now;
        // A running talk holds the listen: its release re-arms the full length.
        let expired = self.talk.listen_until.is_some_and(|u| now >= u) && !self.parent_talking();
        if expired {
            self.end_after_listen(out);
        }
    }

    /// The after-talk listen is over (its time ran out, or a long outage dropped the listen): the
    /// listen goes off, the end is announced once and the noise event is no longer covered.
    pub(super) fn end_after_listen(&mut self, out: &mut Vec<LinkAction>) {
        self.talk.listen_until = None;
        if self.watch.listen_intent {
            self.watch.listen_intent = false;
            self.send_app(&DataMessage::Listen { enabled: false }, out);
            emit(out, LinkEvent::ListenChanged { enabled: false });
            emit(out, LinkEvent::AfterTalkListenEnded);
        }
        self.drop_talk_cover(out);
    }

    /// The answer timeout, the limit and the silent `rate` retry of the parent's talk.
    fn parent_talk_timers(&mut self, out: &mut Vec<LinkAction>) {
        let Some(t) = self.talk.parent else {
            return;
        };
        let now = self.now;
        match t.phase {
            ParentPhase::Requesting { deadline } if now >= deadline => {
                self.end_parent_talk(Outcome::Ended(TalkEndReason::NoAnswer), true, false, out)
            }
            ParentPhase::Granted { until } | ParentPhase::Talking { until } if now >= until => {
                self.end_parent_talk(Outcome::Ended(TalkEndReason::Limit), true, true, out)
            }
            ParentPhase::RateWait { at } if now >= at => self.retry_rate_limited_request(out),
            _ => {}
        }
    }

    /// The baby said `rate` and the wait is over: ask again with a new id.
    fn retry_rate_limited_request(&mut self, out: &mut Vec<LinkAction>) {
        self.talk.next_id += 1;
        let id = self.talk.next_id;
        if let Some(t) = self.talk.parent.as_mut() {
            t.id = id;
            t.phase = ParentPhase::Requesting {
                deadline: self.now + TALK_ANSWER_TIMEOUT_MS,
            };
        }
        self.send_app(&DataMessage::TalkRequest { id }, out);
    }

    fn baby_talk_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let live = self.live_verified();
        let snapshot = self
            .talk
            .baby
            .as_ref()
            .map(|t| (t.phase, t.id, t.result_sent));
        if let Some((phase, id, result_sent)) = snapshot {
            match phase {
                BabyPhase::Chime { deadline } if now >= deadline => {
                    self.start_talk_playback(out);
                }
                BabyPhase::Playing { until, .. } if now >= until => {
                    // The deadline: the parent's `talk_end` may never come.
                    self.stop_baby_talk(live, Some(TalkEndWire::Limit), out);
                }
                BabyPhase::Playing {
                    drain_until: Some(d),
                    ..
                } if now >= d => self.stop_baby_talk(live, None, out),
                _ if !result_sent => {
                    // The result of the check comes once its window is over, not at the end.
                    let result = self
                        .talk
                        .baby
                        .as_mut()
                        .and_then(|t| t.check.poll(now).inspect(|_| t.result_sent = true));
                    if let Some(result) = result {
                        self.report_playback(id, result, out);
                    }
                }
                _ => {}
            }
        }
        let clock = MonoMs::new(now);
        let ended_here = self.talk.arb.tick(clock);
        if ended_here {
            emit(out, LinkEvent::NoisePaused { paused: false });
        }
        self.follow_hub_talk(ended_here, out);
        let blocked = self.talk.arb.blocked(clock).is_some();
        if blocked != self.talk.blocked_shown {
            self.talk.blocked_shown = blocked;
            self.flush_status(out);
        }
    }

    /// The noise pause and the talker of this link's status follow the arbitration, which another
    /// link of the hub drives too: the gate restarts its hold time when the pause is over (the
    /// link that ended it and every other link alike), and the parent is told what changed.
    fn follow_hub_talk(&mut self, ended_here: bool, out: &mut Vec<LinkAction>) {
        let paused = self.talk.arb.is_paused();
        let other_talks = self.talk_talker() == Talker::Other;
        let mut changed = other_talks != self.talk.other_talker_shown;
        self.talk.other_talker_shown = other_talks;
        if paused != self.talk.pause_seen || ended_here {
            self.talk.pause_seen = paused;
            changed = true;
            if !paused {
                // The gate restarts its hold time, and `mic_silent` counts again from here.
                self.audio.gate.restart_hold(MonoMs::new(self.now));
                self.audio.gate_restart = self.audio.hub_gated;
                self.audio.zero_since = None;
                self.talk.talk_level = None;
            }
        }
        if changed {
            self.flush_status(out);
        }
    }

    /// The link is being stopped on purpose: a running talk ends in the open, with `talk_end`.
    pub(super) fn end_talk_for_stop(&mut self, out: &mut Vec<LinkAction>) {
        match self.cfg.role {
            Role::Parent => {
                self.end_parent_talk(Outcome::Ended(TalkEndReason::Stopped), true, false, out)
            }
            Role::Baby => {
                let live = self.live_verified();
                self.stop_baby_talk(live, Some(TalkEndWire::Link), out);
            }
        }
    }

    /// Called first thing by `close_live`, the one place every teardown of the live attempt passes:
    /// the speaker stops, the parent's microphone closes, the talk is gone on both sides. Nothing is
    /// sent (the attempt is going away); the noise pause keeps its tail.
    pub(super) fn teardown_talk(&mut self, out: &mut Vec<LinkAction>) {
        if self.talk.baby.is_some() {
            self.stop_baby_talk(false, None, out);
        }
        if self.talk.parent.is_some() {
            self.end_parent_talk(Outcome::Ended(TalkEndReason::LinkLost), false, false, out);
        }
        self.talk.pinned_attempt = None;
        self.clear_peer_noise_pause(out);
    }

    /// A pause shown by the baby ends with the link, for the parent that reads it.
    fn clear_peer_noise_pause(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Parent {
            return;
        }
        let Some(status) = self.watch.peer_status.as_mut() else {
            return;
        };
        if status.noise_paused == Some(true) {
            status.noise_paused = None;
            emit(out, LinkEvent::NoisePaused { paused: false });
        }
    }
}
