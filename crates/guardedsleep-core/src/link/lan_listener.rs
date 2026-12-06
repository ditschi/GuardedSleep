//! The baby's own LAN listener address (`offline-lan`, "Recovery after a LAN address change"):
//! the platform reports it, the core sends it as the `l:` entry of the mailbox update over the
//! verified DataChannel, and the parent's merge replaces whatever LAN entry it stored.

use super::LinkAction;
use super::lan_candidates::lan_entry;
use super::state::Link;
use crate::invite::{InviteMailbox, MAX_MAILBOXES};
use crate::protocol::Role;

impl Link {
    /// Baby: records the listener address and, while verified, tells the parent at once. While
    /// not verified `send_app` drops the message and the next verification sends it.
    pub(super) fn on_lan_listener(&mut self, host: &str, port: u16, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Baby {
            return;
        }
        let Some(entry) = lan_entry(host, port, self.cfg.allow_dev_loopback) else {
            return;
        };
        if self.own_lan.as_ref() == Some(&entry) {
            return;
        }
        self.own_lan = Some(entry);
        self.send_mailbox_update(out);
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
