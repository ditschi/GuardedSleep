//! wasm-bindgen surface for the web client and Node conformance tests. JSON strings keep the
//! boundary small; the shapes are the serde forms of `Input` / `Action`. The TypeScript
//! definitions of those shapes are derived from the core types (tsify) and land in the generated
//! `.d.ts`.

// wasm-bindgen expands to `unsafe` glue. This is the one place besides the UniFFI facade where
// it is allowed; the workspace lint denies it everywhere else and the core forbids it.
#![allow(unsafe_code)]

use wasm_bindgen::prelude::*;

mod alarm;
mod invite;
mod session;

pub use alarm::{alarm_tone_demo, alarm_tones, resolve_alarm_tone};
pub use invite::{build_invite, filter_only_local, parse_invite};
pub use session::{WasmLink, WasmSession};

/// JSON array of every UI key the core can emit.
#[wasm_bindgen(js_name = messageKeys)]
pub fn message_keys() -> String {
    serde_json::to_string(guardedsleep_core::link::message_keys()).unwrap_or_else(|_| "[]".into())
}

/// Lowest noise-gate threshold any message or setting may carry (linear RMS, about -56 dBFS).
#[wasm_bindgen(js_name = minNoiseThreshold)]
pub fn min_noise_threshold() -> f64 {
    guardedsleep_core::noise::MIN_NOISE_THRESHOLD
}

#[wasm_bindgen(js_name = deriveRoomId)]
pub fn derive_room_id(psk: &[u8]) -> String {
    guardedsleep_core::pairing::derive_room_id(psk)
}

#[wasm_bindgen(js_name = conformanceEval)]
pub fn conformance_eval(case_json: &str) -> String {
    guardedsleep_core::conformance::evaluate(case_json)
}

// The test-only envelope entry points (fixed-nonce sealing, key export) must not exist in a build
// without the `conformance` feature, which is what ships.
#[cfg(all(test, not(feature = "conformance")))]
mod release_surface {
    #[test]
    fn envelope_test_entry_points_are_absent() {
        for kind in ["envelope_key", "envelope_seal", "envelope_open"] {
            let case = format!(r#"{{"kind":"{kind}"}}"#);
            let got = super::conformance_eval(&case);
            assert!(got.contains("unknown kind"), "{kind}: {got}");
        }
    }
}
