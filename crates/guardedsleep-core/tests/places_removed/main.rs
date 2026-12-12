//! The removed outcome (`parent-manager-role` slice 4): a baby that keeps a tombstone for a
//! removed pairing answers the retrying parent with `places_removed`, tagged with the existing
//! places-full key and bound to the attempt and the outcome. Driven through real `Link`s against
//! the fake server of `common`.

#[path = "../common/mod.rs"]
mod common;

mod baby;
mod parent;
mod support;
mod unreachable;
