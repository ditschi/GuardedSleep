//! Wire format shared with the web client (TypeScript types are generated from this module). Parsers mirror the retired TS validators
//! so both implementations accept and reject the same inputs (see `vectors/conformance.json`).
//!
//! One module per message family: the relay messages (`server_message`, `client_message`,
//! `admission`), the sealed signaling payloads (`signal`), the DataChannel messages (`data`)
//! with their status and talk vocabulary, and the field readers they share (`fields`,
//! `scalars`, `words`).

// Untrusted input is parsed here: return errors instead of panicking (AGENTS.md §5.3).
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use serde::{Deserialize, Serialize};

mod admission;
mod child_state_wire;
mod client_encode;
mod client_message;
mod data;
mod device_name;
mod device_status;
mod fields;
mod invite_wire;
mod manage_wire;
mod other_parent;
mod role;
mod scalars;
mod server_message;
mod signal;
mod silence;
mod talk_wire;
mod words;

#[cfg(test)]
mod tests;

// The two device roles of a pairing. Defined here, not in a submodule, so the type keeps its
// path `protocol::Role` in the API snapshots of the bindings (and gets no doc line in the
// generated TypeScript).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum Role {
    Baby,
    Parent,
}

/// Wire protocol version (ADR-017 §1). v2 and v3 peers never mix.
pub const PROTOCOL_VERSION: u32 = 3;
/// Only used by the v2 characterization parser and the `pair_mac` v2 vectors.
pub const LEGACY_PROTOCOL_VERSION: u32 = 2;

pub use admission::{encode_challenge, parse_challenge, valid_nonce};
pub use child_state_wire::{ChildStateMode, ChildStateReason};
pub use client_encode::{encode_admit, encode_hello, encode_ping, encode_signal, valid_room_id};
pub use client_message::{ClientMessage, parse_client_message};
pub use data::{
    DataMessage, NoiseEventRef, encode_data_message, parse_data_message,
    parse_data_message_v2_legacy,
};
pub(crate) use data::{MAX_ASK_IN_MS, is_oversize_child_state};
pub use device_name::{DeviceName, MAX_DEVICE_NAME_CHARS, clean_device_name};
pub use device_status::{
    CandidateType, DeviceStatus, Dnd, MAX_NEXT_ALARM_MIN, MAX_UNIT_WARNINGS, NEXT_ALARM_STEP_MIN,
    NetworkType, Ringer, UnitWarning,
};
pub use invite_wire::{InviteRefusal, InviteText};
pub use manage_wire::{MAX_MANAGED_PLACES, ManageOutcome, ManagedPlace};
pub use other_parent::{GateRelation, OtherParent};
pub use server_message::{IceServersFrame, Member, ServerMessage, parse_server_message};
pub use signal::{
    IceCandidate, MAX_BUNDLED_CANDIDATES, SignalPayload, parse_signal_payload, signal_payload_json,
    valid_aid,
};
pub use silence::{PeerSilence, SilenceStatus, is_web_client, peer_silence, silence_status};
pub use talk_wire::{
    MAX_TALK_RETRY_MS, PlaybackResult, TalkAudible, TalkDenyReason, TalkEndWire, TalkStatus, Talker,
};
