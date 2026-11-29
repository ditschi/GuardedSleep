//! The mailbox set of the pairing as the devices share it: the baby sends its set to the parent
//! after each verification and the parent adopts it (`alpha-connection-model`, design section 8).

use super::action::LinkAction;
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::invite::{InviteMailbox, filter_only_local, validate_mailboxes};
use crate::mailbox::{MailboxKind, MailboxSet};
use crate::protocol::DataMessage;

/// The `(kind, url)` of every entry of a mailbox set that speaks the relay protocol and passes the
/// invite grammar: one relay mailbox each.
pub(super) fn relay_entries(
    mailboxes: &[InviteMailbox],
    allow_dev_loopback: bool,
) -> Vec<(MailboxKind, String)> {
    mailboxes
        .iter()
        .filter_map(|m| {
            validate_mailboxes(std::slice::from_ref(m), allow_dev_loopback)
                .and_then(|v| v.into_iter().next())
        })
        .map(|m| (m.kind, m.url))
        .collect()
}

impl Link {
    /// Baby: the current mailbox set for the parent to store (after each trusted verification).
    pub(super) fn send_mailbox_update(&self, out: &mut Vec<LinkAction>) {
        if let Some(mailboxes) =
            validate_mailboxes(&self.cfg.mailboxes, self.cfg.allow_dev_loopback)
        {
            self.send_app(&DataMessage::Mailboxes { mailboxes }, out);
        }
    }

    /// Parent: a mailbox set from the baby replaces the stored one (if it is a valid set).
    pub(super) fn on_mailbox_update(
        &mut self,
        mailboxes: &[InviteMailbox],
        out: &mut Vec<LinkAction>,
    ) {
        if let Some(set) = validate_mailboxes(mailboxes, self.cfg.allow_dev_loopback) {
            let set = if self.cfg.only_local {
                filter_only_local(&set, self.cfg.project_host.as_deref())
            } else {
                set
            };
            // Only project entries left: nothing this device may use, keep the current set.
            if set.is_empty() {
                return;
            }
            // The platform stores the set as sent; the core keeps it for the next mailbox update.
            self.cfg.mailboxes = set.clone();
            // The mailboxes are held closed while verified; the next reopening uses the new set.
            if self.mb.all_closed() {
                self.mb = MailboxSet::new(&relay_entries(&set, self.cfg.allow_dev_loopback));
            }
            emit(out, LinkEvent::MailboxesUpdated { mailboxes: set });
        }
    }
}
