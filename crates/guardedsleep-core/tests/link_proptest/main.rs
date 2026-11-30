//! Random input sequences: the `Link` never panics and never has two live attempts (ADR-017 §3).

#[path = "../common/mod.rs"]
mod common;

mod fingerprint;
mod frames;
mod hostile;
mod sequences;
