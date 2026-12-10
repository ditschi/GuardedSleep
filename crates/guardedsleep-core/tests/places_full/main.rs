//! The parent side of `places_full` (`baby-hub-five-parents` slice 4.1): a baby that has no
//! place for this parent says so over the verified DataChannel, tagged with the parent secret
//! and bound to this attempt's two fingerprints. Driven through real `Link`s against the fake
//! server of `common`; the baby side is injected, because only the hub decides "full".

#[path = "../common/mod.rs"]
mod common;

mod first_pin;
mod parent;
mod support;
