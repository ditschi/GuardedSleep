//! UniFFI surface for Kotlin (Android) and Swift (iOS) over `guardedsleep-core` (ADR-015, ADR-020).
//! Wrapper objects only: all safety logic stays in the sans-IO core.

// The UniFFI macros expand to `unsafe` FFI glue. This is the one place besides the wasm facade
// where it is allowed; the workspace lint denies it everywhere else and the core forbids it.
#![allow(unsafe_code)]

mod alarm;
mod config;
mod error;
mod invite;
mod objects;
mod remote_types;

pub use alarm::{alarm_tone_demo, alarm_tones, resolve_alarm_tone};
pub use config::{default_link_config, default_session_config};
pub use error::CoreError;
pub use invite::{InviteError, ParsedInvite, build_invite, filter_only_local, parse_invite};
pub use objects::{CoreLink, CoreSession};

// The namespace keeps the Kotlin package `uniffi.guardedsleep_core` that the Android code imports.
uniffi::setup_scaffolding!("guardedsleep_core");

/// Every status key, cause hint and security-warning key the core can emit.
#[uniffi::export]
pub fn message_keys() -> Vec<String> {
    guardedsleep_core::link::message_keys()
        .iter()
        .map(|k| (*k).to_owned())
        .collect()
}

/// Lowest noise-gate threshold any message or setting may carry (linear RMS, about -56 dBFS). The
/// clients clamp their slider and stored value with it instead of a second literal.
#[uniffi::export]
pub fn min_noise_threshold() -> f64 {
    guardedsleep_core::noise::MIN_NOISE_THRESHOLD
}

#[uniffi::export]
pub fn derive_room_id(psk: Vec<u8>) -> String {
    guardedsleep_core::pairing::derive_room_id(&psk)
}

#[uniffi::export]
pub fn encode_psk(bytes: Vec<u8>) -> String {
    guardedsleep_core::pairing::encode_psk(&bytes)
}

#[uniffi::export]
pub fn conformance_eval(case_json: String) -> String {
    guardedsleep_core::conformance::evaluate(&case_json)
}

// The test-only envelope entry points (fixed-nonce sealing, key export) must not exist in a build
// without the `conformance` feature, which is what ships.
#[cfg(all(test, not(feature = "conformance")))]
mod release_surface {
    #[test]
    fn envelope_test_entry_points_are_absent() {
        for kind in ["envelope_key", "envelope_seal", "envelope_open"] {
            let case = format!(r#"{{"kind":"{kind}"}}"#);
            let got = super::conformance_eval(case);
            assert!(got.contains("unknown kind"), "{kind}: {got}");
        }
    }
}
