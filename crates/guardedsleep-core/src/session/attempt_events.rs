//! What the attempt reports and what the session makes of it.

use super::output::emit_state;
use super::{Action, Session, SessionEvent, SessionState};
use crate::attempt::AttemptEvent;
use crate::protocol::{DataMessage, Role};

impl Session {
    pub(super) fn apply(&mut self, events: Vec<AttemptEvent>, out: &mut Vec<Action>) {
        for ev in events {
            self.on_attempt_event(ev, out);
            if self.finished {
                return;
            }
        }
    }

    fn on_attempt_event(&mut self, ev: AttemptEvent, out: &mut Vec<Action>) {
        if let Some(key) = failure_key(&ev) {
            self.fail(key, out);
            return;
        }
        match ev {
            AttemptEvent::Signal(payload) => self.send_signal(payload, out),
            AttemptEvent::SendData(text) => out.push(Action::SendData { text }),
            AttemptEvent::Verified => {
                out.push(Action::Emit {
                    event: SessionEvent::PairingVerified,
                });
                emit_state(out, SessionState::Verified);
            }
            AttemptEvent::HeartbeatRtt { .. } => {}
            AttemptEvent::Message(msg) => self.on_app_message(msg, out),
            AttemptEvent::Failed(reason) => self.fail(&reason, out),
            // Failures of a fixed kind, handled above.
            AttemptEvent::Mismatch | AttemptEvent::DtlsMismatch | AttemptEvent::LivenessLost => {}
        }
    }

    fn on_app_message(&mut self, msg: DataMessage, out: &mut Vec<Action>) {
        match (self.cfg.role, msg) {
            (Role::Baby, DataMessage::Listen { enabled }) => {
                self.mic.parent_listen = enabled;
                self.apply_mic_gate(out);
            }
            (Role::Baby, DataMessage::ProbeTest { .. }) => {
                let probe = DataMessage::NoiseAlert {
                    rms: self.mic.gate.last_rms(),
                    t: self.now.as_millis() as f64,
                    probe: true,
                    event: None,
                };
                self.send_app(&probe, out);
            }
            (Role::Parent, DataMessage::NoiseAlert { rms, probe, .. }) => {
                out.push(Action::Emit {
                    event: SessionEvent::NoiseAlert { rms, probe },
                });
            }
            (
                Role::Parent,
                DataMessage::Heartbeat {
                    seq, rms, battery, ..
                },
            ) => {
                self.link_lost = false;
                out.push(Action::Emit {
                    event: SessionEvent::Heartbeat { seq, rms, battery },
                });
            }
            _ => {}
        }
    }

    pub(super) fn send_app(&self, msg: &DataMessage, out: &mut Vec<Action>) {
        if let Some(text) = self.attempt.encode_app_message(msg) {
            out.push(Action::SendData { text });
        }
    }
}

/// The failure key of an attempt event that always ends the session.
fn failure_key(ev: &AttemptEvent) -> Option<&'static str> {
    match ev {
        AttemptEvent::Mismatch => Some("pair_proof_mismatch"),
        AttemptEvent::DtlsMismatch => Some("dtls_fingerprint_mismatch"),
        AttemptEvent::LivenessLost => Some("heartbeat_stale"),
        _ => None,
    }
}
