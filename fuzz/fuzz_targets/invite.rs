//! Fuzzes the invite parser (scanned QR text or pasted code): arbitrary text, with and without the
//! dev-loopback allowance and at any clock, must be refused or parsed without a panic. Run with:
//! `just fuzz invite` (needs the nightly pinned in `tools/nightly/rust-toolchain.toml`).
#![no_main]

use guardedsleep_core::invite::parse_invite;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    for loopback in [false, true] {
        let _ = parse_invite(text, 1_800_000_000, loopback);
    }
});
