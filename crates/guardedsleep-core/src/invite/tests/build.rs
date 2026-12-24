//! Building an invite: the shape, what is refused and how the budget drops entries.

use super::common::*;
use crate::invite::{InviteError, build_invite};
use crate::mailbox::MailboxKind;

#[test]
fn round_trip() {
    let text = build_invite(&psk(), &mailboxes(), NOW + 300, false).unwrap();
    let parsed = parse(&text).unwrap();
    assert_eq!(parsed.psk().as_slice(), psk().as_slice());
    assert_eq!(parsed.mailboxes, mailboxes());
    assert_eq!(parsed.expires_at_epoch_s, NOW + 300);
}

// spec: pairing/invite-built-by-the-baby-device
#[test]
fn build_emits_the_documented_shape() {
    let text = build_invite(&psk(), &[relay("relay.example.org")], 42, false).unwrap();
    assert_eq!(
        text,
        format!(
            r#"{{"v":4,"k":"{}","m":["r:relay.example.org"],"x":42}}"#,
            good_key()
        )
    );
}

// spec: parent-invite/camera-app-failure-guard
#[test]
fn the_invite_text_is_no_link_a_camera_app_could_open() {
    let text = build_invite(&psk(), &mailboxes(), NOW + 300, false).unwrap();
    // A JSON document, not "scheme:rest": no phone offers to open a page for it.
    assert!(text.starts_with('{'));
    assert!(!text.contains("://"));
}

#[test]
fn build_rejects_what_parse_would_reject() {
    assert_eq!(
        build_invite(&psk()[..16], &mailboxes(), NOW, false),
        Err(InviteError::NotOurCode)
    );
    assert_eq!(
        build_invite(&psk(), &[], NOW, false),
        Err(InviteError::NotOurCode)
    );
    assert_eq!(
        build_invite(&psk(), &[mb(MailboxKind::Relay, "http://h")], NOW, false),
        Err(InviteError::NotOurCode)
    );
    assert_eq!(
        build_invite(&psk(), &mailboxes(), 0, false),
        Err(InviteError::NotOurCode)
    );
}

#[test]
fn fitting_lists_are_kept_whole() {
    let list = vec![
        relay("gs.example.com"),
        relay("a.example.org"),
        relay("b.example.org"),
        relay("c.example.org"),
        lan("192.168.1.5:8787"),
    ];
    assert_eq!(built(&list), list);
}

#[test]
fn more_than_six_entries_are_dropped_to_six() {
    let list: Vec<_> = ["a", "b", "c", "d", "e", "f", "g"]
        .iter()
        .map(|h| relay(&format!("{h}.example.org")))
        .collect();
    assert_eq!(built(&list), list[..6].to_vec());
}

// spec: pairing/too-many-relays
#[test]
fn drops_extra_relays_last_first_but_never_lan_or_the_first_relay() {
    let long = |c: &str| relay(&format!("{}.relay.example.com", c.repeat(61)));
    let list = vec![long("a"), long("b"), long("c"), lan("192.168.1.5:8787")];
    let kept = built(&list);
    assert_eq!(kept, vec![long("a"), long("b"), lan("192.168.1.5:8787")]);
}

#[test]
fn build_fails_when_protected_entries_alone_are_too_big() {
    let big = |c: &str| relay(&format!("{}.example.com/{}", c.repeat(60), "p".repeat(60)));
    // One own relay, never dropped, plus three LAN entries.
    let list = vec![
        big("a"),
        big("b"),
        lan("[fd12:3456:789a:bcde:f012:3456:789a:bcde]:65535"),
        lan("[fd12:3456:789a:bcde:f012:3456:789a:bcdf]:65535"),
        lan("[fd12:3456:789a:bcde:f012:3456:789a:bcd0]:65535"),
    ];
    assert_eq!(
        build_invite(&psk(), &list, 4_000_000_000, false),
        Err(InviteError::NotOurCode)
    );
}
