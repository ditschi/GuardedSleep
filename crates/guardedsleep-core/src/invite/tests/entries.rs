//! The entries of an invite: kinds, count, schemes and the development loopback switch.

use super::common::*;
use crate::invite::{InviteError, build_invite, parse_invite};
use crate::mailbox::MailboxKind;

#[test]
fn every_kind_parses() {
    let inv = parse_m(
        r#"["r:relay.example.org","r:gs.example.com:8443/sig","l:192.168.1.5:8787","l:[fd12:3456::1]:9000"]"#,
    )
    .unwrap();
    assert_eq!(
        inv.mailboxes,
        vec![
            relay("relay.example.org"),
            relay("gs.example.com:8443/sig"),
            lan("192.168.1.5:8787"),
            lan("[fd12:3456::1]:9000"),
        ]
    );
}

#[test]
fn the_removed_nostr_kind_is_not_our_code() {
    // `n:` was the Nostr relay of an earlier alpha invite; it is no kind any more, in
    // production and in development alike.
    for entry in [
        "n:relay.example.org",
        "n:127.0.0.1:7777",
        "n:localhost:7778",
        "n:192.168.1.5:80",
    ] {
        let text = Document {
            mailboxes: format!(r#"["{entry}"]"#),
            ..Document::valid()
        }
        .text();
        assert_eq!(
            parse_invite(&text, NOW, false),
            Err(InviteError::NotOurCode)
        );
        assert_eq!(parse_invite(&text, NOW, true), Err(InviteError::NotOurCode));
    }
}

#[test]
fn one_nostr_entry_spoils_an_otherwise_valid_invite() {
    let mixed = Document {
        mailboxes: r#"["r:a.example","n:relay.example.org"]"#.into(),
        ..Document::valid()
    }
    .text();
    assert_eq!(parse(&mixed), Err(InviteError::NotOurCode));
}

// spec: pairing/loopback-in-a-release-build
#[test]
fn dev_loopback_is_opt_in() {
    let text = Document {
        mailboxes: r#"["l:127.0.0.1:8787","l:[::1]:8787","l:localhost:8787"]"#.into(),
        ..Document::valid()
    }
    .text();
    assert_eq!(parse(&text), Err(InviteError::NotOurCode));
    let inv = parse_invite(&text, NOW, true).unwrap();
    assert_eq!(
        inv.mailboxes,
        vec![
            lan("127.0.0.1:8787"),
            lan("[::1]:8787"),
            lan("localhost:8787")
        ]
    );
}

#[test]
fn public_and_link_local_stay_refused_in_development() {
    for bad in ["l:8.8.8.8:80", "l:[fe80::1]:80"] {
        let t = Document {
            mailboxes: format!(r#"["{bad}"]"#),
            ..Document::valid()
        }
        .text();
        assert_eq!(parse_invite(&t, NOW, true), Err(InviteError::NotOurCode));
    }
}

#[test]
fn building_a_loopback_mailbox_needs_the_development_switch() {
    assert!(build_invite(&psk(), &[lan("127.0.0.1:1")], NOW, true).is_ok());
    assert_eq!(
        build_invite(&psk(), &[lan("127.0.0.1:1")], NOW, false),
        Err(InviteError::NotOurCode)
    );
}

#[test]
fn schemes_must_match_the_kind() {
    let bad = [
        mb(MailboxKind::Relay, "ws://a.example"),
        mb(MailboxKind::Lan, "wss://10.0.0.1:80"),
        mb(MailboxKind::Relay, "http://a.example"),
        mb(MailboxKind::Lan, "ws://8.8.8.8:80"),
        mb(MailboxKind::Lan, "ws://[fe80::1]:80"),
        mb(MailboxKind::Lan, "ws://gs.local:80"),
    ];
    for m in bad {
        assert_eq!(
            build_invite(&psk(), std::slice::from_ref(&m), NOW, false),
            Err(InviteError::NotOurCode),
            "{m:?}"
        );
    }
}

#[test]
fn entry_count_is_one_to_six() {
    assert_eq!(parse_m("[]"), Err(InviteError::NotOurCode));
    let six =
        r#"["r:a.example","r:b.example","r:c.example","r:d.example","r:e.example","r:f.example"]"#;
    assert!(parse_m(six).is_ok());
    let seven = r#"["r:a.example","r:b.example","r:c.example","r:d.example","r:e.example","r:f.example","r:g.example"]"#;
    assert_eq!(parse_m(seven), Err(InviteError::NotOurCode));
    assert_eq!(parse_m(r#""r:a.example""#), Err(InviteError::NotOurCode));
    assert_eq!(
        parse_m(r#"["r:a.example",5]"#),
        Err(InviteError::NotOurCode)
    );
}
