//! The compact mailbox entry (`<kind>:<address>`) and the checks of a mailbox set.

use super::MAX_MAILBOXES;
use super::address::{is_relay_address, lan_authority};
use super::model::InviteMailbox;
use crate::mailbox::MailboxKind;

/// The compact entry for a mailbox URL, or `None` when the scheme does not match the kind. The
/// address itself is validated by [`parse_entry`].
pub(super) fn entry_text(m: &InviteMailbox) -> Option<String> {
    let (prefix, scheme) = match m.kind {
        MailboxKind::Relay => ("r:", "wss://"),
        MailboxKind::Lan => ("l:", "ws://"),
    };
    m.url
        .strip_prefix(scheme)
        .map(|rest| format!("{prefix}{rest}"))
}

/// Validates one compact entry and returns the mailbox in canonical form (IPv6 re-written).
pub(super) fn parse_entry(entry: &str, allow_dev_loopback: bool) -> Option<InviteMailbox> {
    let (kind, rest) = entry.split_once(':')?;
    match kind {
        "r" => is_relay_address(rest).then(|| InviteMailbox {
            kind: MailboxKind::Relay,
            url: format!("wss://{rest}"),
        }),
        "l" => lan_authority(rest, allow_dev_loopback).map(|authority| InviteMailbox {
            kind: MailboxKind::Lan,
            url: format!("ws://{authority}"),
        }),
        _ => None,
    }
}

/// Checks a mailbox set that arrived outside an invite (the mailbox update over the DataChannel)
/// against the invite grammar: one to six entries, each valid for its kind. Returns the canonical
/// set, or `None` if any entry is refused.
pub fn validate_mailboxes(
    mailboxes: &[InviteMailbox],
    allow_dev_loopback: bool,
) -> Option<Vec<InviteMailbox>> {
    if mailboxes.is_empty() || mailboxes.len() > MAX_MAILBOXES {
        return None;
    }
    mailboxes
        .iter()
        .map(|m| entry_text(m).and_then(|e| parse_entry(&e, allow_dev_loopback)))
        .collect()
}
