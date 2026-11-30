//! The pairing key and the room id derived from it.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hkdf::Hkdf;
use sha2::Sha256;

const ROOM_INFO: &[u8] = b"gs-room/3";

/// Accepts base64url with or without padding, like `decodeBase64UrlToBytes`.
pub fn decode_psk(b64url: &str) -> Option<Vec<u8>> {
    let trimmed = b64url.trim().trim_end_matches('=');
    URL_SAFE_NO_PAD.decode(trimmed).ok()
}

pub fn encode_psk(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Room id derived from the PSK: base64url (no padding) of HKDF-SHA256(ikm = psk, empty salt,
/// info `gs-room/3`) truncated to 128 bit, i.e. 22 characters. Nobody without the PSK can guess it.
pub fn derive_room_id(psk: &[u8]) -> String {
    let hk = Hkdf::<Sha256>::new(None, psk);
    let mut okm = [0u8; 16];
    // Infallible: HKDF-SHA256 only rejects outputs longer than 255 * 32 bytes.
    #[allow(clippy::expect_used)]
    hk.expand(ROOM_INFO, &mut okm)
        .expect("16 bytes is a valid HKDF-SHA256 output length");
    URL_SAFE_NO_PAD.encode(okm)
}
