//! The entry point of the link: one input in, the actions out. Decides which inputs a link in
//! its current mode takes and hands each to the step that owns it.

use super::ChannelPlan;
use super::LinkAction;
use super::LinkEvent;
use super::LinkInput;
use super::alert_sequence::AlertSetting;
use super::constants::GATE_REQUEST_PARENT_RATE_MS;
use super::event::{GateSource, emit};
use super::gate_undo::GateValues;
use super::group::{Group, group_of};
use super::routing_probe as probe;
use super::state::{Link, Mode};
use super::talk_flow::TalkSettings;
use crate::attempt::{Attempt, AttemptEvent, Description};
use crate::noise::GateFields;
use crate::output::OutputEvent;
use crate::protocol::{DataMessage, Role};
use crate::time::MonoMs;

/// What a link does with an input, by its mode.
enum Route {
    /// The mode takes no such input.
    Drop,
    /// A setting or the listener report of the baby platform: taken before `start` too, and no
    /// timer runs for it.
    Settings,
    Run,
}

impl Link {
    /// The time of the input in progress as the core's clock type.
    pub(super) fn clock(&self) -> MonoMs {
        MonoMs::new(self.now)
    }

    /// Feeds one input at `now_ms` (monotonic) and returns what the platform has to do. The link
    /// never moves its clock backwards: an earlier reading counts as the latest one.
    pub fn handle(&mut self, now_ms: u64, input: LinkInput) -> Vec<LinkAction> {
        self.now = now_ms.max(self.now);
        let mut out = Vec::new();
        match self.route(&input) {
            Route::Drop => {}
            Route::Settings => self.dispatch(input, &mut out),
            Route::Run => match input {
                // A plain setter: no timers run, so reporting the clock never moves anything.
                LinkInput::WallClock { unix_s } => {
                    probe::reached(Group::Handle);
                    self.set_wall_clock(unix_s)
                }
                input => {
                    self.dispatch(input, &mut out);
                    self.pump(&mut out);
                }
            },
        }
        self.append_outputs(&mut out);
        out
    }

    /// Parent: appends the copies for the user's outputs after every other action of this input,
    /// so they never delay an alert effect. The platform renders them with its wall clock.
    fn append_outputs(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Parent {
            return;
        }
        // The level of a report belongs to the start event of the same batch, which comes first.
        for a in out.iter() {
            if let LinkAction::Emit {
                event:
                    LinkEvent::NoiseAlert {
                        rms, probe: false, ..
                    },
            } = a
            {
                self.outputs.note_noise_level(*rms);
            }
        }
        let copies: Vec<OutputEvent> = out
            .iter()
            .filter_map(|a| match a {
                LinkAction::Emit { event } => Some(event),
                _ => None,
            })
            .flat_map(|event| self.outputs.observe(self.now, event))
            .collect();
        out.extend(copies.into_iter().map(|event| LinkAction::Output { event }));
    }

    fn route(&self, input: &LinkInput) -> Route {
        let starting = matches!(input, LinkInput::Start { .. });
        match &self.mode {
            Mode::Idle if input.is_talk_setting() => Route::Settings,
            // Recorded only: every socket is closed, so nothing is opened or sent before `start`.
            Mode::Idle
                if matches!(
                    input,
                    LinkInput::LanListener { .. } | LinkInput::LanListenerStopped
                ) =>
            {
                Route::Settings
            }
            Mode::Idle if starting => Route::Run,
            Mode::Failed(_) if matches!(input, LinkInput::Stop) => Route::Run,
            // A parent that was told "places full" is stopped, like an idle one: the user may start it
            // again (join on request) once a place is free.
            Mode::PlacesFull if starting => Route::Run,
            Mode::Running if !starting => Route::Run,
            _ => Route::Drop,
        }
    }

    fn dispatch(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        match group_of(&input) {
            // `handle` sets the wall clock itself and never hands it on.
            Group::Handle => {}
            Group::Lifecycle => self.lifecycle_input(input, out),
            Group::Mailbox => self.mailbox_input(input, out),
            Group::Attempt => self.attempt_input(input, out),
            Group::Baby => self.baby_input(input, out),
            Group::Parent => self.parent_input(input, out),
            Group::ParentTalk => self.parent_talk_input(input, out),
            Group::BabyTalk => self.baby_talk_input(input, out),
        }
    }

    fn lifecycle_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        probe::reached(Group::Lifecycle);
        match input {
            LinkInput::Start { entropy } => self.on_start(entropy, out),
            LinkInput::Stop => self.on_stop(out),
            LinkInput::AcknowledgeAlarm => self.on_acknowledge(out),
            LinkInput::AcknowledgePeerStopped => self.on_acknowledge_peer_stopped(out),
            LinkInput::KeepTrying => self.on_keep_trying(),
            LinkInput::NetworkAvailable => self.on_network_available(out),
            // Time alone moves the link: `handle` pumps after every input.
            LinkInput::Tick => {}
            _ => probe::ignored(Group::Lifecycle),
        }
    }

    fn mailbox_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        probe::reached(Group::Mailbox);
        match input {
            LinkInput::MailboxOpened { id } => self.on_signaling_opened(id, out),
            LinkInput::MailboxFrame { id, bytes } => self.on_signaling_text(id, &bytes, out),
            LinkInput::MailboxClosed { id, .. } => self.on_signaling_closed(id, out),
            LinkInput::LanCandidate { host, port } => self.on_lan_candidate(&host, port),
            LinkInput::LanListener { host, port, join } => {
                self.on_lan_listener((&host, port), join, out)
            }
            LinkInput::LanListenerStopped => self.on_lan_listener_stopped(out),
            _ => probe::ignored(Group::Mailbox),
        }
    }

    fn attempt_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        probe::reached(Group::Attempt);
        match input {
            LinkInput::AttemptLocalDescription {
                attempt,
                sdp_type,
                sdp,
            } => self.feed_attempt(attempt, out, |a, now| {
                // A type that is neither offer nor answer is dropped, as the attempt would.
                Description::parse(&sdp_type, &sdp)
                    .map_or_else(Vec::new, |d| a.on_local_description(now, d))
            }),
            LinkInput::AttemptLocalIce { attempt, candidate } => {
                self.feed_attempt(attempt, out, |a, _| a.on_local_ice(candidate))
            }
            LinkInput::AttemptDataOpen { attempt } => self.on_attempt_data_open(attempt, out),
            LinkInput::AttemptDataMessage { attempt, text } => {
                self.count_oversize_child_state(&text);
                self.feed_attempt(attempt, out, |a, now| a.on_data_message(now, &text))
            }
            LinkInput::AttemptDataClosed { attempt } => {
                self.feed_attempt(attempt, out, |a, _| a.on_data_closed())
            }
            LinkInput::AttemptDtlsFingerprint {
                attempt,
                fingerprint,
            } => self.feed_attempt(attempt, out, |a, now| {
                a.on_dtls_fingerprint(now, &fingerprint)
            }),
            LinkInput::AttemptPcState { attempt, state } => {
                self.feed_attempt(attempt, out, |a, _| a.on_pc_state(&state))
            }
            other => self.quality_input(other, out),
        }
    }

    /// Hands a callback to the live attempt `handle` and processes what it reports. A callback of
    /// any other (closed) attempt is dropped.
    fn feed_attempt(
        &mut self,
        handle: u32,
        out: &mut Vec<LinkAction>,
        feed: impl FnOnce(&mut Attempt, MonoMs) -> Vec<AttemptEvent>,
    ) {
        let now = self.clock();
        let Some(live) = self.live_mut(handle) else {
            return;
        };
        let events = feed(&mut live.attempt, now);
        self.process(events, out);
    }

    fn on_attempt_data_open(&mut self, handle: u32, out: &mut Vec<LinkAction>) {
        let now = self.clock();
        let Some(live) = self.live_mut(handle) else {
            return;
        };
        let events = live.attempt.on_data_open(now);
        // Only the live handle counts: a stale callback must not disarm the resend of the new
        // attempt (`link-supervision`, late callbacks).
        self.env.resend = None;
        self.process(events, out);
    }

    /// A refused setting is ignored: the UI validates with `AlertSetting::custom`, this is the
    /// second line of defence.
    fn on_set_alert_setting(&mut self, vibration: ChannelPlan, sound: ChannelPlan) {
        if let Ok(setting) = AlertSetting::custom(vibration, sound) {
            self.watch.setting = setting;
        }
    }

    /// The baby's own inputs: the microphone level, the phone state and the noise gate.
    fn baby_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        probe::reached(Group::Baby);
        if self.cfg.role != Role::Baby {
            return;
        }
        match input {
            LinkInput::AudioLevel { rms } => self.on_audio_level(rms, out),
            LinkInput::DeviceStatus { status } => self.on_platform_status(status, false, out),
            LinkInput::QuietApplied { state } => self.on_platform_status(state, true, out),
            LinkInput::QuietSendLeak { kbps } => self.on_quiet_send_leak(kbps, out),
            LinkInput::AudioResumeFailed => self.on_audio_resume_failed(out),
            hub_word @ (LinkInput::SetOtherParent { .. } | LinkInput::SetManageInfo { .. }) => {
                self.on_hub_word(hub_word, out)
            }
            other => self.baby_setting(other, out),
        }
    }

    /// The settings of the noise gate and the audio tail; any other input is ignored.
    fn baby_setting(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        match input {
            LinkInput::SetNoiseGate {
                threshold,
                hold_ms,
                window_ms,
            } => self.on_set_noise_gate(
                GateSource::Local,
                GateFields {
                    window_ms,
                    ..both_fields(threshold, hold_ms)
                },
                out,
            ),
            LinkInput::RestoreOwnGate {
                threshold,
                hold_ms,
                window_ms,
            } => self.on_set_noise_gate(
                GateSource::Parent,
                GateFields {
                    window_ms: Some(window_ms),
                    ..both_fields(threshold, hold_ms)
                },
                out,
            ),
            LinkInput::SetAudioTail { tail_ms } => self.on_set_audio_tail(tail_ms, out),
            _ => probe::ignored(Group::Baby),
        }
    }

    /// What the baby hub tells this member's parent in the status.
    fn on_hub_word(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        match input {
            LinkInput::SetOtherParent { state, gate } => self.on_set_other_parent(state, gate, out),
            LinkInput::SetManageInfo { manager, changes } => {
                self.on_set_manage_info(manager, changes, out)
            }
            _ => {}
        }
    }

    /// The parent asks the baby for its own gate; a request out of range or empty is dropped.
    fn request_noise_gate(&mut self, fields: GateFields, out: &mut Vec<LinkAction>) {
        let Some(set) = GateValues::validated(fields) else {
            return;
        };
        let prior = self.gate_values_before(&set);
        // A newer change of the user ends the undo of the older one, whatever happens to it.
        if self.send_gate_request(set, prior, out) {
            self.end_gate_undo(out);
        }
    }

    /// Sends a request for the parent's own gate; `prior` is what an undo would restore. Whether
    /// it went out.
    pub(super) fn send_gate_request(
        &mut self,
        set: GateValues,
        prior: Option<GateValues>,
        out: &mut Vec<LinkAction>,
    ) -> bool {
        if !self.gate_request_due(GATE_REQUEST_PARENT_RATE_MS) {
            emit(out, LinkEvent::NoiseGateRequestTooSoon);
            return false;
        }
        let message = DataMessage::SetNoiseGate {
            threshold: set.threshold,
            hold_ms: set.hold_ms,
            window_ms: set.window_ms,
        };
        if self.send_app(&message, out) {
            self.audio.last_gate_request_at = Some(self.now);
            self.begin_gate_request(&set, prior, out);
            true
        } else {
            // Never sent: no timer, and an older request must not be confirmed later.
            self.fail_gate_request(out);
            false
        }
    }

    /// The parent's controls over listening, snoozing, noise alerts and the quiet request.
    fn parent_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        probe::reached(Group::Parent);
        if self.cfg.role != Role::Parent {
            return;
        }
        match input {
            LinkInput::SetListen { enabled } => self.on_set_listen(enabled, out),
            LinkInput::ExtendListen => self.on_extend_listen(out),
            LinkInput::RequestProbe => self.on_request_probe(out),
            LinkInput::RequestRejoin => {
                self.send_app(&DataMessage::ReopenJoin, out);
            }
            LinkInput::RequestQuiet => {
                self.send_app(&DataMessage::QuietRequest, out);
            }
            LinkInput::RequestNoiseGate {
                threshold,
                hold_ms,
                window_ms,
            } => self.request_noise_gate(
                GateFields {
                    threshold,
                    hold_ms,
                    window_ms,
                },
                out,
            ),
            LinkInput::UndoNoiseGate => self.on_undo_noise_gate(out),
            _ => self.parent_alert_input(input, out),
        }
    }

    /// The parent's own alert setting and its answers to a noise alert; anything else goes on to
    /// the ambient controls.
    fn parent_alert_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        match input {
            LinkInput::SetAlertSetting { vibration, sound } => {
                self.on_set_alert_setting(vibration, sound)
            }
            LinkInput::AcknowledgeNoise => self.on_acknowledge_noise(),
            LinkInput::StartChildState { mode } => self.on_start_child_state(mode, out),
            LinkInput::EndChildState { reason } => self.on_end_child_state(reason, out),
            LinkInput::ConfirmChildState => self.on_confirm_child_state(out),
            LinkInput::AlertsOn => self.on_alerts_on(out),
            _ => self.parent_ambient_input(input, out),
        }
    }

    /// The start-volume controls and the room measurement (`adapt-alert-volume-to-surroundings`);
    /// anything else goes on to the pause controls.
    fn parent_ambient_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        match input {
            LinkInput::SetAdaptStartVolume { enabled } => self.watch.ambient.adapt = enabled,
            LinkInput::SetFixedStartLevel { step } => self.watch.ambient.fixed = step,
            LinkInput::SetMicrophoneAllowed { allowed } => self.watch.ambient.mic_allowed = allowed,
            LinkInput::SetSpeakerRoute { speaker } => self.watch.ambient.off_speaker = !speaker,
            LinkInput::AmbientFrames { values } => self.on_ambient_answer(Some(&values)),
            LinkInput::AmbientUnavailable => self.on_ambient_answer(None),
            _ => self.parent_pause_input(input, out),
        }
    }

    /// The pause controls (design D5); anything else reaching the parent group is ignored.
    fn parent_pause_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        match input {
            LinkInput::StartPause => self.on_start_pause(out),
            LinkInput::ExtendPause => self.on_extend_pause(out),
            LinkInput::EndPause => self.on_end_pause(out),
            LinkInput::RestorePause { until_ms } => self.on_restore_pause(until_ms, out),
            LinkInput::RestoreSoftWindow { until_ms } => self.on_restore_soft_window(until_ms),
            _ => self.parent_manage_input(input, out),
        }
    }

    /// The manager's requests to the baby unit; anything else reaching the parent group is ignored.
    fn parent_manage_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        match input {
            LinkInput::RequestManageList => {
                self.send_app(&DataMessage::ManageListRequest, out);
            }
            LinkInput::RemoveParentDevice { id } => {
                self.send_app(&DataMessage::ManageRemove { id }, out);
            }
            LinkInput::RequestInvite => {
                self.send_app(&DataMessage::InviteRequest, out);
            }
            LinkInput::CancelInvite => {
                self.send_app(&DataMessage::InviteCancel, out);
            }
            LinkInput::ConfirmInvite { accept } => {
                self.send_app(&DataMessage::InviteConfirm { accept }, out);
            }
            _ => probe::ignored(Group::Parent),
        }
    }

    fn parent_talk_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        probe::reached(Group::ParentTalk);
        if self.cfg.role != Role::Parent {
            return;
        }
        match input {
            LinkInput::SetTalk { pressed } => self.on_set_talk(pressed, out),
            LinkInput::TalkMicAttached => self.on_talk_mic_attached(out),
            LinkInput::TalkMicFailed => self.on_talk_mic_failed(out),
            LinkInput::AlertPreemptsTalk => self.on_alert_preempts_talk(out),
            _ => probe::ignored(Group::ParentTalk),
        }
    }

    fn baby_talk_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        probe::reached(Group::BabyTalk);
        if self.cfg.role != Role::Baby {
            return;
        }
        match input {
            LinkInput::TalkChimeDone { attempt } => self.on_talk_chime_done(attempt, out),
            LinkInput::SetTalkBack {
                enabled,
                level,
                chime,
            } => self.on_set_talk_back(TalkSettings::new(enabled, level, chime), out),
            LinkInput::TalkSettingsOpened => self.on_talk_settings_opened(out),
            LinkInput::SetTalkMuted { muted } => self.on_set_talk_muted(muted, out),
            LinkInput::SetRawCapture { raw } => self.on_set_raw_capture(raw),
            LinkInput::TalkRtpOutsideGrant { attempt } => {
                self.on_talk_rtp_outside_grant(attempt, out)
            }
            LinkInput::TalkLevel { rms } => self.on_talk_level(rms),
            _ => probe::ignored(Group::BabyTalk),
        }
    }
}

/// A change of threshold and hold time that carries no window (the baby's own Settings).
fn both_fields(threshold: f64, hold_ms: u64) -> GateFields {
    GateFields {
        threshold: Some(threshold),
        hold_ms: Some(hold_ms),
        window_ms: None,
    }
}
