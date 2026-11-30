//! Building the invite text within the size budget.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::json;

use super::grammar::{entry_text, parse_entry};
use super::model::InviteMailbox;
use super::{INVITE_VERSION, InviteError, MAX_INVITE_BYTES, MAX_MAILBOXES, PSK_LEN};
use crate::mailbox::MailboxKind;

/// Whether the input can become an invite at all: a 32-byte key, a mailbox and an expiry.
fn is_buildable(psk: &[u8], mailboxes: &[InviteMailbox], expires_at_epoch_s: u64) -> bool {
    let has_content = !mailboxes.is_empty() && expires_at_epoch_s != 0;
    has_content && psk.len() == PSK_LEN
}

/// Every mailbox as its canonical form with its compact entry, or the first refusal.
fn canonical_entries(
    mailboxes: &[InviteMailbox],
    allow_dev_loopback: bool,
) -> Result<Vec<(InviteMailbox, String)>, InviteError> {
    mailboxes
        .iter()
        .map(|m| {
            let entry = entry_text(m).ok_or(InviteError::NotOurCode)?;
            let canonical =
                parse_entry(&entry, allow_dev_loopback).ok_or(InviteError::NotOurCode)?;
            Ok((canonical, entry))
        })
        .collect()
}

/// Builds the invite text. Rejects a key that is not 32 bytes, an empty mailbox list, a mailbox the
/// grammar refuses and a zero expiry (`NotOurCode`), so the output always parses back. When the
/// list exceeds the budget (6 entries, 300 bytes) extra relays are dropped (last first). A LAN
/// mailbox and the first relay are never dropped; if the invite is still over budget the build
/// fails (`NotOurCode`).
pub fn build_invite(
    psk: &[u8],
    mailboxes: &[InviteMailbox],
    expires_at_epoch_s: u64,
    allow_dev_loopback: bool,
) -> Result<String, InviteError> {
    if !is_buildable(psk, mailboxes, expires_at_epoch_s) {
        return Err(InviteError::NotOurCode);
    }
    let mut kept = canonical_entries(mailboxes, allow_dev_loopback)?;
    let key = URL_SAFE_NO_PAD.encode(psk);
    loop {
        let text = json!({
            "v": INVITE_VERSION,
            "k": key,
            "m": kept.iter().map(|(_, e)| e.as_str()).collect::<Vec<_>>(),
            "x": expires_at_epoch_s,
        })
        .to_string();
        if kept.len() <= MAX_MAILBOXES && text.len() <= MAX_INVITE_BYTES {
            return Ok(text);
        }
        let kinds: Vec<MailboxKind> = kept.iter().map(|(m, _)| m.kind).collect();
        let idx = drop_candidate(&kinds).ok_or(InviteError::NotOurCode)?;
        kept.remove(idx);
    }
}

/// Index of the entry the budget drops next, or `None` when only protected entries remain.
fn drop_candidate(kinds: &[MailboxKind]) -> Option<usize> {
    let first_relay = kinds.iter().position(|k| *k == MailboxKind::Relay);
    kinds
        .iter()
        .enumerate()
        .rev()
        .find(|(i, k)| **k == MailboxKind::Relay && Some(*i) != first_relay)
        .map(|(i, _)| i)
}
