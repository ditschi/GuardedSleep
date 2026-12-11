//! Fuzzes the DataChannel message parser: arbitrary text from the peer must be refused or parsed
//! without a panic, and a parsed message must re-encode to text that parses again. Run with:
//! `just fuzz data_message` (needs the nightly pinned in `tools/nightly/rust-toolchain.toml`).
#![no_main]

use guardedsleep_core::protocol::{encode_data_message, parse_data_message};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    if let Some(msg) = parse_data_message(text) {
        let again = encode_data_message(&msg);
        assert!(
            parse_data_message(&again).is_some(),
            "re-encoded message refused"
        );
    }
});
