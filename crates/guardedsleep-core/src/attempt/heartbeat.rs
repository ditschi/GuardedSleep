//! Heartbeats and liveness: what a verified attempt sends and how long it waits for the peer.

use super::SENT_HEARTBEATS_KEPT;
use super::{Attempt, AttemptEvent};
use crate::protocol::{DataMessage, HeartbeatAck, encode_data_message};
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
        let ack = self.heartbeat.peer_last.map(|(seq, arrived)| HeartbeatAck {
            seq,
            hold_ms: self.life.now.since(arrived).as_millis(),
        });
        self.heartbeat
            .sent
            .push_back((self.heartbeat.seq, self.life.now));
        if self.heartbeat.sent.len() > SENT_HEARTBEATS_KEPT {
            self.heartbeat.sent.pop_front();
        }
        self.heartbeat.next_at = self.life.now.after(self.cfg.heartbeat_interval);
        out.push(AttemptEvent::SendData(encode_data_message(
            &DataMessage::Heartbeat {
                t: self.life.now.as_millis() as f64,
                seq: self.heartbeat.seq,
                battery: None,
                rms: self.heartbeat.rms,
                loud: self.heartbeat.loud,
                active: self.heartbeat.active,
                ack,
            },
        )));
    }
}

impl Attempt {
    /// A verified peer heartbeat: remember it for our next `ack` and, when it acks one of ours,
    /// report the round-trip time (now minus our send time minus the peer's hold time, so no
    /// clock is compared).
    pub(super) fn on_peer_heartbeat(
        &mut self,
        seq: u64,
        ack: Option<HeartbeatAck>,
        out: &mut Vec<AttemptEvent>,
    ) {
        self.heartbeat.peer_last = Some((seq, self.life.now));
        let Some(ack) = ack else {
            return;
        };
        let Some(pos) = self.heartbeat.sent.iter().position(|(s, _)| *s == ack.seq) else {
            return;
        };
        let Some(&(_, sent_at)) = self.heartbeat.sent.get(pos) else {
            return;
        };
        // An acked heartbeat and every older one are settled; a repeat finds nothing.
        self.heartbeat.sent.drain(..=pos);
        let rtt_ms = self
            .life
            .now
            .since(sent_at)
            .as_millis()
            .saturating_sub(ack.hold_ms);
        out.push(AttemptEvent::HeartbeatRtt { rtt_ms });
    }
}
