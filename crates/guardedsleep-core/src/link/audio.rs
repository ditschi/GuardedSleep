//! The baby's microphone: the level samples, the noise gate and the alerts it raises, the
//! microphone path that opens only for a trusted attempt, the phone state the parent reads, and
//! the noise it buffers while the link is down (`audio-monitoring`).

use super::LinkAction;
use super::constants::{
    AUDIO_TAIL_CAP_MS, LEVEL_STALE_MS, MAX_AUDIO_TAIL_MS, MAX_NOISE_HOLD_MS, MIC_SILENT_MS,
    MIN_AUDIO_TAIL_MS, MIN_NOISE_HOLD_MS,
};
use super::event::{LinkEvent, emit};
use super::levels::round4;
use super::state::Link;
use crate::noise::{GateChange, GateParams, MAX_NOISE_THRESHOLD, MIN_NOISE_THRESHOLD, RELEASE_MS};
use crate::protocol::{DataMessage, DeviceStatus, NoiseEventRef, OtherParent, Role};
use crate::time::DurationMs;

impl Link {
    /// One level sample of the baby's microphone, 0..1, about 10 Hz.
    pub(super) fn on_audio_level(&mut self, rms: f64, out: &mut Vec<LinkAction>) {
        self.note_audio_sample();
        // During a talk's noise pause the level is the baby's own speaker: it reaches the playback
        // check only, never the gate or the `mic_silent` count.
        if self.talk_audio_level(rms) {
            return;
        }
        // A level of exactly zero, or no number at all, is the microphone path giving nothing.
        self.track_mic_silence(!rms.is_finite() || rms == 0.0, out);
        let threshold = self.audio.gate.params().threshold;
        self.audio.activity.sample(self.clock(), rms, threshold);
        // Each loud sample behind a loud gate or inside a running tail restarts the audio tail; a
        // sound that never passed the hold, with no tail running, leaves none.
        if rms >= threshold && (self.audio.noise_streaming || self.tail_running()) {
            self.audio.tail_loud_at = Some(self.now);
        }
        if self.audio.hub_gated {
            self.audio.gate_sample = Some(rms);
        } else if let Some(change) = self.audio.gate.sample(self.clock(), rms) {
            self.on_gate_change(change, out);
        }
    }

    /// Notes when the last sample came, and the longest gap inside the current outage.
    fn note_audio_sample(&mut self) {
        let now = self.now;
        if let Some(start) = self.outage.start {
            let gap = now.saturating_sub(self.audio.last_audio_at.unwrap_or(0).max(start));
            self.audio.outage_max_gap = self.audio.outage_max_gap.max(gap);
        }
        self.audio.last_audio_at = Some(now);
        self.audio.audio_seen = true;
    }

    /// Silent samples for [`MIC_SILENT_MS`] make `mic_silent`; any other sample clears it.
    fn track_mic_silence(&mut self, silent: bool, out: &mut Vec<LinkAction>) {
        if silent {
            self.audio.zero_since.get_or_insert(self.now);
            return;
        }
        self.audio.zero_since = None;
        if self.audio.mic_silent {
            self.audio.mic_silent = false;
            self.flush_status(out);
        }
    }

    /// The room got loud (stream audio, log the alert for the outage buffer and tell the parent)
    /// or quiet again.
    fn on_gate_change(&mut self, change: GateChange, out: &mut Vec<LinkAction>) {
        match change {
            GateChange::Loud { rms } => {
                self.audio.noise_streaming = true;
                self.audio.tail_loud_at = Some(self.now);
                self.audio.tail_quiet_at = None;
                self.apply_mic(out);
                self.log_alert(rms);
                self.next_event_id();
                self.send_noise_alert(rms, out);
            }
            GateChange::Quiet => {
                self.audio.noise_streaming = false;
                self.audio.tail_quiet_at = Some(self.now);
                self.apply_mic(out);
            }
        }
    }

    /// A hub member numbers its noise events: the nonce of this start plus a counter.
    fn next_event_id(&mut self) {
        let Some(nonce) = self.audio.event_nonce else {
            return;
        };
        self.audio.event_seq = self.audio.event_seq.wrapping_add(1);
        self.audio.event = Some(NoiseEventRef {
            nonce,
            seq: self.audio.event_seq,
        });
    }

    /// Change the noise gate while running. Out-of-range values are ignored; a running loud state
    /// is kept (see `NoiseGate`).
    pub(super) fn on_set_noise_gate(
        &mut self,
        threshold: f64,
        hold_ms: u64,
        out: &mut Vec<LinkAction>,
    ) {
        let valid = (MIN_NOISE_THRESHOLD..=MAX_NOISE_THRESHOLD).contains(&threshold)
            && (MIN_NOISE_HOLD_MS..=MAX_NOISE_HOLD_MS).contains(&hold_ms);
        if !valid {
            return;
        }
        let params = GateParams {
            threshold,
            hold: DurationMs::new(hold_ms),
        };
        if self.audio.gate.params() == params {
            return;
        }
        self.audio.gate.set_params(params);
        emit(out, LinkEvent::NoiseGateChanged { threshold, hold_ms });
        self.flush_status(out);
    }

    /// Change the audio tail while running. Out-of-range values are ignored. A shorter tail ends
    /// a running one at once (`apply_mic` looks at the new end), never before the gate's release.
    pub(super) fn on_set_audio_tail(&mut self, tail_ms: u64, out: &mut Vec<LinkAction>) {
        if !(MIN_AUDIO_TAIL_MS..=MAX_AUDIO_TAIL_MS).contains(&tail_ms) {
            return;
        }
        // A change alone never opens the audio: an ended tail stays ended under a longer setting.
        if !self.tail_running() {
            self.audio.tail_loud_at = None;
        }
        self.audio.tail_ms = tail_ms;
        self.apply_mic(out);
    }

    /// The audio tail is running: the last loud sample plus the tail (never less than the gate's
    /// release) has not passed, and the gate has not been quiet for the cap.
    fn tail_running(&self) -> bool {
        tail_open(
            self.now,
            self.audio.tail_loud_at,
            self.audio.tail_quiet_at,
            self.audio.tail_ms,
        )
    }

    pub(super) fn apply_mic(&mut self, out: &mut Vec<LinkAction>) {
        // The microphone path opens only for a trusted attempt: verified at the DTLS level and,
        // where a parent is pinned, after the parent proved the secret. A noisy room with no such
        // attempt (an outage, an attempt that has not proven itself) leaves it closed.
        self.note_trust(self.live_verified());
        let probing = self.audio.probe_until.is_some_and(|until| self.now < until);
        let enabled = (self.audio.parent_listen
            || self.audio.noise_streaming
            || self.tail_running()
            || probing)
            && self.live_verified();
        if enabled != self.audio.mic_enabled {
            self.audio.mic_enabled = enabled;
            out.push(LinkAction::SetMicEnabled { enabled });
        }
    }

    /// Remembers when the current trusted connection started.
    fn note_trust(&mut self, trusted: bool) {
        if trusted && !self.audio.trusted {
            self.audio.trusted_since = self.now;
        }
        self.audio.trusted = trusted;
    }

    pub(super) fn merged_status(&self) -> DeviceStatus {
        let mut s = self.audio.platform_status.normalized();
        // Before the first buffer the state is unknown, until 30 s of nothing make it silent.
        s.mic_silent =
            (self.audio.audio_seen || self.audio.mic_silent).then_some(self.audio.mic_silent);
        s.noise_threshold = Some(round4(self.audio.gate.params().threshold));
        s.other_parent = self.audio.other_parent;
        s.manager = self.audio.manage_info.map(|(manager, _)| manager);
        s.manage_changes = self.audio.manage_info.map(|(_, changes)| changes);
        s.send_leak_kbps = self.baby_facts.leak_kbps;
        s.local_candidate = self.baby_facts.candidate;
        s.network = self.baby_facts.network;
        s.no_sound = (self.baby_facts.resume_failures >= 2).then_some(true);
        self.talk_status_fields(&mut s);
        s
    }

    /// Baby: the platform reports its state. An answer to a quiet request goes out even when
    /// nothing changed, because the parent's request ends on it.
    pub(super) fn on_platform_status(
        &mut self,
        status: DeviceStatus,
        answers_request: bool,
        out: &mut Vec<LinkAction>,
    ) {
        self.audio.platform_status = status;
        self.audio.platform_status_seen = true;
        if answers_request {
            self.audio.last_sent_status = None;
        }
        self.flush_status(out);
    }

    /// Baby hub member: the hub's word on the other parent device goes out with the next status.
    pub(super) fn on_set_other_parent(&mut self, state: OtherParent, out: &mut Vec<LinkAction>) {
        self.audio.other_parent = Some(state);
        self.flush_status(out);
    }

    /// Baby hub member: the permission and the run's manage changes go out with the next status.
    pub(super) fn on_set_manage_info(
        &mut self,
        manager: bool,
        changes: u8,
        out: &mut Vec<LinkAction>,
    ) {
        self.audio.manage_info = Some((manager, changes));
        self.flush_status(out);
    }

    pub(super) fn flush_status(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Baby || !self.live_verified() {
            return;
        }
        let s = self.merged_status();
        if self.audio.last_sent_status.as_ref() == Some(&s) {
            return;
        }
        self.send_app(&DataMessage::DeviceStatus(s.clone()), out);
        self.audio.last_sent_status = Some(s);
    }

    pub(super) fn mic_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Baby {
            return;
        }
        self.apply_mic(out);
        if self.mic_gone_silent() {
            self.audio.mic_silent = true;
            self.flush_status(out);
        }
    }

    /// Zero samples, or no buffer at all, for [`MIC_SILENT_MS`], outside a talk's noise pause.
    fn mic_gone_silent(&self) -> bool {
        let exempt = self.audio.mic_silent || self.talk.paused();
        if exempt || !self.audio.trusted {
            return false;
        }
        let zeros = self
            .audio
            .zero_since
            .is_some_and(|z| self.now.saturating_sub(z) >= MIC_SILENT_MS);
        let last_buffer = self
            .audio
            .last_audio_at
            .map_or(self.audio.trusted_since, |at| {
                at.max(self.audio.trusted_since)
            });
        zeros || self.now.saturating_sub(last_buffer) >= MIC_SILENT_MS
    }

    /// The last level is fresh: a buffer came less than [`LEVEL_STALE_MS`] ago.
    pub(super) fn level_is_fresh(&self) -> bool {
        self.audio
            .last_audio_at
            .is_some_and(|at| self.now.saturating_sub(at) < LEVEL_STALE_MS)
    }
}

/// Whether the audio tail of a noise event keeps the microphone path open at `now`: the last loud
/// sample plus the longer of the tail and the gate's release has not passed, and the gate has
/// been quiet for less than [`AUDIO_TAIL_CAP_MS`]. A sound that never passed the hold has no
/// loud sample here, so it has no tail.
pub(super) fn tail_open(
    now: u64,
    loud_at: Option<u64>,
    quiet_at: Option<u64>,
    tail_ms: u64,
) -> bool {
    let Some(loud_at) = loud_at else {
        return false;
    };
    let end = loud_at.saturating_add(tail_ms.max(RELEASE_MS));
    let capped = quiet_at.is_some_and(|q| now >= q.saturating_add(AUDIO_TAIL_CAP_MS));
    now < end && !capped
}
