//! The pinned parent secret as the link uses it: which envelopes must carry the pin tag, the
//! first-pairing window in which a secret may still be sent or accepted, and the warnings about
//! a sender that holds the PSK but not the secret (`pairing`, `signaling-mailboxes`).

use super::LinkAction;
use super::constants::{BABY_UNRECOGNISED_AFTER, PARENT_WARN_MIN_MS};
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::pairing::Fingerprint;
use crate::protocol::{DeviceName, Role};

impl Link {
    /// Hub: a device on this pairing could not show the pin and no attempt has been trusted since.
    pub(crate) fn pin_mismatch(&self) -> bool {
        self.trust.pin_mismatch
    }

    /// The secret the session layer tags with (parent) or checks against (baby).
    pub(super) fn sync_session_pin(&mut self) {
        let require = self.trust.pin.is_some() && self.requires_peer_tag();
        self.trust.session_requires_tag = require;
        self.env
            .sess
            .set_parent_pin(self.trust.pin.as_ref().map(|s| s.0.as_slice()), require);
    }

    /// Whether envelopes of the peer role must carry the peer's pin tag: the baby once pinned, the
    /// parent once the first-pairing window is over for it (acknowledged, or expired).
    pub(super) fn requires_peer_tag(&self) -> bool {
        match self.cfg.role {
            Role::Baby => self.trust.pin.is_some(),
            Role::Parent => self.trust.pin.is_some() && !self.parent_unacked(),
        }
    }

    /// Parent: the baby has not acknowledged the secret and the first-pairing window is still
    /// open, so the raw secret may still be sent and the baby may not be pinned yet.
    pub(super) fn parent_unacked(&self) -> bool {
        self.trust.pin_unacked && self.window_open()
    }

    /// The first-pairing window: until the invite expires. Without an expiry (tests) a secret
    /// drawn in this run stays sendable for the run; a secret from an earlier run never is.
    pub(super) fn window_open(&self) -> bool {
        match self.trust.window_until {
            Some(until) => self.wall_before(until),
            None => self.trust.drawn_in_run,
        }
    }

    /// Baby: a first parent may still be pinned (the invite is valid; without an expiry, only a
    /// baby that was never paired).
    pub(super) fn baby_window_open(&self) -> bool {
        if self.trust.pin.is_some() {
            return false;
        }
        match self.cfg.pin_window_until_s {
            Some(until) => self.wall_before(until),
            None => !self.cfg.paired_before,
        }
    }

    /// Baby: a parent is there, but this baby holds no secret for it and its invite is over: only
    /// a new code on this device can pair them.
    pub(super) fn baby_needs_new_code(&self) -> bool {
        if self.cfg.role != Role::Baby || self.trust.pin.is_some() {
            return false;
        }
        !self.baby_window_open()
    }

    /// Both DTLS fingerprints of the live attempt as `(parent, baby)`, as this side sees them.
    pub(super) fn parent_baby_fingerprints(&self) -> Option<(Fingerprint, Fingerprint)> {
        let (local, remote) = self.flow.live.as_ref()?.attempt.fingerprints()?;
        Some(match self.cfg.role {
            Role::Parent => (local, remote),
            Role::Baby => (remote, local),
        })
    }

    /// Parent: a sender of the baby role that is not the pinned baby (rate limited).
    pub(super) fn warn_wrong_key(&mut self, out: &mut Vec<LinkAction>) {
        self.warn_security("wrong_key_attempt", out);
    }

    /// Baby: a sender of the parent role that is not the pinned parent (rate limited).
    pub(super) fn warn_unknown_parent(&mut self, out: &mut Vec<LinkAction>) {
        // A pinned baby: someone on this pairing cannot show the pin (`connection-status`).
        self.trust.pin_mismatch = self.trust.pin.is_some();
        self.warn_security("unknown_parent_attempt", out);
    }

    /// At most one warning per [`PARENT_WARN_MIN_MS`], whatever the key.
    fn warn_security(&mut self, key: &str, out: &mut Vec<LinkAction>) {
        let recent = self
            .trust
            .last_parent_warn
            .is_some_and(|t| self.now.saturating_sub(t) < PARENT_WARN_MIN_MS);
        if recent {
            return;
        }
        self.trust.last_parent_warn = Some(self.now);
        emit(
            out,
            LinkEvent::SecurityWarning {
                key: key.to_owned(),
            },
        );
    }

    /// Parent: the baby pinned the secret. The window is over for good: the platform stores the
    /// secret without a window, and the parent only proves from now on.
    pub(super) fn on_pin_ack(&mut self, name: DeviceName, out: &mut Vec<LinkAction>) {
        if !self.acknowledge_pin(out) {
            return;
        }
        emit(out, LinkEvent::BabyConnected { name });
        if self.trust.proof_due.is_none() {
            return;
        }
        // The first pairing ends here: only now is the attempt a link (no connected state, no
        // persisted resume flag before the baby pinned the secret).
        self.trust_baby(out);
    }

    /// Parent: the baby holds the secret (a `pin_ack`, or a verified `places_full` that refuses
    /// the link after pinning). `false` when nothing was waiting for it.
    pub(super) fn acknowledge_pin(&mut self, out: &mut Vec<LinkAction>) -> bool {
        if self.cfg.role != Role::Parent || !self.trust.pin_unacked {
            return false;
        }
        self.trust.pin_unacked = false;
        self.trust.window_until = None;
        self.trust.drawn_in_run = false;
        if let Some(pin) = self.trust.pin.as_ref() {
            emit(
                out,
                LinkEvent::ParentPinned {
                    secret: pin.to_parent_secret(),
                    window_until_s: None,
                },
            );
        }
        self.sync_session_pin();
        true
    }

    /// Parent whose secret the baby never acknowledged and whose first-pairing window is over:
    /// every envelope the baby sends lacks the tag, so it never received the secret (it was
    /// reset, or the message was lost). After a few of them the user is told to show a new code.
    /// An acknowledged pairing never counts here: a PSK holder must not be able to raise it.
    pub(super) fn count_untagged_baby(&mut self, out: &mut Vec<LinkAction>) {
        if !self.trust.pin_unacked || self.window_open() {
            return;
        }
        self.trust.baby_missing += 1;
        if self.trust.baby_missing >= BABY_UNRECOGNISED_AFTER && !self.trust.baby_unrecognised {
            self.trust.baby_unrecognised = true;
            self.refresh_status(out);
        }
    }
}
