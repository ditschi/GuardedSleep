//! Properties of building and parsing.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use proptest::prelude::*;
use serde_json::json;

use super::common::*;
use crate::invite::grammar::entry_text;
use crate::invite::{
    InviteError, InviteMailbox, MAX_INVITE_BYTES, MAX_MAILBOXES, build_invite, parse_invite,
};
use crate::mailbox::MailboxKind;

fn host_strategy() -> impl Strategy<Value = String> {
    "[a-z0-9]{1,8}(\\.[a-z0-9]{1,8}){0,3}"
}

fn mailbox_strategy() -> impl Strategy<Value = InviteMailbox> {
    prop_oneof![
        (
            host_strategy(),
            proptest::option::of(1u16..),
            proptest::option::of("/[a-z0-9/_\\-]{0,12}")
        )
            .prop_map(|(h, port, path)| {
                let port = port.map(|p| format!(":{p}")).unwrap_or_default();
                relay(&format!("{h}{port}{}", path.unwrap_or_default()))
            }),
        (any::<[u8; 2]>(), 1u16..).prop_map(|(b, p)| lan(&format!("10.{}.{}.1:{p}", b[0], b[1]))),
        (1u16.., 1u16..).prop_map(|(s, p)| lan(&format!("[fd00::{s:x}]:{p}"))),
    ]
}

/// The invite text of `list` as written without any dropping.
fn whole_text(psk: &[u8], list: &[InviteMailbox], expires: u64) -> String {
    json!({
        "v": 4,
        "k": URL_SAFE_NO_PAD.encode(psk),
        "m": list.iter().map(|m| entry_text(m).unwrap()).collect::<Vec<_>>(),
        "x": expires,
    })
    .to_string()
}

proptest! {
    #[test]
    fn parse_of_build_keeps_a_protected_subsequence(
        psk in proptest::collection::vec(any::<u8>(), 32),
        list in proptest::collection::vec(mailbox_strategy(), 1..9),
        expires in 1u64..4_000_000_000,
    ) {
        match build_invite(&psk, &list, expires, false) {
            Ok(text) => {
                prop_assert!(text.len() <= MAX_INVITE_BYTES);
                let parsed = parse_invite(&format!(" {text}\n"), expires - 1, false).unwrap();
                prop_assert_eq!(parsed.psk().as_slice(), psk.as_slice());
                prop_assert_eq!(parsed.expires_at_epoch_s, expires);
                prop_assert!(parsed.mailboxes.len() <= MAX_MAILBOXES);
                // The result is the input minus dropped entries, in order.
                let mut rest = list.iter();
                for kept in &parsed.mailboxes {
                    prop_assert!(rest.any(|m| m == kept));
                }
                // Nothing protected was dropped.
                let count = |l: &[InviteMailbox]| l.iter().filter(|m| m.kind == MailboxKind::Lan).count();
                prop_assert_eq!(count(&list), count(&parsed.mailboxes));
                let first_relay = list.iter().find(|m| m.kind == MailboxKind::Relay);
                prop_assert_eq!(
                    first_relay,
                    parsed.mailboxes.iter().find(|m| m.kind == MailboxKind::Relay)
                );
                // An input within the budget comes back unchanged.
                if list.len() <= MAX_MAILBOXES && whole_text(&psk, &list, expires).len() <= MAX_INVITE_BYTES {
                    prop_assert_eq!(parsed.mailboxes, list);
                }
            }
            Err(e) => prop_assert_eq!(e, InviteError::NotOurCode),
        }
    }

    #[test]
    fn arbitrary_text_never_panics(text in ".{0,200}", now in any::<u64>(), dev in any::<bool>()) {
        let _ = parse_invite(&text, now, dev);
    }
}
