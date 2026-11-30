//! Shared builders of the invite tests.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use crate::invite::{Invite, InviteError, InviteMailbox, build_invite, parse_invite};
use crate::mailbox::MailboxKind;

pub(super) const NOW: u64 = 1_700_000_000;

pub(super) fn psk() -> Vec<u8> {
    (0..32).collect()
}

pub(super) fn mb(kind: MailboxKind, url: &str) -> InviteMailbox {
    InviteMailbox {
        kind,
        url: url.into(),
    }
}

pub(super) fn relay(host: &str) -> InviteMailbox {
    mb(MailboxKind::Relay, &format!("wss://{host}"))
}

pub(super) fn lan(authority: &str) -> InviteMailbox {
    mb(MailboxKind::Lan, &format!("ws://{authority}"))
}

pub(super) fn mailboxes() -> Vec<InviteMailbox> {
    vec![lan("10.0.2.2:8787"), relay("a.example/sig")]
}

/// The four members of an invite document as raw JSON text, so a test can break one of them.
/// `valid()` is a good document; `Document { version: "2".into(), ..Document::valid() }` is the
/// same with another version.
pub(super) struct Document {
    pub(super) version: String,
    pub(super) key: String,
    pub(super) mailboxes: String,
    pub(super) expiry: String,
}

impl Document {
    pub(super) fn valid() -> Self {
        Self {
            version: "4".into(),
            key: good_key(),
            mailboxes: r#"["l:10.0.2.2:8787","r:a.example/sig"]"#.into(),
            expiry: "4000000000".into(),
        }
    }

    /// A good document that expires at `epoch_s`.
    pub(super) fn expiring_at(epoch_s: u64) -> Self {
        Self {
            expiry: epoch_s.to_string(),
            ..Self::valid()
        }
    }

    pub(super) fn text(&self) -> String {
        let Self {
            version,
            key,
            mailboxes,
            expiry,
        } = self;
        format!(r#"{{"v":{version},"k":"{key}","m":{mailboxes},"x":{expiry}}}"#)
    }
}

pub(super) fn good_key() -> String {
    URL_SAFE_NO_PAD.encode(psk())
}

pub(super) fn parse(text: &str) -> Result<Invite, InviteError> {
    parse_invite(text, NOW, false)
}

/// Parses an invite that carries `entries` (a JSON array) and is otherwise valid.
pub(super) fn parse_m(entries: &str) -> Result<Invite, InviteError> {
    parse(
        &Document {
            mailboxes: entries.into(),
            ..Document::valid()
        }
        .text(),
    )
}

/// Builds and parses back the invite of `list`, which must fit the budget after dropping.
pub(super) fn built(list: &[InviteMailbox]) -> Vec<InviteMailbox> {
    let text = build_invite(&psk(), list, 4_000_000_000, false).unwrap();
    assert!(
        text.len() <= crate::invite::MAX_INVITE_BYTES,
        "{}",
        text.len()
    );
    parse(&text).unwrap().mailboxes
}

/// Mailbox entries that share a kind `prefix` (`"l:"`, `"r:"` or none), as the rest of each entry.
pub(super) struct EntryGroup<'a> {
    pub(super) prefix: &'a str,
    pub(super) rests: &'a [&'a str],
}

impl EntryGroup<'_> {
    /// Every entry is a valid mailbox entry.
    pub(super) fn assert_accepted(&self) {
        for rest in self.rests {
            let entry = format!(r#"["{}{rest}"]"#, self.prefix);
            assert!(parse_m(&entry).is_ok(), "{rest}");
        }
    }

    /// Every entry is refused as not ours.
    pub(super) fn assert_refused(&self) {
        for rest in self.rests {
            let entry = format!(r#"["{}{rest}"]"#, self.prefix);
            assert_eq!(parse_m(&entry), Err(InviteError::NotOurCode), "{rest}");
        }
    }
}
