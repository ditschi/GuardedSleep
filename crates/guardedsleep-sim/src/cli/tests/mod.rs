use crate::cli::canary_scan::{parse_hex_secret, psk_from_invite_text};

#[test]
fn a_psk_is_taken_from_an_invite_or_a_bare_key_and_nothing_else() {
    let key = base64::Engine::encode(
        &base64::engine::general_purpose::URL_SAFE_NO_PAD,
        guardedsleep_sim::world::synthetic_psk("A"),
    );
    let invite = format!(r#"{{"v":4,"k":"{key}","m":["l:10.0.2.2:18787"],"x":1}}"#);
    let from_invite = psk_from_invite_text(&format!("{invite}\n"));
    assert_eq!(from_invite.as_ref().map(Vec::len), Some(32));
    assert_eq!(from_invite, psk_from_invite_text(&key));
    assert_eq!(psk_from_invite_text("{\"v\":4}"), None);
    assert_eq!(psk_from_invite_text("not a key"), None);
    assert_eq!(psk_from_invite_text(""), None);
}

#[test]
fn the_parent_secret_hex_is_validated_without_panicking() {
    assert_eq!(parse_hex_secret(&"5c".repeat(32)).unwrap(), vec![0x5c; 32]);
    assert_eq!(parse_hex_secret(&"5C".repeat(32)).unwrap(), vec![0x5c; 32]);
    // 64 bytes of non-ASCII: a byte-index slice at 2 would split a character.
    let bad = "\u{e9}".repeat(32);
    assert_eq!(bad.len(), 64);
    assert!(parse_hex_secret(&bad).is_err());
    assert!(parse_hex_secret("zz").is_err());
    assert!(parse_hex_secret(&"g1".repeat(32)).is_err());
}
