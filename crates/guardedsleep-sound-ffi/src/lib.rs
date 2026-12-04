//! UniFFI surface over `guardedsleep-sound` for the dev build. Wrapper objects only.

// The UniFFI macros expand to `unsafe` FFI glue; like the other facades, this crate may allow it.
#![allow(unsafe_code)]

uniffi::setup_scaffolding!("guardedsleep_sound");
