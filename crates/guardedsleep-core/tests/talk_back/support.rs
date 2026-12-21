//! Drivers of the talk-back tests.

use crate::common::*;
use guardedsleep_core::link::{LinkAction, LinkEvent, LinkInput};
use guardedsleep_core::protocol::{DeviceStatus, TalkDenyReason};
use guardedsleep_core::talk::{TalkLevel, TalkState};
use serde_json::Value;

pub const HOLD_MS: u64 = 1_000;

/// A pair whose baby platform captures raw; nobody started yet.
pub fn raw_capture_world() -> World {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.input(BABY, LinkInput::SetRawCapture { raw: true });
    w
}

/// A connected pair whose baby platform captures raw.
pub fn raw_capture_pair() -> World {
    let mut w = raw_capture_world();
    w.connect_pair();
    w
}

/// A connected pair whose baby platform captures raw and has heard 3 s of a quiet room.
pub fn talk_world() -> World {
    let mut w = raw_capture_pair();
    room(&mut w, 3_000, 0.01);
    w
}

/// `n` talks of the full 30 s, each followed by the cooldown.
pub fn full_talks(w: &mut World, n: usize) {
    for _ in 0..n {
        start_talk(w, 0.01);
        level(w, 31_000, 0.01, Some(0.3));
        room(w, 14_000, 0.01);
    }
}

/// The baby's microphone level for `ms`, in 100 ms steps, with the parent's voice at `voice`.
pub fn level(w: &mut World, ms: u64, room: f64, voice: Option<f64>) {
    for _ in 0..ms / 100 {
        w.advance_by(100, 100);
        w.input(BABY, LinkInput::AudioLevel { rms: room });
        if let Some(v) = voice {
            w.input(BABY, LinkInput::TalkLevel { rms: v });
        }
    }
}

pub fn room(w: &mut World, ms: u64, rms: f64) {
    level(w, ms, rms, None);
}

pub fn attempt(w: &World, n: usize) -> u32 {
    w.nodes[n].link.live_attempt().expect("live attempt")
}

pub fn press(w: &mut World) {
    w.input(PARENT, LinkInput::SetTalk { pressed: true });
}

pub fn release(w: &mut World) {
    w.input(PARENT, LinkInput::SetTalk { pressed: false });
}

pub fn chime_done(w: &mut World) {
    let attempt = attempt(w, BABY);
    w.input(BABY, LinkInput::TalkChimeDone { attempt });
}

/// Press, let the chime play for 600 ms at `chime_room`, finish it and attach the microphone. The
/// talk is running afterwards; returns the time of the grant.
pub fn start_talk(w: &mut World, chime_room: f64) -> u64 {
    press(w);
    level(w, 600, chime_room, None);
    chime_done(w);
    let granted = w.now;
    w.input(PARENT, LinkInput::TalkMicAttached);
    granted
}

pub fn parent_states(w: &World) -> Vec<TalkState> {
    w.nodes[PARENT]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::TalkChanged { state } => Some(*state),
            _ => None,
        })
        .collect()
}

pub fn last_state(w: &World) -> Option<TalkState> {
    parent_states(w).last().copied()
}

pub fn actions(w: &World, n: usize) -> Vec<LinkAction> {
    w.nodes[n]
        .talk_actions
        .iter()
        .map(|(_, a)| a.clone())
        .collect()
}

pub fn playback_calls(w: &World) -> Vec<(u64, bool, u64)> {
    w.nodes[BABY]
        .talk_actions
        .iter()
        .filter_map(|(t, a)| match a {
            LinkAction::SetTalkPlayback {
                enabled, until_ms, ..
            } => Some((*t, *enabled, *until_ms)),
            _ => None,
        })
        .collect()
}

pub fn mic_calls(w: &World) -> Vec<bool> {
    actions(w, PARENT)
        .iter()
        .filter_map(|a| match a {
            LinkAction::SetTalkMic { enabled, .. } => Some(*enabled),
            _ => None,
        })
        .collect()
}

pub fn data(w: &World, n: usize, ty: &str) -> Vec<(u64, Value)> {
    w.nodes[n]
        .data_sent
        .iter()
        .filter(|(_, v)| v["type"] == ty)
        .cloned()
        .collect()
}

pub fn denied(w: &World) -> Vec<Option<TalkDenyReason>> {
    parent_states(w)
        .into_iter()
        .filter_map(|s| match s {
            TalkState::Denied { reason } => Some(reason),
            _ => None,
        })
        .collect()
}

pub fn baby_events(w: &World, f: impl Fn(&LinkEvent) -> bool) -> usize {
    w.nodes[BABY].events.iter().filter(|e| f(e)).count()
}

pub fn last_peer_status(w: &World) -> DeviceStatus {
    w.nodes[PARENT]
        .events
        .iter()
        .rev()
        .find_map(|e| match e {
            LinkEvent::PeerStatus { status } => Some(status.clone()),
            _ => None,
        })
        .expect("a peer status")
}

pub fn settings(w: &mut World, enabled: bool, chime: bool) {
    w.input(
        BABY,
        LinkInput::SetTalkBack {
            enabled,
            level: TalkLevel::new(50),
            chime,
        },
    );
}

pub fn raw(msg: Value) -> String {
    msg.to_string()
}
