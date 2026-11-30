//! The DTLS fingerprint an SDP commits to, and the fingerprint the platform reports.

/// What one SDP line says about the fingerprint.
enum FingerprintLine {
    /// Not a `sha-256` fingerprint attribute (another line, or another hash algorithm).
    Unrelated,
    Sha256(String),
}

/// Reads one SDP line. `None` is a fingerprint attribute that cannot be trusted: without an
/// algorithm, or a malformed `sha-256` value.
fn fingerprint_line(line: &str) -> Option<FingerprintLine> {
    let Some(rest) = line.strip_prefix("a=fingerprint:") else {
        return Some(FingerprintLine::Unrelated);
    };
    let (algorithm, value) = rest.split_once(' ')?;
    if algorithm.is_empty() {
        return None;
    }
    if !algorithm.eq_ignore_ascii_case("sha-256") {
        return Some(FingerprintLine::Unrelated);
    }
    normalize_sha256_fingerprint(value.trim(), true).map(FingerprintLine::Sha256)
}

/// The DTLS fingerprint an SDP commits to, lowercase hex without separators (64 characters).
///
/// libwebrtc authenticates DTLS against the real `a=fingerprint` attribute lines, so this parser
/// reads exactly those: every line that *starts with* `a=fingerprint:` at session or media level
/// (CRLF or LF). Only `sha-256` lines count; they must all be well-formed (`XX:XX:...`, 32 bytes)
/// and carry **one distinct value**. Anything else (none, several different values, a malformed
/// sha-256 line, a fingerprint hidden inside `s=` or another attribute) yields `None`, and the
/// caller fails the attempt with `fingerprint_invalid`.
pub fn extract_sha256_fingerprint(sdp: &str) -> Option<String> {
    let mut found: Option<String> = None;
    for line in sdp.split('\n').map(|raw| raw.trim_end_matches('\r')) {
        if let FingerprintLine::Sha256(fp) = fingerprint_line(line)? {
            if found.as_ref().is_some_and(|existing| *existing != fp) {
                return None;
            }
            found = Some(fp);
        }
    }
    found
}

/// Normalizes a SHA-256 certificate fingerprint to lowercase hex without separators.
/// Accepts the WebRTC colon form (`AB:CD:...`, as in `RTCCertificateStats.fingerprint`) and plain
/// 64-character hex; anything that is not exactly 32 bytes yields `None`.
pub fn normalize_dtls_fingerprint(value: &str) -> Option<String> {
    let v = value.trim();
    normalize_sha256_fingerprint(v, v.contains(':'))
}

fn normalize_sha256_fingerprint(value: &str, colons: bool) -> Option<String> {
    let hex: String = if colons {
        let groups: Vec<&str> = value.split(':').collect();
        if groups.len() != 32 || groups.iter().any(|g| g.len() != 2) {
            return None;
        }
        groups.concat()
    } else {
        value.to_owned()
    };
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| hex.to_ascii_lowercase())
}

/// The v2 TypeScript extractor: first `a=fingerprint:sha-256` substring anywhere (also inside
/// `s=`), hex up to the first other character. **Insecure**; kept only so the golden `pair_mac`
/// v2 vectors keep cross-checking against the old client and so the simulator can model the
/// attacker's view. Never used on a live connection.
pub fn extract_sha256_fingerprint_v2_legacy(sdp: &str) -> Option<String> {
    const PREFIX: &str = "a=fingerprint:sha-256";
    let lower = sdp.to_ascii_lowercase();
    let start = lower.find(PREFIX)? + PREFIX.len();
    let rest = &sdp[start..];
    if !rest.starts_with(|c: char| c.is_whitespace()) {
        return None;
    }
    let value: String = rest
        .chars()
        .skip_while(|c| c.is_whitespace())
        .take_while(|c| c.is_ascii_hexdigit() || *c == ':' || c.is_whitespace())
        .filter(|c| c.is_ascii_hexdigit())
        .collect::<String>()
        .to_ascii_lowercase();
    (!value.is_empty()).then_some(value)
}
