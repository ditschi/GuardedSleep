//! Two `Link`s (baby + parent) against a fake signaling server and fake WebRTC (ADR-017 §12).

#[path = "../common/mod.rs"]
mod common;

mod audio_tail;
mod chain;
mod dtls;
mod handshake;
mod happy_path;
mod lan_listener;
mod liveness;
mod local_outputs;
mod loss;
mod misc;
mod missed_events;
mod noise;
mod noise_event_lifetime;
mod noise_gate;
mod noise_notice;
mod outage;
mod parent_events;
mod parent_requests;
mod quiet_link;
mod relay_errors;
mod room_activity;
mod scheduling;
mod security;
mod signaling;
mod stale_level;
mod stop;
mod support;
mod transport;
