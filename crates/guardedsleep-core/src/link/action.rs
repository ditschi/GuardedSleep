//! What the link asks the platform to do.

use super::LinkAction;
use crate::mailbox::MailboxId;

impl LinkAction {
    /// A frame for relay mailbox `id`.
    pub(super) fn mailbox_send(id: MailboxId, frame: String) -> Self {
        LinkAction::MailboxSend { id, frame }
    }
}
