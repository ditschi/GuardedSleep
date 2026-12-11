//! Fuzzes the relay's inbound frame path (budget, size, JSON parse, one handler per message type):
//! arbitrary bytes, sent as one and as several frames on a fresh connection, must never panic the
//! relay. Run with: `just fuzz relay_frame` (needs the nightly pinned in
//! `tools/nightly/rust-toolchain.toml`).
#![no_main]

use guardedsleep_relay::{ClientKey, ConnId, DeterministicEntropy, Relay, RelayConfig};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut relay = Relay::new(RelayConfig::default(), DeterministicEntropy::new(7));
    let conn = ConnId(1);
    let _ = relay.on_connect(conn, ClientKey(1), 0);
    let _ = relay.on_frame(conn, data, 1);
    // The same bytes split on newlines: several short frames in a row reach later states.
    for (i, part) in data.split(|b| *b == b'\n').enumerate() {
        let _ = relay.on_frame(conn, part, 10 + i as u64);
    }
});
