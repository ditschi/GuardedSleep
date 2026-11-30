//! The "only same Wi-Fi or my own server" rule.

use super::InviteMailbox;
use crate::ice::RelayHost;
use crate::mailbox::MailboxKind;

/// "Only same Wi-Fi or my own server": the set without every `relay` entry whose host is
/// `project_host` (compared lower-case). `None` or an empty host keeps the set unchanged. This is
/// the one rule for a new invite, for the core's own mailbox set (`LinkConfig::only_local`) and for
/// a received mailbox update; callers pass it the switch only when it is on.
pub fn filter_only_local(
    mailboxes: &[InviteMailbox],
    project_host: Option<&str>,
) -> Vec<InviteMailbox> {
    let host = project_host
        .map(str::to_ascii_lowercase)
        .filter(|h| !h.is_empty());
    mailboxes
        .iter()
        .filter(|m| {
            !(m.kind == MailboxKind::Relay
                && host.is_some()
                && RelayHost::of_mailbox(&m.url)
                    .is_some_and(|h| host.as_deref() == Some(h.as_str())))
        })
        .cloned()
        .collect()
}
