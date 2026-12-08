//! Heartbeats and liveness: what a verified attempt sends and how long it waits for the peer.

use super::{Attempt, AttemptEvent, SENT_MEMORY};
use crate::protocol::{DataMessage, encode_data_message};
use crate::time::MonoMs;

impl Attempt {
    /// Baby: RMS to put into outgoing heartbeats.
    pub fn set_heartbeat_rms(&mut self, rms: Option<f64>) {
        self.heartbeat.rms = rms;
    }

    /// Baby: whether the noise gate is loud, for outgoing heartbeats.
    pub fn set_heartbeat_loud(&mut self, loud: bool) {
        self.heartbeat.loud = loud;
    }

    /// Baby: whether the room is active, for outgoing heartbeats.
    pub fn set_heartbeat_active(&mut self, active: bool) {
        self.heartbeat.active = active;
    }

    /// The latest round-trip time measured from a heartbeat `ack`, in milliseconds
    /// (`quiet-link-no-rtp`): our own clock at the ack, minus our send time of the acked
    /// heartbeat, minus the time the peer held it. No clocks are compared across devices.
    pub fn last_rtt_ms(&self) -> Option<u64> {
        self.heartbeat.last_rtt_ms
    }

    /// A peer heartbeat arrived: remember it for our next `ack` and, when it acknowledges one of
    /// ours, take the round-trip time.
    pub(super) fn on_peer_heartbeat(&mut self, seq: u64, ack: Option<u64>, hold_ms: Option<u64>) {
        let now = self.life.now;
        self.heartbeat.to_ack = Some((seq, now));
        let Some(acked) = ack else { return };
        let sent_at = self
            .heartbeat
            .sent
            .iter()
            .find(|(s, _)| *s == acked)
            .map(|(_, at)| *at);
        if let Some(at) = sent_at {
            let held = hold_ms.unwrap_or(0);
            self.heartbeat.last_rtt_ms = Some(now.since(at).as_millis().saturating_sub(held));
        }
    }

    pub fn tick(&mut self, now: MonoMs) -> Vec<AttemptEvent> {
        self.life.now = now;
        let mut out = Vec::new();
        if self.life.finished {
            return out;
        }
        if self.life.verified {
            self.tick_verified(&mut out);
        } else {
            self.tick_unverified(&mut out);
        }
        out
    }

    fn tick_unverified(&mut self, out: &mut Vec<AttemptEvent>) {
        if self.life.now.since(self.life.created_at) >= self.cfg.attempt_timeout {
            self.fail("attempt_timeout", out);
        }
    }

    fn tick_verified(&mut self, out: &mut Vec<AttemptEvent>) {
        if self.life.now.since(self.life.last_alive) > self.cfg.liveness {
            self.life.finished = true;
            out.push(AttemptEvent::LivenessLost);
            return;
        }
        if self.life.dc_open && self.life.now >= self.heartbeat.next_at {
            self.send_heartbeat(out);
        }
    }

    pub(super) fn send_heartbeat(&mut self, out: &mut Vec<AttemptEvent>) {
        self.heartbeat.seq += 1;
        self.heartbeat.next_at = self.life.now.after(self.cfg.heartbeat_interval);
        let (ack, ack_hold_ms) = match self.heartbeat.to_ack.take() {
            Some((peer_seq, at)) => (Some(peer_seq), Some(self.life.now.since(at).as_millis())),
            None => (None, None),
        };
        if self.heartbeat.sent.len() >= SENT_MEMORY {
            self.heartbeat.sent.pop_front();
        }
        self.heartbeat
            .sent
            .push_back((self.heartbeat.seq, self.life.now));
        out.push(AttemptEvent::SendData(encode_data_message(
            &DataMessage::Heartbeat {
                t: self.life.now.as_millis() as f64,
                seq: self.heartbeat.seq,
                battery: None,
                rms: self.heartbeat.rms,
                loud: self.heartbeat.loud,
                active: self.heartbeat.active,
                ack,
                ack_hold_ms,
            },
        )));
    }
}
