//! Mailbox hosts, the single frame entry and the redaction.

use super::common::*;
use crate::ice::{IceServer, RelayHost, servers_of_frame};

#[test]
fn mailbox_host_forms() {
    let host_of = |url: &str| RelayHost::of_mailbox(url).map(|h| h.as_str().to_owned());
    assert_eq!(host_of("wss://Relay.Example:8443/x"), Some(H.into()));
    assert_eq!(host_of("ws://[::1]:8787"), Some("::1".into()));
    assert_eq!(host_of("https://relay.example"), None);
    assert_eq!(host_of("wss://"), None);
    assert_eq!(host_of("wss://[relay.example]"), None);
}

#[test]
fn servers_of_frame_accepts_only_valid_frames_of_the_relay_host() {
    let url = "wss://Relay.Example:8443";
    let ok = r#"{"type":"ice_servers","urls":["turn:relay.example:3478"],"username":"1:a","credential":"x","ttl":600}"#;
    assert_eq!(servers_of_frame(url, ok, 0).len(), 1);
    let foreign = ok.replace("relay.example", "other.example");
    assert!(servers_of_frame(url, &foreign, 0).is_empty());
    let welcome = r#"{"type":"welcome","clientId":"c","roomId":"r","iceServers":["stun:relay.example:3478"]}"#;
    assert_eq!(servers_of_frame(url, welcome, 0).len(), 1);
    assert!(servers_of_frame(url, "not json", 0).is_empty());
    assert!(servers_of_frame("https://relay.example", ok, 0).is_empty());
}

#[test]
fn debug_redacts_credentials() {
    let s = IceServer {
        urls: vec!["turn:relay.example:3478".into()],
        username: Some("1700000600:id".into()),
        credential: Some("TOPSECRET".into()),
    };
    let shown = format!("{s:?} {:?}", good());
    assert!(!shown.contains("TOPSECRET"));
    assert!(!shown.contains("c2VjcmV0"));
    assert!(!shown.contains("1700000600"));
}
