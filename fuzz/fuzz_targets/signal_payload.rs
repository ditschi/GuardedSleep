//! Fuzzes the decrypted signal payload parser (offer/answer/candidates from the peer): arbitrary
//! JSON must be refused or parsed without a panic. Run with: `just fuzz signal_payload` (needs the
//! nightly pinned in `tools/nightly/rust-toolchain.toml`).
#![no_main]

use guardedsleep_core::protocol::parse_signal_payload;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(data) {
        let _ = parse_signal_payload(&value);
    }
});
