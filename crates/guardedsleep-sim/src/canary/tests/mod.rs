use base64::Engine;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE_NO_PAD};
use guardedsleep_core::pairing::derive_room_id;

use super::*;

fn full_set() -> CanarySet {
    let mut set = CanarySet::new();
    set.add_pairing("", &[0xA1; 32]);
    set.add_seed(
        "seed",
        b"GS-SYNTH-SEED-v1\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10",
    );
    set.add_parent_secret(&[0x5C; 32]);
    set.add_pin_message(r#"{"type":"parent_pin","secret":"x","name":"Mum's phone"}"#);
    set.add_turn_password("turn-password-for-the-test");
    set.add_webhook_output(WEBHOOK_URL, WEBHOOK_PASSWORD);
    set.add_sdp_markers();
    set
}

const WEBHOOK_URL: &str = "http://ha.example.test:8123/api/webhook/gs-canary-token";
const WEBHOOK_PASSWORD: &str = "webhook-password-for-the-test";

#[test]
fn the_canary_list_has_every_required_value() {
    let set = full_set();
    for name in [
        "psk",
        "psk_b64url",
        "psk_b64",
        "envelope_key",
        "admission_key",
        "room_id",
        "invite",
        "seed",
        "parent_secret",
        "parent_subkey_parent_tag",
        "parent_subkey_baby_tag",
        "parent_subkey_parent_proof",
        "parent_subkey_baby_proof",
        "parent_pin_message",
        "turn_password",
        "webhook_url",
        "webhook_password",
        "plaintext_sdp",
    ] {
        assert!(set.has(name), "canary `{name}` missing");
    }
}

#[test]
fn a_planted_value_is_found_in_every_encoding_and_a_clean_log_passes() {
    full_set().self_check().expect("self check");
}

#[test]
fn a_planted_psk_in_each_encoding_names_the_canary_and_not_the_value() {
    let set = full_set();
    let psk = [0xA1u8; 32];
    let texts = [
        hex(&psk, Case::Lower),
        hex(&psk, Case::Upper),
        STANDARD_NO_PAD.encode(psk),
        STANDARD.encode(psk),
        URL_SAFE_NO_PAD.encode(psk),
    ];
    for (n, text) in texts.iter().enumerate() {
        let log = format!("INFO paired with key {text}\nnext line\n");
        let hits = set.scan("planted.log", log.as_bytes(), Scope::Log);
        assert!(
            hits.iter().any(|h| h.canary.starts_with("psk")),
            "encoding {n} not found"
        );
        for hit in &hits {
            let shown = hit.to_string();
            assert!(
                !shown.contains(text.as_str()),
                "the message leaks the value"
            );
            assert_eq!(hit.line, 1);
        }
    }
    let raw = [b"bytes: ".as_slice(), &psk, b"\n"].concat();
    assert!(!set.scan("planted.bin", &raw, Scope::Log).is_empty());
}

#[test]
fn the_wire_flag_exempts_the_room_id_and_sdp_only() {
    let set = full_set();
    let room = derive_room_id(&[0xA1; 32]);
    let hello = format!(r#"{{"type":"hello","room":"{room}"}}"#);
    assert!(set.scan("wire", hello.as_bytes(), Scope::Wire).is_empty());
    assert!(!set.scan("log", hello.as_bytes(), Scope::Log).is_empty());
    let sdp = "v=0\r\na=fingerprint:sha-256 AA:BB\r\n";
    assert!(set.scan("wire", sdp.as_bytes(), Scope::Wire).is_empty());
    assert!(!set.scan("log", sdp.as_bytes(), Scope::Log).is_empty());
    // A secret on the wire is still a leak.
    let psk = URL_SAFE_NO_PAD.encode([0xA1u8; 32]);
    assert!(!set.scan("wire", psk.as_bytes(), Scope::Wire).is_empty());
}

#[test]
fn sdp_marker_v0_needs_a_line_end_and_no_glued_letter() {
    let set = full_set();
    assert!(set.scan("l", b"rev=0 done", Scope::Log).is_empty());
    assert!(set.scan("l", b"v=0 is the version", Scope::Log).is_empty());
    assert!(
        !set.scan("l", b"offer: v=0\\r\\no=- 1", Scope::Log)
            .is_empty()
    );
    assert!(!set.scan("l", b"v=0\r\no=- 1", Scope::Log).is_empty());
}

#[test]
fn hits_carry_the_line_number() {
    let set = full_set();
    let log = format!("a\nb\nkey={}\n", hex(&[0x5C; 32], Case::Lower));
    let hits = set.scan("x.log", log.as_bytes(), Scope::Log);
    assert!(hits.iter().all(|h| h.line == 3 && h.source == "x.log"));
    assert!(hits.iter().any(|h| h.canary == "parent_secret"));
}

#[test]
fn an_empty_set_finds_nothing() {
    assert!(
        CanarySet::new()
            .scan("x", b"anything", Scope::Log)
            .is_empty()
    );
}

#[test]
// spec: parent-alerts/level-never-leaves-the-device-failure
fn a_planted_ambient_value_is_found_as_text_and_as_bytes_and_a_clean_log_passes() {
    let mut set = CanarySet::new();
    set.add_ambient_values(&[0.083711, 0.084123]);
    assert!(
        set.scan("log", b"level 0.083711 here", Scope::Log)
            .iter()
            .any(|h| h.canary.starts_with("ambient_text_"))
    );
    let raw = 0.084123f64.to_le_bytes();
    let mut text = b"x".to_vec();
    text.extend_from_slice(hex(&raw, Case::Lower).as_bytes());
    assert!(
        !set.scan("log", &text, Scope::Log).is_empty(),
        "the hex form of the raw bytes is found"
    );
    assert!(
        set.scan("log", b"AmbientFrames(<redacted>)", Scope::Log)
            .is_empty()
    );
}

#[test]
fn a_webhook_url_or_password_in_a_log_is_found_by_name_and_never_shown() {
    let set = full_set();
    for (name, value) in [
        ("webhook_url", WEBHOOK_URL),
        ("webhook_password", WEBHOOK_PASSWORD),
    ] {
        let log = format!("WARN webhook failed: {value}\n");
        let hits = set.scan("planted.log", log.as_bytes(), Scope::Log);
        assert!(hits.iter().any(|h| h.canary == name), "{name} not found");
        assert!(hits.iter().all(|h| !h.to_string().contains(value)));
    }
}
