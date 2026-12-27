//! The baby's own LAN listener address (`offline-lan`, "Recovery after a LAN address change"):
//! the platform reports it, the core sends it as the `l:` entry of the mailbox update over the
//! verified DataChannel, and the parent's merge replaces whatever LAN entry it stored.

use super::LinkAction;
use super::lan_candidates::lan_entry;
use super::state::Link;
use crate::invite::{InviteMailbox, MAX_MAILBOXES};
use crate::mailbox::{ListenerRole, Mailbox};
use crate::protocol::Role;

impl Link {
    /// Baby: records the listener address and, while verified, tells the parent at once. While
    /// not verified `send_app` drops the message and the next verification sends it. With `join`
    /// the address is also a mailbox of this link, so a parent meets the baby there.
    pub(super) fn on_lan_listener(
        &mut self,
        listener: (&str, u16),
        join: bool,
        out: &mut Vec<LinkAction>,
    ) {
        if self.cfg.role != Role::Baby {
            return;
        }
        let (host, port) = listener;
        let Some(entry) = lan_entry(host, port, self.cfg.allow_dev_loopback) else {
            return;
        };
        if join {
            self.join_listener(&entry, out);
        } else {
            self.keep_off_listener(&entry.url, out);
        }
        if self.own_lan.as_ref() == Some(&entry) {
            return;
        }
        self.own_lan = Some(entry);
        self.keep_probe_off_own_address(out);
        self.send_mailbox_update(out);
    }

    /// Baby: the listener stopped, so its room is gone.
    pub(super) fn on_lan_listener_stopped(&mut self, out: &mut Vec<LinkAction>) {
        self.own_lan = None;
        self.leave_listener(out);
    }

    /// Moves the listener's mailbox to `entry`; it opens on the normal backoff.
    fn join_listener(&mut self, entry: &InviteMailbox, out: &mut Vec<LinkAction>) {
        if self
            .mb
            .current_listener()
            .is_some_and(|m| m.url == entry.url)
        {
            return;
        }
        self.leave_listener(out);
        let slot = self.mb.listener_slot(entry);
        if let Some(id) = slot {
            self.close_relay(id, out);
        }
        self.mb.set_listener(slot, entry);
    }

    fn leave_listener(&mut self, out: &mut Vec<LinkAction>) {
        if let Some(id) = self.mb.current_listener().map(|m| m.id) {
            self.close_relay(id, out);
            self.mb.leave_listener();
        }
    }

    pub(super) fn is_own_address(&self, url: &str) -> bool {
        self.own_lan.as_ref().is_some_and(|own| own.url == url)
    }

    /// The baby hosts its own address. Unless the platform offers a path into it (then it is the
    /// listener's mailbox), its socket stays closed: a PC already waits on the same relay over
    /// loopback.
    pub(super) fn keeps_closed(&self, m: &Mailbox) -> bool {
        m.listener == ListenerRole::None && self.is_own_address(&m.url)
    }

    /// Without a path into the listener, `may_open` refuses its address: a socket the pairing's
    /// own set had opened there is closed too.
    fn keep_off_listener(&mut self, url: &str, out: &mut Vec<LinkAction>) {
        self.leave_listener(out);
        if let Some(id) = self.mb.relays.iter().find(|m| m.url == url).map(|m| m.id) {
            self.close_relay(id, out);
        }
    }

    /// The mailbox set the baby tells the parent about: its own listener first (it is the entry
    /// that changes), then the configured entries, at most [`MAX_MAILBOXES`] in all.
    pub(super) fn update_set(&self) -> Vec<InviteMailbox> {
        self.own_lan
            .iter()
            .chain(
                self.cfg
                    .mailboxes
                    .iter()
                    .filter(|m| self.own_lan.as_ref().is_none_or(|own| own.url != m.url)),
            )
            .take(MAX_MAILBOXES)
            .cloned()
            .collect()
    }
}
