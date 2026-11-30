//! The pairing proof over the DataChannel and the DTLS fingerprint check: when an attempt counts
//! as verified.

use super::{Attempt, AttemptEvent};
use crate::pairing::{Fingerprint, PairProofBinding, macs_equal, pair_proof_mac_v3};
use crate::protocol::{DataMessage, Role, encode_data_message};

/// Both proofs of an attempt and the fingerprints they were computed over.
struct Proofs {
    own: String,
    expected: String,
    local_fp: Fingerprint,
    remote_fp: Fingerprint,
}

/// Whether the proofs can be computed yet.
enum Pairing {
    /// A SDP or the PSK is missing.
    NotReady,
    /// The attempt cannot pair, for the given diagnostic reason.
    Failed(&'static str),
    Ready(Proofs),
}

impl Attempt {
    pub(super) fn try_start_pairing(&mut self, out: &mut Vec<AttemptEvent>) {
        if !self.can_exchange_proofs() {
            return;
        }
        match self.derive_proofs() {
            Pairing::NotReady => {}
            Pairing::Failed(reason) => self.fail(reason, out),
            Pairing::Ready(proofs) => self.exchange_proofs(proofs, out),
        }
    }

    /// The DataChannel is open and our proof is still to be sent.
    fn can_exchange_proofs(&self) -> bool {
        self.life.dc_open && !self.proof.sent && !self.is_settled()
    }

    /// The DTLS fingerprints of this attempt as `(local, remote)`: the two certificates the pairing
    /// proof was computed over. With `require_dtls_fingerprint` the
    /// remote one was also confirmed against the certificate the platform saw, so a parent proof
    /// bound to them detects a man in the middle. `None` until both SDPs are known.
    pub(crate) fn fingerprints(&self) -> Option<(Fingerprint, Fingerprint)> {
        Some((self.proof.local_fp?, self.proof.remote_fp?))
    }

    fn derive_proofs(&self) -> Pairing {
        let (Some(psk), Some(local), Some(remote)) = (
            self.cfg.psk.as_deref(),
            self.sdp.local.as_deref(),
            self.sdp.remote.as_deref(),
        ) else {
            return Pairing::NotReady;
        };
        let (Some(local_fp), Some(remote_fp)) =
            (Fingerprint::from_sdp(local), Fingerprint::from_sdp(remote))
        else {
            return Pairing::Failed("fingerprint_invalid");
        };
        let peer_role = match self.cfg.role {
            Role::Baby => Role::Parent,
            Role::Parent => Role::Baby,
        };
        let room = self.cfg.room.as_str();
        let (local_hex, remote_hex) = (local_fp.to_hex(), remote_fp.to_hex());
        let own = pair_proof_mac_v3(
            psk,
            &PairProofBinding {
                sender_role: self.cfg.role,
                room_id: room,
                fp_sender: &local_hex,
                fp_receiver: &remote_hex,
            },
        );
        let expected = pair_proof_mac_v3(
            psk,
            &PairProofBinding {
                sender_role: peer_role,
                room_id: room,
                fp_sender: &remote_hex,
                fp_receiver: &local_hex,
            },
        );
        match (own, expected) {
            (Some(own), Some(expected)) => Pairing::Ready(Proofs {
                own,
                expected,
                local_fp,
                remote_fp,
            }),
            _ => Pairing::Failed("invalid_psk"),
        }
    }

    /// Sends our proof and checks whatever arrived early: the peer's proof or the DTLS report.
    fn exchange_proofs(&mut self, proofs: Proofs, out: &mut Vec<AttemptEvent>) {
        out.push(AttemptEvent::SendData(encode_data_message(
            &DataMessage::PairProof { mac: proofs.own },
        )));
        self.proof.sent = true;
        self.proof.expected_peer_mac = Some(proofs.expected.clone());
        self.proof.remote_fp = Some(proofs.remote_fp);
        self.proof.local_fp = Some(proofs.local_fp);
        // A DTLS report that arrived before the SDPs were complete is checked now.
        if self.proof.dtls_fp.is_some() {
            self.check_dtls(out);
            if self.life.finished {
                return;
            }
        }
        if let Some(early) = self.proof.early_peer_mac.take() {
            self.check_proof(&proofs.expected, &early, out);
        }
    }

    /// Compares the reported DTLS fingerprint with the remote SDP one as soon as both are known.
    pub(super) fn check_dtls(&mut self, out: &mut Vec<AttemptEvent>) {
        let (Some(reported), Some(remote)) = (self.proof.dtls_fp, self.proof.remote_fp) else {
            return;
        };
        if reported != remote {
            self.life.finished = true;
            out.push(AttemptEvent::DtlsMismatch);
            return;
        }
        self.try_verify(out);
    }

    /// Verified = the peer's proof matched, and (if required) the DTLS fingerprint matched too.
    fn try_verify(&mut self, out: &mut Vec<AttemptEvent>) {
        if self.is_settled() || !self.proof.matched {
            return;
        }
        if self.cfg.require_dtls_fingerprint && self.proof.dtls_fp.is_none() {
            return;
        }
        self.verify(out);
    }

    pub(super) fn check_proof(
        &mut self,
        expected: &str,
        received: &str,
        out: &mut Vec<AttemptEvent>,
    ) {
        if macs_equal(expected, received) {
            self.proof.matched = true;
            self.try_verify(out);
        } else {
            self.life.finished = true;
            out.push(AttemptEvent::Mismatch);
        }
    }

    /// Without a PSK (the development bypass) the DataChannel opening is the verification.
    pub(super) fn verify(&mut self, out: &mut Vec<AttemptEvent>) {
        self.life.verified = true;
        self.life.last_alive = self.life.now;
        out.push(AttemptEvent::Verified);
        self.send_heartbeat(out);
        if let Some(early) = self.proof.early_parent.take() {
            out.push(AttemptEvent::Message(early));
        }
    }
}
