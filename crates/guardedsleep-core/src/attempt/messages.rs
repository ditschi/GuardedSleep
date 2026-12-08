//! The messages on the DataChannel: the peer's proof before verification, application messages
//! after it.

use super::{Attempt, AttemptEvent};
use crate::protocol::{DataMessage, Role, encode_data_message, parse_data_message};
use crate::time::MonoMs;

impl Attempt {
    pub fn on_data_message(&mut self, now: MonoMs, text: &str) -> Vec<AttemptEvent> {
        self.life.now = now;
        let mut out = Vec::new();
        if self.life.finished {
            return out;
        }
        if self.life.verified {
            self.life.last_alive = self.life.now;
        }
        match parse_data_message(text) {
            Some(DataMessage::PairProof { mac }) => self.on_peer_proof(mac, &mut out),
            Some(msg) => self.on_app_message(msg, &mut out),
            None => {}
        }
        out
    }

    /// The peer's proof is checked as soon as ours is out; an earlier one waits for it.
    fn on_peer_proof(&mut self, mac: String, out: &mut Vec<AttemptEvent>) {
        if self.ignores_peer_proofs() {
            return;
        }
        match self.proof.expected_peer_mac.clone() {
            None => {
                self.proof.early_peer_mac.get_or_insert(mac);
            }
            Some(expected) => self.check_proof(&expected, &mac, out),
        }
    }

    /// Nothing to check without a PSK, and once the proof matched or the attempt verified.
    fn ignores_peer_proofs(&self) -> bool {
        let settled = self.life.verified || self.proof.matched;
        self.cfg.psk.is_none() || settled
    }

    /// Nothing but `pair_proof` is trusted before the PSK binding succeeded.
    fn on_app_message(&mut self, msg: DataMessage, out: &mut Vec<AttemptEvent>) {
        if self.life.verified {
            if let DataMessage::Heartbeat {
                seq,
                ack,
                ack_hold_ms,
                ..
            } = &msg
            {
                self.on_peer_heartbeat(*seq, *ack, *ack_hold_ms);
            }
            out.push(AttemptEvent::Message(msg));
        } else if self.is_early_parent_message(&msg) {
            // The parent sends its proof (or secret) the moment it verified, which can be before
            // the platform reported the DTLS fingerprint that completes our own verification.
            // Keep the latest one; it is delivered right after `Verified`, never before.
            self.proof.early_parent = Some(msg);
        }
    }

    fn is_early_parent_message(&self, msg: &DataMessage) -> bool {
        let from_parent = matches!(
            msg,
            DataMessage::ParentProof { .. } | DataMessage::ParentPin { .. }
        );
        self.cfg.role == Role::Baby && from_parent
    }

    /// Sends an application message on a verified attempt; `None` before verification.
    pub fn encode_app_message(&self, msg: &DataMessage) -> Option<String> {
        (self.life.verified && self.life.dc_open && !self.life.finished)
            .then(|| encode_data_message(msg))
    }
}
