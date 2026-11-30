//! The entry point of the session: one input in, the actions out.

use super::output::emit_state;
use super::{Action, Input, Session, SessionState};
use crate::attempt::{AttemptEvent, Description};
use crate::protocol::{DataMessage, Role, encode_hello};
use crate::time::MonoMs;

/// Heartbeat RMS values are sent with four decimals.
fn round4(x: f64) -> f64 {
    (x * 10_000.0).round() / 10_000.0
}

impl Session {
    pub fn handle(&mut self, now_ms: u64, input: Input) -> Vec<Action> {
        let mut out = Vec::new();
        if self.finished {
            return out;
        }
        self.now = MonoMs::new(now_ms);
        match input {
            Input::SignalingOpen | Input::SignalingMessage { .. } | Input::SignalingClosed => {
                self.signaling_input(input, &mut out)
            }
            Input::LocalDescription { .. }
            | Input::LocalIceCandidate { .. }
            | Input::DataChannelOpen
            | Input::DataChannelMessage { .. }
            | Input::DataChannelClosed
            | Input::PeerConnectionState { .. }
            | Input::Tick => self.attempt_input(input, &mut out),
            Input::AudioLevel { rms } => self.on_audio_level(rms, &mut out),
            Input::SetListen { .. } | Input::RequestProbe => self.parent_input(input, &mut out),
            Input::Close => self.on_close(&mut out),
        }
        out
    }

    fn signaling_input(&mut self, input: Input, out: &mut Vec<Action>) {
        match input {
            Input::SignalingOpen => {
                out.push(Action::SendSignaling {
                    text: encode_hello(self.cfg.role, &self.cfg.room_id),
                });
                emit_state(out, SessionState::Connecting);
            }
            Input::SignalingMessage { text } => self.on_server_message(&text, out),
            // Once verified the media path is peer-to-peer; losing signaling is not fatal.
            Input::SignalingClosed if !self.attempt.is_verified() => {
                self.fail("signaling_closed", out)
            }
            _ => {}
        }
    }

    fn attempt_input(&mut self, input: Input, out: &mut Vec<Action>) {
        let now = self.now;
        let events = match input {
            Input::LocalDescription { sdp_type, sdp } => Description::parse(&sdp_type, &sdp)
                .map_or_else(Vec::new, |d| self.attempt.on_local_description(now, d)),
            Input::LocalIceCandidate { candidate } => self.attempt.on_local_ice(candidate),
            Input::DataChannelOpen => self.attempt.on_data_open(now),
            Input::DataChannelMessage { text } => self.attempt.on_data_message(now, &text),
            Input::DataChannelClosed => self.attempt.on_data_closed(),
            Input::PeerConnectionState { state } => self.on_pc_state(&state, out),
            Input::Tick => self.on_tick(),
            _ => return,
        };
        self.apply(events, out);
    }

    fn on_pc_state(&mut self, state: &str, out: &mut Vec<Action>) -> Vec<AttemptEvent> {
        if state == "connected" {
            emit_state(out, SessionState::Connected);
        }
        self.attempt.on_pc_state(state)
    }

    /// A baby puts its current noise level into the heartbeat the tick may send.
    fn on_tick(&mut self) -> Vec<AttemptEvent> {
        if self.cfg.role == Role::Baby {
            let rms = round4(self.mic.gate.last_rms());
            self.attempt.set_heartbeat_rms(Some(rms));
        }
        self.attempt.tick(self.now)
    }

    /// The parent's requests to the baby unit; only a parent sends them.
    fn parent_input(&mut self, input: Input, out: &mut Vec<Action>) {
        if self.cfg.role != Role::Parent {
            return;
        }
        match input {
            Input::SetListen { enabled } => self.send_app(&DataMessage::Listen { enabled }, out),
            Input::RequestProbe => self.send_app(
                &DataMessage::ProbeTest {
                    t: self.now.as_millis() as f64,
                },
                out,
            ),
            _ => {}
        }
    }
}
