//! Heartbeats and liveness: what a verified attempt sends and how long it waits for the peer.

use super::{Attempt, AttemptEvent};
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
    /// (`quiet-link-no-rtp`). RED stub: always `None`.
    #[cfg_attr(not(test), allow(dead_code))] // RED stub: the green phase reads it from the Link.
    pub fn last_rtt_ms(&self) -> Option<u64> {
        None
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
        out.push(AttemptEvent::SendData(encode_data_message(
            &DataMessage::Heartbeat {
                t: self.life.now.as_millis() as f64,
                seq: self.heartbeat.seq,
                battery: None,
                rms: self.heartbeat.rms,
                loud: self.heartbeat.loud,
                active: self.heartbeat.active,
                ack: None,
                ack_hold_ms: None,
            },
        )));
    }
}
