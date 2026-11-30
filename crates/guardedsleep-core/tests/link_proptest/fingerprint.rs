//! The SDP fingerprint parser against an independent reference.

use guardedsleep_core::pairing::{extract_sha256_fingerprint, normalize_dtls_fingerprint};
use guardedsleep_core::testing::colon_fingerprint;
use proptest::prelude::*;

/// What one SDP line says about the sha-256 fingerprint.
enum Line {
    /// Not a fingerprint line, or one for another algorithm.
    Irrelevant,
    /// A fingerprint line that makes the whole SDP unusable.
    Malformed,
    /// A well-formed sha-256 value, lower-case hex without colons.
    Sha256(String),
}

/// 32 colon-separated hex pairs as lower-case hex, if `value` is exactly that.
fn sha256_hex(value: &str) -> Option<String> {
    let groups: Vec<&str> = value.trim().split(':').collect();
    let pair = |g: &&str| g.len() == 2 && g.bytes().all(|b| b.is_ascii_hexdigit());
    (groups.len() == 32 && groups.iter().all(pair)).then(|| groups.concat().to_ascii_lowercase())
}

fn classify(raw: &str) -> Line {
    let line = raw.trim_end_matches('\r');
    let Some(rest) = line.strip_prefix("a=fingerprint:") else {
        return Line::Irrelevant;
    };
    match rest.split_once(' ') {
        None | Some(("", _)) => Line::Malformed,
        Some((alg, _)) if !alg.eq_ignore_ascii_case("sha-256") => Line::Irrelevant,
        Some((_, value)) => sha256_hex(value).map_or(Line::Malformed, Line::Sha256),
    }
}

/// What a correct reader of the `a=fingerprint` lines must conclude from `sdp`: the one value
/// every sha-256 line agrees on, and nothing if any line is malformed or two disagree.
fn reference_fingerprint(sdp: &str) -> Option<String> {
    let mut values = Vec::new();
    for raw in sdp.split('\n') {
        match classify(raw) {
            Line::Irrelevant => {}
            Line::Malformed => return None,
            Line::Sha256(v) => values.push(v),
        }
    }
    let first = values.first()?;
    values.iter().all(|v| v == first).then(|| first.clone())
}

fn fp_colon(n: u8) -> String {
    let hex: String = (0..32u8)
        .map(|i| format!("{:02x}", n.wrapping_mul(7).wrapping_add(i)))
        .collect();
    colon_fingerprint(&hex)
}

fn sdp_line() -> impl Strategy<Value = String> {
    prop_oneof![
        (0u8..3).prop_map(|n| format!("a=fingerprint:sha-256 {}", fp_colon(n))),
        (0u8..3).prop_map(|n| format!("a=fingerprint:SHA-256 {}", fp_colon(n).to_lowercase())),
        (0u8..3).prop_map(|n| format!("s=a=fingerprint:sha-256 {}", fp_colon(n))),
        (0u8..3).prop_map(|n| format!(" a=fingerprint:sha-256 {}", fp_colon(n))),
        (0u8..3).prop_map(|n| format!("a=fingerprint:sha-1 {}", &fp_colon(n)[..59])),
        (0u8..3).prop_map(|n| format!("a=fingerprint:sha-256 {}", &fp_colon(n)[..50])),
        Just("a=fingerprint:sha-256".to_owned()),
        Just("a=fingerprint:".to_owned()),
        Just("a=sendonly".to_owned()),
        Just("m=audio 9 UDP/TLS/RTP/SAVPF 111".to_owned()),
        "[ -~]{0,60}",
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 600, .. ProptestConfig::default() })]

    #[test]
    fn fingerprint_parser_agrees_with_the_reference_on_structured_sdps(
        lines in prop::collection::vec(sdp_line(), 0..8),
        crlf in any::<bool>(),
    ) {
        let sdp = lines.join(if crlf { "\r\n" } else { "\n" });
        prop_assert_eq!(extract_sha256_fingerprint(&sdp), reference_fingerprint(&sdp));
    }

    #[test]
    fn fingerprint_parser_never_panics_and_only_returns_a_single_valid_value(s in "(?s).{0,300}") {
        if let Some(v) = extract_sha256_fingerprint(&s) {
            prop_assert_eq!(v.len(), 64);
            prop_assert_eq!(reference_fingerprint(&s), Some(v.clone()));
            prop_assert_eq!(normalize_dtls_fingerprint(&v), Some(v));
        }
        let _ = normalize_dtls_fingerprint(&s);
    }
}
