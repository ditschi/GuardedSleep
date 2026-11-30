//! What the platform reports about the transport: the DataChannel opening and closing, the peer
//! connection state and the DTLS certificate fingerprint.

use super::{Attempt, AttemptEvent};
use crate::pairing::Fingerprint;
use crate::time::MonoMs;

impl Attempt {
    pub fn on_data_open(&mut self, now: MonoMs) -> Vec<AttemptEvent> {
        self.life.now = now;
        let mut out = Vec::new();
        if self.life.finished {
            return out;
        }
        self.life.dc_open = true;
        if self.cfg.psk.is_none() {
            self.verify(&mut out);
        } else {
            self.try_start_pairing(&mut out);
        }
        out
    }

    /// The platform read the remote certificate's SHA-256 fingerprint from the WebRTC stats after
    /// DTLS connected. Only the first report counts. A report that differs from the remote SDP
    /// fingerprint (or is malformed) finishes the attempt; a matching one is the second half of
    /// verification when `require_dtls_fingerprint` is set.
    pub fn on_dtls_fingerprint(&mut self, now: MonoMs, fingerprint: &str) -> Vec<AttemptEvent> {
        self.life.now = now;
        let mut out = Vec::new();
        if self.life.finished || self.proof.dtls_fp.is_some() {
            return out;
        }
        let Some(fp) = Fingerprint::from_report(fingerprint) else {
            self.life.finished = true;
            out.push(AttemptEvent::DtlsMismatch);
            return out;
        };
        self.proof.dtls_fp = Some(fp);
        self.check_dtls(&mut out);
        out
    }

    pub fn on_data_closed(&mut self) -> Vec<AttemptEvent> {
        let mut out = Vec::new();
        self.life.dc_open = false;
        self.fail("data_channel_closed", &mut out);
        out
    }

    /// `RTCPeerConnectionState` as lowercase string.
    pub fn on_pc_state(&mut self, state: &str) -> Vec<AttemptEvent> {
        let mut out = Vec::new();
        if matches!(state, "failed" | "closed") {
            self.fail("peer_connection_failed", &mut out);
        }
        out
    }
}
