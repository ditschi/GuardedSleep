//! The proofs of a pinned pairing: the parent's secret and its proof, the baby's proof, and the
//! refusal of a peer that cannot give one (`pairing`, direction-bound pairing proof).

use chacha20::rand_core::Rng;
use zeroize::Zeroize;

use super::LinkAction;
use super::constants::{BABY_UNRECOGNISED_AFTER, REFUSE_LINGER_MS};
use super::event::{LinkEvent, emit};
use super::secret::SecretBytes;
use super::state::{Link, Mode, Phase};
use crate::pairing::{
    PARENT_SECRET_LEN, ParentSecret, PinSecret, PlacesOutcome, baby_proof_mac, macs_equal,
    parent_proof_mac, places_outcome_mac,
};
use crate::protocol::{DataMessage, DeviceName, Role, clean_device_name};

/// The device name a parent introduces itself with over the verified DataChannel (at most 64
/// characters, control characters removed): the baby shows "Connected to <name>".
pub(super) struct ParentName(pub(super) String);

impl Link {
    /// Parent, right after the attempt verified: the first time the secret and the device name
    /// (only over this DataChannel), later the proof of the secret bound to both fingerprints.
    ///
    /// The secret is drawn once and `ParentPinned` is emitted **before** the action that sends it:
    /// the platform must persist it before it executes the later actions, so a parent that
    /// restarts before the baby's acknowledgement arrives still holds the secret the baby pinned.
    /// Until the acknowledgement arrives in this run the parent repeats the secret (an unpinned or
    /// already pinned baby takes the same one) instead of proving it.
    pub(super) fn send_parent_credentials(&mut self, out: &mut Vec<LinkAction>) {
        let name = ParentName(clean_device_name(&self.cfg.device_name));
        if self.trust.pin.is_none() && !self.draw_parent_secret() {
            return;
        }
        if self.parent_unacked() {
            return self.send_parent_pin(name, out);
        }
        // Acknowledged, or the window is over: the raw secret never goes out again.
        self.send_parent_proof(name, out);
    }

    /// The first pairing, and only inside the window the invite allows: draws the secret and tags
    /// every envelope from now on (the baby may pin before the acknowledgement arrives). `false`
    /// when no secret may be drawn.
    pub(super) fn draw_parent_secret(&mut self) -> bool {
        let until = self.cfg.pin_window_until_s;
        if until.is_some() && !self.window_open_for(until) {
            return false;
        }
        let Some(rng) = self.csprng.as_mut() else {
            return false;
        };
        let mut bytes = [0u8; PARENT_SECRET_LEN];
        rng.fill_bytes(&mut bytes);
        let mut code = [0u8; 4];
        rng.fill_bytes(&mut code);
        let secret = SecretBytes(bytes);
        bytes.zeroize();
        // Four digits for people to compare; the tiny modulo bias does not matter, no key is
        // derived from it.
        self.trust.check = Some(format!("{:04}", u32::from_le_bytes(code) % 10_000));
        self.trust.window_until = until;
        self.trust.drawn_in_run = until.is_none();
        self.trust.pin = Some(secret);
        self.trust.pin_unacked = true;
        self.sync_session_pin();
        true
    }

    /// Persist before send, on every repeat: the platform stores the secret before it executes the
    /// `parent_pin` action that follows in the same output.
    fn send_parent_pin(&mut self, name: ParentName, out: &mut Vec<LinkAction>) {
        let Some(pin) = self.trust.pin.as_ref() else {
            return;
        };
        let secret = pin.to_parent_secret();
        emit(
            out,
            LinkEvent::ParentPinned {
                secret: secret.clone(),
                window_until_s: self.trust.window_until,
            },
        );
        self.emit_check_code(out);
        self.send_app(
            &DataMessage::ParentPin {
                secret,
                name: name.0,
                check: self.trust.check.clone(),
            },
            out,
        );
    }

    fn send_parent_proof(&mut self, name: ParentName, out: &mut Vec<LinkAction>) {
        let Some(pin) = self.trust.pin.as_ref() else {
            return;
        };
        let Some((fp_parent, fp_baby)) = self.parent_baby_fingerprints() else {
            return;
        };
        if let Some(mac) = parent_proof_mac(&PinSecret(&pin.0), &fp_parent, &fp_baby) {
            self.send_app(&DataMessage::ParentProof { mac, name: name.0 }, out);
        }
    }

    /// Whether `until` (Unix seconds, `None`: no limit) is still ahead of our wall clock.
    fn window_open_for(&self, until: Option<u64>) -> bool {
        until.is_none_or(|u| self.wall_before(u))
    }

    /// Baby: a parent message while the attempt is untrusted (only the proof and the pin count),
    /// or while pinning.
    pub(super) fn on_parent_proof(
        &mut self,
        mac: &str,
        name: ParentName,
        out: &mut Vec<LinkAction>,
    ) {
        if self.trust.proof_due.is_none() {
            return;
        }
        let expected = self.trust.pin.as_ref().and_then(|pin| {
            let (fp_parent, fp_baby) = self.parent_baby_fingerprints()?;
            parent_proof_mac(&PinSecret(&pin.0), &fp_parent, &fp_baby)
        });
        match expected {
            Some(expected) if macs_equal(&expected, mac) => self.trust_parent(name, out),
            _ => self.refuse_parent("parent_proof_mismatch", out),
        }
    }

    /// Baby: the parent sends its secret. Unpinned, it is pinned (the first verification);
    /// pinned, only the same secret passes (a parent whose acknowledgement was lost).
    pub(super) fn on_parent_pin(
        &mut self,
        secret: &ParentSecret,
        name: ParentName,
        check: Option<String>,
        out: &mut Vec<LinkAction>,
    ) {
        match self.trust.pin.as_ref() {
            None => self.pin_first_parent(secret, name, check, out),
            Some(pin) if pin.same(&secret.bytes) => self.repeat_parent_pin(name, out),
            Some(_) => self.refuse_parent("parent_secret_mismatch", out),
        }
    }

    pub(super) fn pin_first_parent(
        &mut self,
        secret: &ParentSecret,
        name: ParentName,
        check: Option<String>,
        out: &mut Vec<LinkAction>,
    ) {
        // Only while the invite is valid: after that a secret from "the parent" would be a PSK
        // holder's.
        if !self.baby_window_open() {
            return;
        }
        // A pending invite link keeps the pin in memory until the inviter confirms; nothing is
        // emitted, acknowledged or trusted before.
        if self.trust.hold {
            return self.hold_pin(secret, &name, check);
        }
        let Some(pinned) = SecretBytes::from_slice(&secret.bytes) else {
            return;
        };
        emit(
            out,
            LinkEvent::ParentPinned {
                secret: pinned.to_parent_secret(),
                window_until_s: None,
            },
        );
        self.trust.pin = Some(pinned);
        self.sync_session_pin();
        // The pairing is saved (the invite is used) even when both places are taken.
        if let Some(outcome) = self.refusal_outcome() {
            self.refuse_with(outcome, out);
            return;
        }
        self.mark_talk_trusted();
        self.note_parent_name(&name.0);
        emit(
            out,
            LinkEvent::ParentConnected {
                name: DeviceName(name.0),
            },
        );
        self.send_pin_ack(out);
        // The parent of a first pairing trusts the attempt only after the acknowledgement, so it
        // goes first: whatever the baby sends next would be ignored by a parent still waiting.
        if self.trust.proof_due.take().is_some() {
            self.on_trusted(out);
        }
    }

    /// The acknowledgement carries this baby's own device name (display data, outside every proof).
    fn send_pin_ack(&mut self, out: &mut Vec<LinkAction>) {
        let name = clean_device_name(&self.cfg.device_name);
        self.send_app(&DataMessage::PinAck { name }, out);
    }

    /// The parent repeats the secret this baby already holds (its acknowledgement was lost).
    fn repeat_parent_pin(&mut self, name: ParentName, out: &mut Vec<LinkAction>) {
        if let Some(outcome) = self.refusal_outcome() {
            self.refuse_with(outcome, out);
            return;
        }
        self.mark_talk_trusted();
        if self.trust.proof_due.is_some() {
            self.trust_parent(name, out);
        }
        self.send_pin_ack(out);
    }

    /// Baby: the parent proved the secret; the attempt becomes a link.
    pub(super) fn trust_parent(&mut self, name: ParentName, out: &mut Vec<LinkAction>) {
        if let Some(outcome) = self.refusal_outcome() {
            self.refuse_with(outcome, out);
            return;
        }
        self.trust.proof_due = None;
        self.mark_talk_trusted();
        // The pinned parent trusts this attempt only after this proof, so it goes first: whatever
        // the baby sends next would be ignored by a parent that is still waiting for it.
        if let (Some(pin), Some((fp_parent, fp_baby))) =
            (self.trust.pin.as_ref(), self.parent_baby_fingerprints())
            && let Some(mac) = baby_proof_mac(&PinSecret(&pin.0), &fp_baby, &fp_parent)
        {
            let name = clean_device_name(&self.cfg.device_name);
            self.send_app(&DataMessage::BabyProof { mac, name }, out);
        }
        self.note_parent_name(&name.0);
        emit(
            out,
            LinkEvent::ParentConnected {
                name: DeviceName(name.0),
            },
        );
        self.on_trusted(out);
    }

    /// Hub: whether the places of the hub are full for this link (`baby-hub-five-parents`).
    pub(crate) fn set_places_full(&mut self, full: bool) {
        self.trust.places_full = full;
    }

    /// Baby hub member: a proven parent meets full places (`baby-hub-five-parents`). The attempt
    /// ends before any trust: no talk rights, no baby proof, no pin acknowledgement, no warning
    /// (the parent is a known one). The outcome goes out with its attempt-bound tag; the attempt
    /// then lingers for [`REFUSE_LINGER_MS`] so the message arrives, and the hub releases the link.
    fn refuse_with(&mut self, outcome: PlacesOutcome, out: &mut Vec<LinkAction>) {
        if self.trust.phase != Phase::Open {
            return;
        }
        let tag = self.trust.pin.as_ref().and_then(|pin| {
            let (fp_parent, fp_baby) = self.parent_baby_fingerprints()?;
            places_outcome_mac(&PinSecret(&pin.0), outcome, &fp_baby, &fp_parent)
        });
        let Some(mac) = tag else {
            // No pin or fingerprints to tag with: an untagged outcome would be worthless.
            self.close_live(out);
            self.hold_after_refusal();
            return;
        };
        // Untrusted for the whole linger: nothing but the proofs goes out, nothing is acted on.
        let until = self.now.saturating_add(REFUSE_LINGER_MS);
        self.trust.proof_due = Some(until);
        self.trust.phase = Phase::Refusing { until };
        match outcome {
            PlacesOutcome::Full => {
                self.send_app(&DataMessage::PlacesFull { mac }, out);
                emit(out, LinkEvent::RefusedPlacesFull);
            }
            PlacesOutcome::Removed => {
                self.send_app(&DataMessage::PlacesRemoved { mac }, out);
                emit(out, LinkEvent::RefusedRemoved);
            }
        }
        self.hold_after_refusal();
    }

    /// Baby: what a proven parent is told instead of being trusted. A tombstone (the pairing was
    /// removed by a manager) says "removed"; otherwise both places taken say "full".
    fn refusal_outcome(&self) -> Option<PlacesOutcome> {
        if self.cfg.removed_at_s.is_some() {
            Some(PlacesOutcome::Removed)
        } else if self.trust.places_full {
            Some(PlacesOutcome::Full)
        } else {
            None
        }
    }

    /// Hub: whether a refusal ended since the last call; the hub then releases this link.
    pub(crate) fn take_refusal_over(&mut self) -> bool {
        std::mem::take(&mut self.trust.refusal_over)
    }

    /// Parent: the baby says it has no place for this parent. Only a tag over this attempt's two
    /// fingerprints counts; anything else is a bad baby proof.
    pub(super) fn on_places_full(&mut self, mac: &str, out: &mut Vec<LinkAction>) {
        if !self.places_notice_verifies(PlacesOutcome::Full, mac, out) {
            return;
        }
        // The baby pinned the secret before it refused: the first pairing is over for good.
        self.acknowledge_pin(out);
        if self.connected_once() {
            self.keep_running_after_places_full(out);
        } else {
            self.stop_after_places_full(out);
        }
    }

    /// Parent: the baby says it removed this parent device (`parent-manager-role`). Only the
    /// removed tag over this attempt counts. Unlike "full" this ends the session even for a parent
    /// that was connected: the pairing is gone on the baby, so there is nothing to retry.
    pub(super) fn on_places_removed(&mut self, mac: &str, out: &mut Vec<LinkAction>) {
        if !self.places_notice_verifies(PlacesOutcome::Removed, mac, out) {
            return;
        }
        self.acknowledge_pin(out);
        self.close_live(out);
        self.close_all_relays(out);
        self.mode = Mode::Removed;
        out.push(LinkAction::ClearResume);
        emit(out, LinkEvent::Removed);
    }

    /// Parent: whether `mac` is the baby's tag of `outcome` for this attempt. A wrong one is a bad
    /// baby proof (reported, the pairing kept); a baby role ignores the message.
    fn places_notice_verifies(
        &mut self,
        outcome: PlacesOutcome,
        mac: &str,
        out: &mut Vec<LinkAction>,
    ) -> bool {
        if self.cfg.role != Role::Parent {
            return false;
        }
        let expected = self.trust.pin.as_ref().and_then(|pin| {
            let (fp_parent, fp_baby) = self.parent_baby_fingerprints()?;
            places_outcome_mac(&PinSecret(&pin.0), outcome, &fp_baby, &fp_parent)
        });
        let valid = expected.is_some_and(|e| macs_equal(&e, mac));
        if !valid {
            self.refuse_baby("baby_proof_mismatch", out);
        }
        valid
    }

    /// A parent that was connected since its start is not told to stop: its phone keeps escalating
    /// (the baby may have been reset), and the cause line says why.
    fn keep_running_after_places_full(&mut self, out: &mut Vec<LinkAction>) {
        self.trust.places_full_seen = true;
        self.close_live(out);
        self.try_failed();
    }

    /// A parent that never connected since its start stops, without an alarm and without a retry:
    /// the next start must not resume it either.
    fn stop_after_places_full(&mut self, out: &mut Vec<LinkAction>) {
        self.close_live(out);
        self.close_all_relays(out);
        self.mode = Mode::PlacesFull;
        out.push(LinkAction::ClearResume);
        emit(out, LinkEvent::PlacesFull);
    }

    /// Baby: an attempt whose parent could not prove the secret is closed, warned about (rate
    /// limited) and followed by the same hold as a wrong key.
    pub(super) fn refuse_parent(&mut self, reason: &str, out: &mut Vec<LinkAction>) {
        self.close_live(out);
        emit(
            out,
            LinkEvent::Failed {
                reason: reason.to_owned(),
            },
        );
        self.warn_unknown_parent(out);
        self.hold_after_refusal();
    }

    /// Parent with a pinned pairing: the baby's proof of the secret. Only a valid one makes the
    /// attempt a link; anything else ends it and warns, rate limited.
    pub(super) fn on_baby_proof(&mut self, mac: &str, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Parent || self.trust.proof_due.is_none() {
            return;
        }
        let expected = self.trust.pin.as_ref().and_then(|pin| {
            let (fp_parent, fp_baby) = self.parent_baby_fingerprints()?;
            baby_proof_mac(&PinSecret(&pin.0), &fp_baby, &fp_parent)
        });
        match expected {
            Some(expected) if macs_equal(&expected, mac) => self.trust_baby(out),
            _ => self.refuse_baby("baby_proof_mismatch", out),
        }
    }

    /// Parent: the baby proved the secret (or acknowledged the first pin); the attempt becomes a
    /// link.
    pub(super) fn trust_baby(&mut self, out: &mut Vec<LinkAction>) {
        self.trust.proof_due = None;
        self.trust.baby_missing = 0;
        self.trust.places_full_seen = false;
        self.on_trusted(out);
    }

    /// Parent: an attempt whose baby could not prove the secret is closed and is no contact: the
    /// outage keeps its start, so escalation runs on. The warning reuses `wrong_key_attempt`.
    pub(super) fn refuse_baby(&mut self, reason: &str, out: &mut Vec<LinkAction>) {
        // A baby that keeps not answering has no pin for this parent (it never received the
        // secret, was reset or re-paired): only a new code on the baby recovers that.
        if reason == "baby_proof_missing" {
            self.trust.baby_missing += 1;
            if self.trust.baby_missing >= BABY_UNRECOGNISED_AFTER {
                self.trust.baby_unrecognised = true;
            }
        }
        self.close_live(out);
        emit(
            out,
            LinkEvent::Failed {
                reason: reason.to_owned(),
            },
        );
        self.warn_wrong_key(out);
        self.try_failed();
    }
}
