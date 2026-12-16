//! The microphone: the baby's noise gate and when the platform captures.

use super::{Action, Session};
use crate::noise::GateChange;
use crate::protocol::{DataMessage, Role};

impl Session {
    pub(super) fn on_audio_level(&mut self, rms: f64, out: &mut Vec<Action>) {
        if self.cfg.role != Role::Baby {
            return;
        }
        match self.mic.gate.sample(self.now, rms) {
            Some(GateChange::Loud { rms }) => {
                self.mic.noise_streaming = true;
                self.apply_mic_gate(out);
                let alert = DataMessage::NoiseAlert {
                    rms,
                    t: self.now.as_millis() as f64,
                    probe: false,
                    event: None,
                    reopen: None,
                };
                self.send_app(&alert, out);
            }
            Some(GateChange::Quiet) => {
                self.mic.noise_streaming = false;
                self.apply_mic_gate(out);
            }
            // Only a hub link's gate re-reports.
            Some(GateChange::ReReport { .. }) | None => {}
        }
    }

    /// The microphone runs while the parent listens or the gate is loud.
    pub(super) fn apply_mic_gate(&mut self, out: &mut Vec<Action>) {
        let enabled = self.mic.parent_listen || self.mic.noise_streaming;
        if enabled != self.mic.enabled {
            self.mic.enabled = enabled;
            out.push(Action::SetMicEnabled { enabled });
        }
    }
}
