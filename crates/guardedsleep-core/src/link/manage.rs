//! Manage places (`parent-manager-role`): what a link does with the manage messages. The baby
//! side only records what a trusted manager asked, the hub decides (`hub::manage`); the parent
//! side sends the requests and shows what the baby unit answered.

use super::LinkAction;
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::protocol::{DataMessage, clean_device_name};

/// What a manager asked of the hub, taken by the hub after the link handled the message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ManageAsk {
    List,
    Remove {
        id: u32,
    },
    /// A manager asks for an invite for another parent device (`parent-invites-parent`).
    Invite,
    /// The manager drops the open invite.
    InviteCancel,
    /// The manager adds the waiting device (`accept`) or discards it.
    InviteConfirm {
        accept: bool,
    },
}

/// A manager sends at most this many requests between two hub inputs; more are dropped.
const MAX_PENDING_ASKS: usize = 4;

impl Link {
    /// Baby hub member: a manage request. It counts only from a connection that proved the
    /// parent secret and only while the baby device lets this pairing manage.
    pub(super) fn on_invite_ask(&mut self, ask: ManageAsk) {
        self.on_manage_request(ask);
    }

    fn on_manage_request(&mut self, ask: ManageAsk) {
        if !self.manager_connected() {
            return;
        }
        if self.audio.manage_asked.len() < MAX_PENDING_ASKS {
            self.audio.manage_asked.push(ask);
        }
    }

    /// A hub member whose parent holds the permission and proved the parent secret.
    fn manager_connected(&self) -> bool {
        if !self.cfg.manager {
            return false;
        }
        self.hub_nonce.is_some() && self.peer_open()
    }

    /// Hub: the manage requests this link received, once.
    pub(crate) fn take_manage_asks(&mut self) -> Vec<ManageAsk> {
        std::mem::take(&mut self.audio.manage_asked)
    }

    /// Hub: remember the device name this parent sent itself.
    pub(super) fn note_parent_name(&mut self, name: &str) {
        let name = clean_device_name(name);
        if !name.is_empty() {
            self.cfg.parent_name = name;
        }
    }

    /// Hub: whether this pairing is a tombstone (`LinkConfig::removed_at_s`): it only answers its
    /// parent with the removed notice.
    pub(crate) fn is_tombstone(&self) -> bool {
        self.cfg.removed_at_s.is_some()
    }

    /// Hub: the wall-clock second a tombstone was made.
    pub(crate) fn removed_at_s(&self) -> Option<u64> {
        self.cfg.removed_at_s
    }

    /// Hub: a manager removed this pairing at `unix_s`; from now on it is a tombstone. The
    /// permission and the device name go at once: a tombstone keeps only the key material.
    pub(crate) fn mark_removed(&mut self, unix_s: u64) {
        self.cfg.removed_at_s = Some(unix_s);
        self.cfg.manager = false;
        self.cfg.parent_name.clear();
    }

    /// Hub: the name the parent sent, or empty.
    pub(crate) fn parent_name(&self) -> &str {
        &self.cfg.parent_name
    }

    /// A manage message of the peer: a manager's request on the baby side, the baby unit's answer
    /// on the parent side. Anything else, or the wrong role, is dropped.
    pub(super) fn on_manage_message(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        match msg {
            DataMessage::ManageListRequest => self.on_manage_request(ManageAsk::List),
            DataMessage::ManageRemove { id } => self.on_manage_request(ManageAsk::Remove { id }),
            DataMessage::ManagePlaces {
                places,
                connected,
                changes_left,
            } => emit(
                out,
                LinkEvent::ManagePlaces {
                    places,
                    connected,
                    changes_left,
                },
            ),
            DataMessage::ManageResult { id, outcome } => {
                emit(out, LinkEvent::ManageResult { id, outcome })
            }
            _ => self.on_invite_message(msg, out),
        }
    }
}
