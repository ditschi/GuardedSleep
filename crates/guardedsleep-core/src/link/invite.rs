//! Invite a parent device (`parent-invites-parent`): what a link does with the invite messages.
//! The baby side only records what a trusted manager asked and what the joining device did; the
//! hub decides (`hub::invite`). The pending link of a hub holds the joiner's pin in memory until
//! the inviter confirms; the parent side shows what the baby unit answered.

use zeroize::Zeroize;

use super::LinkAction;
use super::event::{LinkEvent, emit};
use super::manage::ManageAsk;
use super::proofs::ParentName;
use super::rng::SplitMix64;
use super::secret::SecretBytes;
use super::state::Link;
use crate::pairing::ParentSecret;
use crate::protocol::{DataMessage, DeviceName, InviteRefusal, Role};

/// Keeps the check code apart from every other use of the run's entropy.
const CHECK_CODE_SALT: u64 = 0xC0DE_C0DE_5EED_1234;

/// The four-digit code a joining device shows and sends with its pin (not key material).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckCode(pub(crate) String);

/// The pin of the device that proved the invite, kept in memory only (wiped on drop).
pub(super) struct HeldPin {
    secret: SecretBytes,
    name: String,
    check: String,
}

/// What the joining device did on a pending invite link, taken by the hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum JoinNote {
    /// The first device proved the invite: its own name and check code.
    Joined { name: String, check: String },
    /// Another device proved the invite while one waited: the invite is burned.
    Second,
    /// The joiner cannot be added as it is: no name or no check code. Nothing is held.
    Unusable(InviteRefusal),
}

impl Link {
    /// Hub: this link is the pending link of an invite; the first pin is held until confirmed.
    pub(crate) fn hold_first_pin(&mut self) {
        self.trust.hold = true;
    }

    /// Baby, pending link: the first pin arrived while the hold is on.
    pub(super) fn hold_pin(
        &mut self,
        secret: &ParentSecret,
        name: &ParentName,
        check: Option<CheckCode>,
    ) {
        if let Some(held) = self.trust.held.as_ref() {
            // The same device again (a new attempt after a blip): nothing new to tell the hub.
            // Another secret is another device, and the invite is burned.
            if !held.secret.same(&secret.bytes) {
                self.audio.joined = Some(JoinNote::Second);
            }
            return;
        }
        // The inviter compares the code and names the device, so a joiner without either cannot
        // be added: the hub tells both sides instead of relaying an empty value.
        let clean = crate::protocol::clean_device_name(&name.0);
        if clean.is_empty() {
            self.audio.joined = Some(JoinNote::Unusable(InviteRefusal::Unnamed));
            return;
        }
        let Some(CheckCode(check)) = check else {
            self.audio.joined = Some(JoinNote::Unusable(InviteRefusal::Unsupported));
            return;
        };
        let Some(secret) = SecretBytes::from_slice(&secret.bytes) else {
            return;
        };
        let note = JoinNote::Joined {
            name: clean,
            check: check.clone(),
        };
        self.trust.held = Some(HeldPin {
            secret,
            name: name.0.clone(),
            check,
        });
        self.audio.joined = Some(note);
    }

    /// Hub: what the joining device did since the last input.
    pub(crate) fn take_join_note(&mut self) -> Option<JoinNote> {
        self.audio.joined.take()
    }

    /// Hub: a pin is held and its window is still open, so "Add" can pin it.
    pub(crate) fn can_pin_held(&self) -> bool {
        self.trust.held.is_some() && self.baby_window_open()
    }

    /// Hub: the inviter said "Add": the held pin is pinned now, exactly as a first pin is.
    pub(crate) fn confirm_held_pin(&mut self) -> Vec<LinkAction> {
        let mut out = Vec::new();
        let Some(held) = self.trust.held.take() else {
            return out;
        };
        self.trust.hold = false;
        let mut secret = held.secret.to_parent_secret();
        self.pin_first_parent(
            &secret,
            ParentName(held.name.clone()),
            Some(held.check.clone()),
            &mut out,
        );
        // The pin keeps its own sealed copy; wipe this one.
        secret.bytes.zeroize();
        out
    }

    /// Hub: the inviter said no, or the invite ended: nothing of the joiner stays, and the joining
    /// device is told so over the channel it already has (so it deletes its prepared pairing).
    pub(crate) fn decline_joiner(&mut self) -> Vec<LinkAction> {
        self.trust.held = None;
        let mut out = Vec::new();
        // A send may die with an attempt that closes at that moment, so every redial in the
        // linger hears it again; the joiner reports it once.
        self.trust.declined = true;
        self.send_app(&DataMessage::InviteDeclined, &mut out);
        out
    }

    /// Parent, first pairing: the check code is drawn when the run starts, so the joining device
    /// shows it from the scan on and the inviter can compare it before anything else happens. It
    /// is a number for people to compare, not key material, so it comes from the run's entropy
    /// and never from the CSPRNG that keys and nonces use (the tiny modulo bias does not matter).
    pub(super) fn show_check_code(&mut self, entropy: u64, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Parent || self.trust.pin.is_some() {
            return;
        }
        let mut mix = SplitMix64(entropy ^ CHECK_CODE_SALT);
        self.trust.check = Some(format!("{:04}", mix.next() % 10_000));
        self.emit_check_code(out);
    }

    /// Parent: the check code drawn for this pairing, shown by the joining device.
    pub(super) fn emit_check_code(&self, out: &mut Vec<LinkAction>) {
        if let Some(code) = &self.trust.check {
            emit(out, LinkEvent::CheckCode { code: code.clone() });
        }
    }

    /// An invite message of the peer: a manager's request on the baby side, the baby unit's answer
    /// on the parent side. Anything else, or the wrong role, is dropped.
    pub(super) fn on_invite_message(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        let parent = self.cfg.role == Role::Parent;
        match msg {
            DataMessage::InviteRequest => self.on_invite_ask(ManageAsk::Invite),
            DataMessage::InviteCancel => self.on_invite_ask(ManageAsk::InviteCancel),
            DataMessage::InviteConfirm { accept } => {
                self.on_invite_ask(ManageAsk::InviteConfirm { accept });
            }
            DataMessage::InviteOffer { invite } if parent => {
                emit(out, LinkEvent::InviteOffered { invite })
            }
            DataMessage::InviteRefused { reason } if parent => {
                emit(out, LinkEvent::InviteRefused { reason })
            }
            DataMessage::InviteDeclined if parent => {
                if !std::mem::replace(&mut self.trust.declined, true) {
                    emit(out, LinkEvent::InviteDeclined);
                }
            }
            DataMessage::InviteJoined { device_name, check } if parent => emit(
                out,
                LinkEvent::InviteJoined {
                    name: DeviceName(device_name),
                    check,
                },
            ),
            _ => {}
        }
    }
}

impl Drop for HeldPin {
    fn drop(&mut self) {
        self.name.zeroize();
        self.check.zeroize();
    }
}

#[cfg(test)]
impl Link {
    /// A device proved the invite and sent its pin (the hub tests of the invite).
    pub(crate) fn join_for_test(
        &mut self,
        name: &ParentName,
        check: Option<CheckCode>,
        secret: &ParentSecret,
    ) {
        self.trust_for_test();
        self.hold_pin(secret, name, check);
    }
}
