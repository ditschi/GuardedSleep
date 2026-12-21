//! What the peer says over the verified DataChannel, and what the link says back
//! (`send_app`). Which messages a device acts on depends on its role.

use super::LinkAction;
use super::constants::{
    CRITICAL_BATTERY_PCT, GATE_REQUEST_RATE_MS, LOW_BATTERY_PCT, PROBE_TONE_HZ, PROBE_TONE_MS,
    PROBE_TONE_RMS, QUIET_RATE_MS,
};
use super::event::GateSource;
use super::event::{LinkEvent, emit};
use super::peer_event::AlertReport;
use super::proofs::ParentName;
use super::state::{Link, Phase};
use crate::noise::GateFields;
use crate::protocol::DeviceName;
use crate::protocol::{DataMessage, DeviceStatus, Role, encode_data_message};

impl Link {
    pub(super) fn on_peer_message(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        // A refused attempt only lingers: it hears nothing.
        if matches!(self.trust.phase, Phase::Refusing { .. }) {
            return;
        }
        // An attempt that has not proved its peer hears nothing but the proof (or the secret).
        if self.trust.proof_due.is_some() {
            return self.on_proof_message(msg, out);
        }
        if msg == DataMessage::StopNotice {
            return self.on_dc_stop(out);
        }
        match self.cfg.role {
            Role::Baby => self.on_message_for_baby(msg, out),
            Role::Parent => self.on_message_for_parent(msg, out),
        }
    }

    fn on_proof_message(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        match msg {
            // The name on a `baby_proof` is display data of later verifications: ignored.
            DataMessage::BabyProof { mac, .. } => self.on_baby_proof(&mac, out),
            DataMessage::ParentProof { mac, name } => {
                self.on_parent_proof(&mac, ParentName(name), out)
            }
            DataMessage::ParentPin {
                secret,
                name,
                check,
            } => self.on_parent_pin(&secret, ParentName(name), check, out),
            // The first pin of a parent is acknowledged, or refused, before any proof exists.
            DataMessage::PinAck { name } => self.on_pin_ack(DeviceName(name), out),
            DataMessage::PlacesFull { mac } => self.on_places_full(&mac, out),
            DataMessage::PlacesRemoved { mac } => self.on_places_removed(&mac, out),
            // The joining parent waits for its proof while the inviter decides, so the answer
            // "not accepted" arrives in this state (`parent-invite/not-this-device`).
            DataMessage::InviteDeclined => self.on_invite_message(msg, out),
            _ => {}
        }
    }

    fn on_message_for_baby(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        match msg {
            DataMessage::Listen { enabled } => self.on_listen_message(enabled, out),
            DataMessage::ProbeTest { .. } => self.on_probe_test(out),
            DataMessage::QuietRequest => self.on_quiet_request(out),
            DataMessage::SetNoiseGate {
                threshold,
                hold_ms,
                window_ms,
            } => self.on_parent_gate_request(
                GateFields {
                    threshold,
                    hold_ms,
                    window_ms,
                },
                out,
            ),
            DataMessage::TalkRequest { id } => self.on_talk_request(id, out),
            DataMessage::TalkEnd { id, .. } => self.on_baby_talk_end(id, out),
            _ => self.on_baby_peer_message(msg, out),
        }
    }

    /// The acknowledgements and pins a parent sends; anything else is a manage message.
    fn on_baby_peer_message(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        match msg {
            DataMessage::ChildState { .. } | DataMessage::ChildStateSeen { .. } => {
                self.on_peer_child_state(msg)
            }
            DataMessage::ReopenJoin => self.on_peer_reopen_join(),
            DataMessage::ParentPin {
                secret,
                name,
                check,
            } => self.on_parent_pin(&secret, ParentName(name), check, out),
            _ => self.on_manage_message(msg, out),
        }
    }

    /// True when `min_ms` have passed since the last applied (baby) or sent (parent) gate request.
    pub(super) fn gate_request_due(&self, min_ms: u64) -> bool {
        self.audio
            .last_gate_request_at
            .is_none_or(|t| self.now.saturating_sub(t) >= min_ms)
    }

    /// A parent's request for its own gate. An untrusted link changes nothing and gets no status
    /// (D2).
    fn on_parent_gate_request(&mut self, fields: GateFields, out: &mut Vec<LinkAction>) {
        // Order matters: only a message that passed trust and range (the window against the
        // stored hold time included) may start the timer. A rejected request gets no status; the
        // parent marks it failed when its timer runs out.
        if !self.peer_trusted() || self.gate_after(fields).is_none() {
            return;
        }
        if self.gate_request_due(GATE_REQUEST_RATE_MS) {
            self.audio.last_gate_request_at = Some(self.now);
            self.on_set_noise_gate(GateSource::Parent, fields, out);
            // Always answer, so the parent can confirm (`answers_request` pattern; D6): the values
            // may already hold, or differ only below the status's four places, and the dedup of
            // `flush_status` makes this harmless when `on_set_noise_gate` sent one already.
            self.audio.last_sent_status = None;
            self.flush_status(out);
        }
    }

    fn on_message_for_parent(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        match msg {
            DataMessage::NoiseAlert { .. }
            | DataMessage::Heartbeat { .. }
            | DataMessage::DeviceStatus(_)
            | DataMessage::MissedEvents { .. } => self.on_baby_report(msg, out),
            DataMessage::TalkGrant { .. }
            | DataMessage::TalkDeny { .. }
            | DataMessage::TalkEnd { .. }
            | DataMessage::TalkPlayback { .. } => self.on_baby_talk_reply(msg, out),
            DataMessage::ChildStateResult { .. } => self.on_child_state_result(msg, out),
            DataMessage::ChildStateOther { .. } => self.on_other_child_state(msg, out),
            DataMessage::PinAck { name } => self.on_pin_ack(DeviceName(name), out),
            DataMessage::Mailboxes { mailboxes } => self.on_mailbox_update(&mailboxes, out),
            _ => self.on_manage_message(msg, out),
        }
    }

    /// The baby's account of its room: alerts, heartbeats, its phone state and the noise it
    /// buffered during an outage.
    fn on_baby_report(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        match msg {
            DataMessage::NoiseAlert {
                rms,
                probe,
                event,
                reopen,
                ..
            } => self.on_peer_noise_alert(
                AlertReport {
                    rms,
                    probe,
                    event,
                    reopen,
                },
                out,
            ),
            DataMessage::Heartbeat {
                seq,
                rms,
                loud,
                active,
                ack,
                ..
            } => self.on_peer_heartbeat(
                PeerHeartbeat {
                    seq,
                    rms,
                    loud,
                    active,
                    acked: ack.is_some(),
                },
                out,
            ),
            DataMessage::DeviceStatus(status) => self.on_peer_status(status, out),
            DataMessage::MissedEvents {
                count,
                max_rms,
                complete,
                down_ms,
            } => emit(
                out,
                LinkEvent::MissedEvents {
                    count,
                    max_rms,
                    complete,
                    down_ms,
                },
            ),
            _ => {}
        }
    }

    /// The baby's answers about a talk.
    fn on_baby_talk_reply(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        match msg {
            DataMessage::TalkGrant { id, max_ms } => self.on_talk_grant(id, max_ms, out),
            DataMessage::TalkDeny { id, reason } => self.on_talk_deny(id, reason, out),
            DataMessage::TalkEnd { id, reason } => self.on_parent_talk_end(id, reason, out),
            DataMessage::TalkPlayback { id, result } => self.on_talk_playback(id, result, out),
            _ => {}
        }
    }

    /// Baby: the parent turned listening on or off.
    fn on_listen_message(&mut self, enabled: bool, out: &mut Vec<LinkAction>) {
        // The baby unit shows "Parent is listening" from this event only.
        if self.audio.parent_listen != enabled {
            self.audio.parent_listen = enabled;
            emit(out, LinkEvent::ListenChanged { enabled });
        }
        self.apply_mic(out);
    }

    /// Baby: the parent asks for one synthetic alert.
    fn on_probe_test(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        self.send_app(
            &DataMessage::NoiseAlert {
                rms: self.audio.gate.last_rms(),
                t: now as f64,
                probe: true,
                event: None,
                reopen: None,
            },
            out,
        );
        self.start_probe_tone(out);
    }

    /// Baby: the test writes its tone into this link's audio, once while one runs. The tone is
    /// no input of the noise gate: the platform measures the level before it mixes it in.
    fn start_probe_tone(&mut self, out: &mut Vec<LinkAction>) {
        if self.audio.probe_until.is_some_and(|until| self.now < until) {
            return;
        }
        self.audio.probe_until = Some(self.now.saturating_add(PROBE_TONE_MS));
        self.apply_mic(out);
        out.push(LinkAction::ProbeTone {
            hz: PROBE_TONE_HZ,
            ms: PROBE_TONE_MS,
            rms: PROBE_TONE_RMS,
        });
    }

    /// Baby: the parent asks the phone to go silent, at most once per [`QUIET_RATE_MS`].
    fn on_quiet_request(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let due = self
            .audio
            .last_quiet_at
            .is_none_or(|t| now.saturating_sub(t) >= QUIET_RATE_MS);
        if due {
            self.audio.last_quiet_at = Some(now);
            out.push(LinkAction::ApplyQuiet);
        } else {
            self.answer_quiet_request(out);
        }
    }

    /// Baby: a request the rate limit dropped still gets the current status, so the parent sees
    /// `quiet_active` at once. Not before the platform reported a first status (an empty one would
    /// read as a web client) and at most once per clock value.
    fn answer_quiet_request(&mut self, out: &mut Vec<LinkAction>) {
        if !self.audio.platform_status_seen || self.audio.last_answer_at == Some(self.now) {
            return;
        }
        self.audio.last_answer_at = Some(self.now);
        self.audio.last_sent_status = None;
        self.flush_status(out);
    }

    /// Parent: a noise alert starts or continues a noise event; a probe alert starts a test event.
    fn on_peer_noise_alert(&mut self, report: AlertReport, out: &mut Vec<LinkAction>) {
        let AlertReport {
            rms, probe, event, ..
        } = report;
        if self.is_known_re_report(&report) {
            self.on_re_report(out);
            return;
        }
        if !probe {
            self.note_peer_event_ref(event);
        }
        // The other parent's state silences this device like a Quiet that never breaks through.
        let paused = !probe && (self.pause_active() || self.silenced_by_peer());
        let (event_id, continued) = if probe {
            self.on_test_alert(out)
        } else {
            self.on_noise_alert(paused, out)
        };
        emit(
            out,
            LinkEvent::NoiseAlert {
                rms,
                probe,
                event_id,
                continued,
            },
        );
    }

    /// Parent: a heartbeat. A loud one keeps the noise event alive.
    fn on_peer_heartbeat(&mut self, hb: PeerHeartbeat, out: &mut Vec<LinkAction>) {
        let PeerHeartbeat {
            seq,
            rms,
            loud,
            active,
            acked,
        } = hb;
        let rtt = if acked { self.live_rtt_ms() } else { None };
        self.quality_heartbeat(rtt);
        if self.heartbeat_is_loud(rms, loud) {
            self.extend_event(out);
        }
        emit(out, LinkEvent::PeerHeartbeat { seq, rms, active });
    }

    /// The baby's `loud` counts like a level at or above the threshold: its gate stays loud
    /// through short pauses between the bursts. The speaker's own sound must not keep a noise
    /// event alive, so the levels of a talk's noise pause are not the room's.
    fn heartbeat_is_loud(&self, rms: Option<f64>, loud: bool) -> bool {
        let status = self.watch.peer_status.as_ref();
        if status.is_some_and(|s| s.noise_paused == Some(true)) {
            return false;
        }
        let threshold = status
            .and_then(|s| s.noise_threshold)
            .unwrap_or(self.cfg.noise_threshold);
        loud || rms.is_some_and(|r| r >= threshold)
    }

    /// Authenticated by the verified attempt, so the attempt can end right away.
    fn on_dc_stop(&mut self, out: &mut Vec<LinkAction>) {
        if self.flow.live.is_none() {
            return;
        }
        // The same stop may still be stored on a mailbox: retire the session so it cannot be used.
        if let Some(session) = self.env.sess.peer_session() {
            self.env.sess.retire(session);
        }
        for m in &mut self.mb.relays {
            m.peer_client = None;
        }
        self.stop_peer(out);
    }

    /// Parent: whether this link may change the baby's gate (a pinned parent whose first-pairing
    /// window is over, `parent-adjusts-sensitivity` D2); told with the first status and on change.
    fn tell_gate_control(&mut self, out: &mut Vec<LinkAction>) {
        let allowed = self.requires_peer_tag();
        if self.watch.gate_control.replace(allowed) != Some(allowed) {
            emit(out, LinkEvent::GateControl { allowed });
        }
    }

    /// Parent: the baby's phone state. Emits the status (always), a pause of noise detection,
    /// a charger pulled out, and the battery levels.
    fn on_peer_status(&mut self, status: DeviceStatus, out: &mut Vec<LinkAction>) {
        let previous = self.watch.peer_status.replace(status.clone());
        // Every status is an event, also an unchanged one: it is the baby's answer to a quiet
        // request, and the parent's request state ends on it.
        emit(
            out,
            LinkEvent::PeerStatus {
                status: status.clone(),
            },
        );
        self.tell_gate_control(out);
        self.confirm_gate_request(&status, out);
        self.check_gate_undo(&status, out);
        let was_paused = previous
            .as_ref()
            .is_some_and(|p| p.noise_paused == Some(true));
        let is_paused = status.noise_paused == Some(true);
        if was_paused != is_paused {
            emit(out, LinkEvent::NoisePaused { paused: is_paused });
        }
        let was_charging = previous.as_ref().and_then(|p| p.charging) == Some(true);
        if was_charging && status.charging == Some(false) {
            emit(out, LinkEvent::ChargerUnplugged);
        }
        self.check_battery(&status, out);
    }

    /// `LowBattery` once per crossing: below 15 % and not charging, or below 5 %.
    fn check_battery(&mut self, status: &DeviceStatus, out: &mut Vec<LinkAction>) {
        let Some(pct) = status.battery_pct else {
            return;
        };
        let charging = status.charging == Some(true);
        let critical = pct < CRITICAL_BATTERY_PCT;
        self.battery_critical(pct, critical, out);
        let low = is_low_battery(pct, charging, critical);
        let recovered = pct >= LOW_BATTERY_PCT || charging;
        self.battery_low(pct, low, recovered, out);
    }

    fn battery_critical(&mut self, pct: u8, critical: bool, out: &mut Vec<LinkAction>) {
        if !critical {
            self.watch.critical_fired = false;
            return;
        }
        if self.watch.critical_fired {
            return;
        }
        self.watch.critical_fired = true;
        self.watch.low_fired = true;
        emit(
            out,
            LinkEvent::LowBattery {
                pct,
                critical: true,
            },
        );
    }

    fn battery_low(&mut self, pct: u8, low: bool, recovered: bool, out: &mut Vec<LinkAction>) {
        if low && !self.watch.low_fired {
            self.watch.low_fired = true;
            emit(
                out,
                LinkEvent::LowBattery {
                    pct,
                    critical: false,
                },
            );
        }
        if recovered {
            self.watch.low_fired = false;
        }
    }

    /// Sends one application message over the live attempt's DataChannel. True if it was handed
    /// to the attempt, false if it was dropped.
    pub(super) fn send_app(&self, msg: &DataMessage, out: &mut Vec<LinkAction>) -> bool {
        // Nothing but the proof messages (the pin, its acknowledgement, the proofs) goes to an attempt whose parent is not proven yet.
        if self.trust.proof_due.is_some() && !is_proof_message(msg) {
            return false;
        }
        if let Some(live) = self.flow.live.as_ref()
            && live.attempt.encode_app_message(msg).is_some()
        {
            out.push(LinkAction::SendData {
                attempt: live.attempt.handle(),
                text: encode_data_message(msg),
            });
            return true;
        }
        false
    }

    /// Baby: sends a live (not probe) noise alert and, only if it was handed to a trusted attempt,
    /// tells the platform with `NoiseAlertSent`.
    pub(super) fn send_noise_alert(&self, rms: f64, out: &mut Vec<LinkAction>) {
        self.send_alert_message(rms, false, out);
    }

    /// Baby: the alert of a link and whether it is a short re-report of the event named in it
    /// (`reopen`). True if it was handed to a trusted attempt.
    pub(super) fn send_alert_message(
        &self,
        rms: f64,
        reopen: bool,
        out: &mut Vec<LinkAction>,
    ) -> bool {
        let msg = DataMessage::NoiseAlert {
            rms,
            t: self.now as f64,
            probe: false,
            event: self.audio.event,
            reopen: reopen.then_some(true),
        };
        let sent = self.send_app(&msg, out);
        if sent {
            emit(out, LinkEvent::NoiseAlertSent { rms });
        }
        sent
    }
}

/// The fields of a baby heartbeat the parent acts on.
struct PeerHeartbeat {
    seq: u64,
    rms: Option<f64>,
    loud: bool,
    active: bool,
    /// The heartbeat acknowledged one of ours.
    acked: bool,
}

/// The messages an attempt may still send while its parent is not proven: the acknowledgement of
/// the secret and the two proofs.
fn is_proof_message(msg: &DataMessage) -> bool {
    matches!(
        msg,
        DataMessage::PinAck { .. }
            | DataMessage::ParentPin { .. }
            | DataMessage::PlacesFull { .. }
            | DataMessage::PlacesRemoved { .. }
            | DataMessage::ParentProof { .. }
            | DataMessage::BabyProof { .. }
            | DataMessage::InviteDeclined
    )
}

fn is_low_battery(pct: u8, charging: bool, critical: bool) -> bool {
    if charging || critical {
        return false;
    }
    pct < LOW_BATTERY_PCT
}

#[cfg(test)]
impl Link {
    /// A message of the parent reaches the baby's link (the hub tests of the manage requests).
    pub(crate) fn baby_message_for_test(&mut self, msg: DataMessage) {
        let mut out = Vec::new();
        self.on_message_for_baby(msg, &mut out);
    }
}
