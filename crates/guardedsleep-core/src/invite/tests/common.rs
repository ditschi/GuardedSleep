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

pub(super) fn payload(v: &str, k: &str, m: &str, x: &str) -> String {
    format!(r#"{{"v":{v},"k":"{k}","m":{m},"x":{x}}}"#)
}

pub(super) fn good_key() -> String {
    URL_SAFE_NO_PAD.encode(psk())
}

pub(super) fn good(x: u64) -> String {
    payload(
        "4",
        &good_key(),
        r#"["l:10.0.2.2:8787","r:a.example/sig"]"#,
        &x.to_string(),
    )
}

pub(super) fn parse(text: &str) -> Result<Invite, InviteError> {
    parse_invite(text, NOW, false)
}

/// Parses an invite that carries `entries` (a JSON array) and is otherwise valid.
pub(super) fn parse_m(entries: &str) -> Result<Invite, InviteError> {
    parse(&payload("4", &good_key(), entries, "4000000000"))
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

/// Every `rest` after `prefix` is a valid mailbox entry.
pub(super) fn assert_accepted(prefix: &str, rests: &[&str]) {
    for rest in rests {
        assert!(parse_m(&format!(r#"["{prefix}{rest}"]"#)).is_ok(), "{rest}");
    }
}

/// Every `rest` after `prefix` is refused as not ours.
pub(super) fn assert_refused(prefix: &str, rests: &[&str]) {
    for rest in rests {
        assert_eq!(
            parse_m(&format!(r#"["{prefix}{rest}"]"#)),
            Err(InviteError::NotOurCode),
            "{rest}"
        );
    }
}
