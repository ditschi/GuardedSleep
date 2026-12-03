//! Two `Link`s (baby + parent) against a fake signaling server and fake WebRTC (ADR-017 §12).

#[path = "../common/mod.rs"]
mod common;

mod dtls;
mod escalation;
mod handshake;
mod happy_path;
mod liveness;
mod misc;
mod missed_events;
mod noise;
mod noise_gate;
mod parent_events;
mod room_activity;
mod security;
mod signaling;
mod stop;
mod support;
