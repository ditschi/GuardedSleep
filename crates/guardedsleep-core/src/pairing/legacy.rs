//! The v2 pair proof, kept for the golden vectors only.

use super::fingerprint::extract_sha256_fingerprint_v2_legacy;
use super::mac::hmac_sha256_hex;
use crate::protocol::LEGACY_PROTOCOL_VERSION;

/// v2 symmetric proof: HMAC-SHA256(psk, "room|min(fpA,fpB)|max(fpA,fpB)|2"). **Only** kept so the
/// golden `pair_mac` vectors still cross-check against the TypeScript v2 client; never used on a
/// live connection because a peer that knows the room id can reflect it.
pub fn pair_proof_mac_v2_legacy(
    psk: &[u8],
    room_id: &str,
    local_sdp: &str,
    remote_sdp: &str,
) -> Option<String> {
    let a = extract_sha256_fingerprint_v2_legacy(local_sdp)?;
    let b = extract_sha256_fingerprint_v2_legacy(remote_sdp)?;
    let (x, y) = if a < b { (a, b) } else { (b, a) };
    let canonical = format!("{room_id}|{x}|{y}|{LEGACY_PROTOCOL_VERSION}");
    hmac_sha256_hex(psk, &[canonical.as_bytes()])
}
