//! LAN addresses the platform's service discovery reports (`offline-lan`, "Recovery after a LAN
//! address change"). The core decides which are tried, when, and which one is kept; the platform
//! only reports what it sees and opens what `open_mailbox` names.

use super::LinkAction;
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::invite::{InviteMailbox, MAX_MAILBOXES, validate_mailboxes};
use crate::mailbox::{ListenerRole, MailboxId, MailboxKind, Sighting};
use crate::protocol::Role;

/// The canonical `l:` entry of a reported address, only if it is an RFC 1918 or unique-local
/// literal (the invite grammar decides; a name or a public address never gets a socket).
pub(super) fn lan_entry(host: &str, port: u16, allow_dev_loopback: bool) -> Option<InviteMailbox> {
    let authority = if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    };
    let entry = InviteMailbox {
        kind: MailboxKind::Lan,
        url: format!("ws://{authority}"),
    };
    validate_mailboxes(&[entry], allow_dev_loopback)?
        .into_iter()
        .next()
}

/// How long a candidate may stay joined without a sealed message of the paired peer.
const LAN_PROOF_MS: u64 = 10_000;

impl Link {
    /// Parent: remembers a discovered address as a candidate; `pump` opens it when it is due.
    pub(super) fn on_lan_candidate(&mut self, host: &str, port: u16) {
        if self.cfg.role != Role::Parent {
            return;
        }
        if let Some(entry) = lan_entry(host, port, self.cfg.allow_dev_loopback) {
            self.mb.add_candidate(&Sighting {
                url: &entry.url,
                at: self.now,
            });
        }
    }

    /// Whether the closed mailbox `id` may open now. A candidate opens only while no mailbox
    /// works, and each opening spends one try of the per-minute budget.
    pub(super) fn may_open(&mut self, id: MailboxId) -> bool {
        let Some(m) = self.mb.get(id) else {
            return false;
        };
        // The baby hosts its own listener address. Unless the platform offers a path into it
        // (then it is the listener's mailbox), the baby keeps off it: a PC already waits on the
        // same relay over loopback.
        let own_address = self.own_lan.as_ref().is_some_and(|own| own.url == m.url);
        match m.listener {
            ListenerRole::Former => return false,
            ListenerRole::None if own_address => return false,
            _ => {}
        }
        // A candidate that joined but proved nothing is no working path: it must not hold the
        // others back (a rogue advertiser could stay joined for ever).
        !m.candidate || (!self.mb.any_proven_joined() && self.mb.take_candidate_try(id, self.now))
    }

    /// A joined candidate whose peer has sent no sealed message within [`LAN_PROOF_MS`].
    pub(super) fn unproven_candidate_expired(&self, id: MailboxId) -> bool {
        self.mb
            .get(id)
            .is_some_and(|m| m.candidate && self.now.saturating_sub(m.changed_at) >= LAN_PROOF_MS)
    }

    /// A candidate on which the paired peer proved itself is no candidate any more: its address joins the pairing's
    /// set, in place of the first LAN entry when the set is full, and the platform stores it.
    pub(super) fn confirm_candidate(&mut self, id: MailboxId, out: &mut Vec<LinkAction>) {
        let Some(m) = self.mb.get_mut(id) else {
            return;
        };
        if !m.is_admitted_lan_candidate() {
            return;
        }
        m.candidate = false;
        let entry = InviteMailbox {
            kind: MailboxKind::Lan,
            url: m.url.clone(),
        };
        if self.cfg.mailboxes.iter().any(|e| e.url == entry.url) {
            return;
        }
        if self.cfg.mailboxes.len() < MAX_MAILBOXES {
            self.cfg.mailboxes.push(entry);
        } else if let Some(slot) = self
            .cfg
            .mailboxes
            .iter_mut()
            .find(|e| e.kind == MailboxKind::Lan)
        {
            *slot = entry;
        } else {
            return;
        }
        emit(
            out,
            LinkEvent::MailboxesUpdated {
                mailboxes: self.cfg.mailboxes.clone(),
            },
        );
    }
}
