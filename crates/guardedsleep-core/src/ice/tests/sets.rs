//! The sets a relay supplied: what is kept, what expires and what the fallback is.

use super::common::*;
use crate::ice::{RelayHost, RelayIce};
use crate::protocol::IceServersFrame;

const TURN: &str = "turn:relay.example:3478";

#[test]
fn valid_frame_is_kept() {
    let mut r = RelayIce::default();
    r.on_ice_servers(at(1_000), Some(&host()), good());
    let got = list(&mut r, 2_000);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].username.as_deref(), Some("1700000600:AbCd_-"));
    assert_eq!(got[0].urls.len(), 3);
}

#[test]
fn foreign_host_drops_the_whole_frame() {
    let mut r = RelayIce::default();
    let f = frame(&[TURN, "turn:evil.example:3478"], 600);
    r.on_ice_servers(at(0), Some(&host()), f);
    // Fallback only: nothing of the frame was kept.
    assert_eq!(list(&mut r, 1)[0].urls, vec!["stun:relay.example:3478"]);
    assert!(list(&mut r, 1)[0].credential.is_none());
}

#[test]
fn a_host_that_only_looks_like_the_relay_host_is_foreign() {
    let mut r = RelayIce::default();
    for u in ["turn:relay.example.invalid:3478", "turn:RELAY.example:3478"] {
        r.on_ice_servers(at(0), Some(&host()), frame(&[u], 600));
        assert!(list(&mut r, 1)[0].credential.is_none(), "{u}");
    }
}

#[test]
fn invalid_frame_keeps_the_previous_set() {
    let mut r = RelayIce::default();
    r.on_ice_servers(at(0), Some(&host()), good());
    r.on_ice_servers(at(5), Some(&host()), frame(&["turn:evil.example:1"], 600));
    assert_eq!(list(&mut r, 10)[0].urls.len(), 3);
}

#[test]
fn expired_set_is_not_attached() {
    let mut r = RelayIce::default();
    r.on_ice_servers(at(10_000), Some(&host()), frame(&[TURN], 60));
    // Valid while receipt + ttl - 30 s >= now: until 40_000.
    assert!(list(&mut r, 40_000)[0].credential.is_some());
    let late = list(&mut r, 40_001);
    assert!(late[0].credential.is_none());
    assert_eq!(late[0].urls, vec!["stun:relay.example:3478"]);
    // Dropped for good, not just hidden.
    assert!(r.turn.is_none());
}

#[test]
fn ttl_shorter_than_the_margin_is_never_offered() {
    let mut r = RelayIce::default();
    r.on_ice_servers(at(0), Some(&host()), frame(&[TURN], 29));
    assert!(list(&mut r, 0)[0].credential.is_none());
    // ttl 30 is valid exactly at receipt (receipt + ttl - 30 s >= now), not a millisecond later.
    r.on_ice_servers(at(0), Some(&host()), frame(&[TURN], 30));
    assert!(list(&mut r, 0)[0].credential.is_some());
    assert!(list(&mut r, 1)[0].credential.is_none());
}

/// Whether the relay keeps a TURN set after `f`.
fn kept(r: &mut RelayIce, f: IceServersFrame) -> bool {
    r.turn = None;
    r.on_ice_servers(at(0), Some(&host()), f);
    r.turn.is_some()
}

#[test]
fn a_good_frame_is_kept() {
    assert!(kept(&mut RelayIce::default(), good()));
}

#[test]
fn one_to_eight_urls_are_accepted() {
    let mut r = RelayIce::default();
    assert!(kept(&mut r, frame(&[TURN; 8], 600)));
    assert!(!kept(&mut r, frame(&[TURN; 9], 600)));
    assert!(!kept(&mut r, frame(&[], 600)));
}

#[test]
fn only_stun_turn_and_turns_urls_without_foreign_characters_are_accepted() {
    let mut r = RelayIce::default();
    for bad in [
        "http://relay.example",
        "stuns:relay.example:5349",
        "TURN:relay.example",
        "relay.example:3478",
        "turn:",
        "turn:relay.example:3478 ",
        "turn:relay.example:3478\u{e9}",
    ] {
        assert!(!kept(&mut r, frame(&[bad], 600)), "{bad}");
    }
}

#[test]
fn the_ttl_is_one_to_600_seconds() {
    let mut r = RelayIce::default();
    assert!(!kept(&mut r, frame(&[TURN], 0)));
    assert!(!kept(&mut r, frame(&[TURN], 601)));
    assert!(kept(&mut r, frame(&[TURN], 600)));
}

#[test]
fn user_name_and_credential_are_bounded_printable_ascii() {
    let mut r = RelayIce::default();
    let with = |username: &str, credential: &str| {
        let mut f = frame(&[TURN], 600);
        f.username = username.into();
        f.credential = credential.into();
        f
    };
    assert!(kept(&mut r, with(&"a".repeat(128), &"b".repeat(128))));
    assert!(!kept(&mut r, with(&"a".repeat(128), &"b".repeat(129))));
    assert!(!kept(&mut r, with(&"a".repeat(129), &"b".repeat(128))));
    assert!(!kept(&mut r, with("", "b")));
    assert!(!kept(&mut r, with("user\u{e9}", "b")));
    assert!(!kept(&mut r, with("a b", "b")));
}

#[test]
fn welcome_stun_set_and_fallback() {
    let mut r = RelayIce::default();
    assert_eq!(list(&mut r, 0)[0].urls, vec!["stun:relay.example:3478"]);
    r.on_welcome(Some(&host()), Some(vec!["stun:relay.example:3479".into()]));
    let got = list(&mut r, 0);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].urls, vec!["stun:relay.example:3479"]);
}

#[test]
fn a_foreign_or_missing_welcome_field_clears_the_set() {
    let mut r = RelayIce::default();
    // Credentials in `welcome` are not a thing; a foreign host drops the field.
    r.on_welcome(Some(&host()), Some(vec!["stun:relay.example:3479".into()]));
    r.on_welcome(Some(&host()), Some(vec!["stun:evil.example:3478".into()]));
    assert_eq!(list(&mut r, 0)[0].urls, vec!["stun:relay.example:3478"]);
    // A welcome without the field clears the previous set.
    r.on_welcome(Some(&host()), Some(vec!["stun:relay.example:3479".into()]));
    r.on_welcome(Some(&host()), None);
    assert_eq!(list(&mut r, 0)[0].urls, vec!["stun:relay.example:3478"]);
}

#[test]
fn ipv6_fallback_is_bracketed() {
    let mut r = RelayIce::default();
    let mut out = Vec::new();
    let v6 = RelayHost::of_mailbox("ws://[::1]:8787").unwrap();
    r.collect(at(0), &v6, &mut out);
    assert_eq!(out[0].urls, vec!["stun:[::1]:3478"]);
}
