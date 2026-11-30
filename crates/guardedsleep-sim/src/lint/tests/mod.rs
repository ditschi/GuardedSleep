use serde_json::json;

use super::*;
use crate::world::{SYNTH_SEED_PREFIX, synthetic_psk};
use guardedsleep_core::testing::colon_fingerprint;

fn trace(extra_step_input: &str) -> String {
    let psk = guardedsleep_core::pairing::encode_psk(&synthetic_psk("A"));
    let seed: String = SYNTH_SEED_PREFIX
        .iter()
        .chain(&[0u8; 16])
        .map(|b| format!("{b:02x}"))
        .collect();
    format!(
        r#"{{"schema":"gs-trace/1","id":"t","class":"simulated","privacy":"shareable",
        "config":{{"role":"parent","psk_b64url":"{psk}","seed":"{seed}"}},
        "steps":[{{"n":0,"now":0,"input":{{"type":"mailbox_frame","id":0,"bytes":"{extra_step_input}"}}}}],
        "expect":[[]]}}"#
    )
}

#[test]
fn clean_trace_passes() {
    let fp = colon_fingerprint(&"53594e54".repeat(8));
    let t = trace(&format!("a=fingerprint:sha-256 {fp}\\r\\n"));
    assert_eq!(lint_trace(&t), Vec::<String>::new());
}

#[test]
fn the_simulations_own_mailbox_labels_pass() {
    assert_eq!(
        lint_trace(&trace("wss://relay-0.invalid")),
        Vec::<String>::new()
    );
}

#[test]
fn rejects_the_forbidden_material() {
    for (bad, why) in [
        ("host 192.168.1.20 here", "IPv4"),
        ("fe80::1", "IPv6"),
        ("2001:db8:0:0:0:0:0:1", "IPv6"),
        ("a=fingerprint:sha-256 AA:BB:CC", "fingerprint"),
        ("a=candidate:1 1 udp", "candidate"),
        ("ice-pwd:xyz", "ice"),
        ("wss://example.org/ws", "URL"),
        ("wss://relay-0.invalid.example.org/ws", "URL"),
        ("wss://relay-x.invalid", "URL"),
        ("phone.local", "mDNS"),
        ("2026-10-19T10:00:00Z", "date"),
        ("1790000000000", "timestamp"),
        ("QUJDREVGR0hJSktMTU5PUFFSU1RVVldYWVowMTIzNDU2Nzg5", "base64"),
    ] {
        assert!(!lint_trace(&trace(bad)).is_empty(), "{why} slipped through");
    }
}

#[test]
fn sealed_envelopes_pass_only_when_they_open_under_a_synthetic_psk() {
    use guardedsleep_core::protocol::Role;
    use guardedsleep_core::testing::SealedPeer;
    let sealed = |psk_name: &str| {
        let mut peer = SealedPeer::new(Role::Parent, &synthetic_psk(psk_name), 3);
        let frame = json!({"type":"signal","from":"p","payload":peer.here()}).to_string();
        frame.replace('"', "\\\"")
    };
    // Sealed under the synthetic PSK of the trace: a long ciphertext, still shareable.
    assert_eq!(lint_trace(&trace(&sealed("A"))), Vec::<String>::new());
    assert_eq!(lint_trace(&trace(&sealed("B"))), Vec::<String>::new());
    // Sealed under any other key it could be a real pairing's, so it is refused.
    let mut peer = SealedPeer::new(Role::Parent, &[9u8; 32], 3);
    let frame = json!({"type":"signal","from":"p","payload":peer.here()}).to_string();
    let errs = lint_trace(&trace(&frame.replace('"', "\\\"")));
    assert!(errs.iter().any(|e| e.contains("does not open")), "{errs:?}");
}

#[test]
fn rejects_unknown_fields_and_real_psks() {
    let t = trace("x").replace("\"id\":\"t\"", "\"id\":\"t\",\"device\":\"pixel\"");
    assert!(
        lint_trace(&t)
            .iter()
            .any(|e| e.contains("unknown top-level"))
    );
    let t = trace("x").replace(
        &guardedsleep_core::pairing::encode_psk(&synthetic_psk("A")),
        "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8",
    );
    assert!(lint_trace(&t).iter().any(|e| e.contains("synthetic PSK")));
}

#[test]
fn rejects_a_seed_that_is_not_synthetic() {
    let t = trace("x").replace(
        "47532d53594e54482d534545442d7631",
        "00112233445566778899aabbccddeeff",
    );
    assert!(lint_trace(&t).iter().any(|e| e.contains("synthetic seed")));
}
