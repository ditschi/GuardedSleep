//! Application messages on the DataChannel: the message type, its parser and its encoder.

use serde::Serialize;

use super::child_state_wire::{ChildStateMode, ChildStateReason};
use super::device_status::DeviceStatus;
use super::invite_wire::{InviteRefusal, InviteText};
use super::manage_wire::{ManageOutcome, ManagedPlace};
use super::talk_wire::{PlaybackResult, TalkDenyReason, TalkEndWire};
use crate::invite::InviteMailbox;
use crate::pairing::ParentSecret;

mod encode;
mod invite;
mod manage;
mod parse;

pub use encode::encode_data_message;
#[cfg(test)]
pub(crate) use parse::MAX_DATA_MESSAGE_BYTES;
pub use parse::{parse_data_message, parse_data_message_v2_legacy};

/// The id of one noise event of a baby hub: a nonce drawn at every hub start plus a counter, so
/// an id from before a restart never matches a later event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct NoiseEventRef {
    pub nonce: u32,
    pub seq: u32,
}

/// Application messages on the DataChannel.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DataMessage {
    Heartbeat {
        t: f64,
        seq: u64,
        battery: Option<f64>,
        rms: Option<f64>,
        /// The baby's noise gate is in its loud state; absent on the wire means false. The parent
        /// keeps a noise event alive on it, because the gate stays loud through short pauses.
        loud: bool,
        /// The baby's room is active (a minute with much loud time); absent on the wire means
        /// false. Only the baby sets it, the baby ignores it from a parent.
        active: bool,
        /// The last heartbeat `seq` received from the peer; absent until one arrived
        /// (`quiet-link-no-rtp`, round-trip time).
        #[serde(skip_serializing_if = "Option::is_none")]
        ack: Option<u64>,
        /// Milliseconds between receiving that heartbeat and sending this one.
        #[serde(skip_serializing_if = "Option::is_none")]
        ack_hold_ms: Option<u64>,
    },
    Listen {
        enabled: bool,
    },
    NoiseAlert {
        rms: f64,
        t: f64,
        probe: bool,
        /// The baby hub's id of this noise event, so that two parents recognise one event
        /// (`multi-parent-pairings`). Absent from a baby that is not a hub link.
        #[serde(skip_serializing_if = "Option::is_none")]
        event: Option<NoiseEventRef>,
        /// A short re-report of the event named by `event` (`alarm-on-intermittent-crying`): the
        /// baby alone decides. Absent on a full alarm; a marker of another type rejects the
        /// message.
        #[serde(skip_serializing_if = "Option::is_none")]
        reopen: Option<bool>,
    },
    ProbeTest {
        t: f64,
    },
    /// Parent to baby: "I'm going to the baby" for the running noise event (`multi-parent-pairings`).
    NoiseAck {
        event: NoiseEventRef,
    },
    /// Baby to the other parent: the event was claimed; `since` is the claim time on the hub clock
    /// in milliseconds.
    NoiseAckedElsewhere {
        event: NoiseEventRef,
        since: u64,
    },
    /// Baby to the claiming parent: whether the claim reached another parent device.
    /// `nobody_else` is true when it did not because no other link had the event open; an older
    /// baby omits it, which reads as false.
    NoiseAckResult {
        event: NoiseEventRef,
        delivered: bool,
        nobody_else: bool,
    },
    /// Baby to the other parent: the claim ended (its time ran out, the claimer's link dropped or
    /// the event is over), so the silenced alert may continue.
    NoiseClaimEnded {
        event: NoiseEventRef,
    },
    /// Parent (holder) to baby hub: start, confirm, refresh or end a child state. Never a name; a
    /// parent never sets the reasons `lost` and `unconfirmed`.
    ChildState {
        id: u64,
        mode: ChildStateMode,
        lease_ms: u64,
        reason: Option<ChildStateReason>,
    },
    /// Baby hub to the holder: what became of the start, and the other parent's stored name.
    ChildStateResult {
        id: u64,
        delivered: bool,
        nobody_else: bool,
        held: bool,
        ask: bool,
        other_name: String,
    },
    /// Baby hub to the other parent: the state, a refresh, an explicit none or an end, with the
    /// holder's stored name.
    ChildStateOther {
        id: u64,
        mode: ChildStateMode,
        lease_ms: u64,
        reason: Option<ChildStateReason>,
        name: String,
    },
    /// The other parent to the hub: the relayed state with this `id` arrived.
    ChildStateSeen {
        id: u64,
    },
    /// Parent to baby: open the released links for a rejoin window again.
    ReopenJoin,
    PairProof {
        mac: String,
    },
    OpenSettings,
    /// Baby to parent (v3), flattened on the wire.
    DeviceStatus(DeviceStatus),
    /// Baby to parent after a verification that follows an outage (v3).
    MissedEvents {
        count: u32,
        max_rms: f64,
        complete: bool,
        down_ms: u64,
    },
    /// Parent to baby: switch the baby phone to silent (v3). There is no remote "off".
    QuietRequest,
    /// Parent to baby: set the threshold, the hold time or both of the parent's own link. Present
    /// fields are in range (`noise::validate_gate_params`), at least one is present, an absent one
    /// stays as it was (`parent-adjusts-sensitivity` D1).
    SetNoiseGate {
        #[serde(skip_serializing_if = "Option::is_none")]
        threshold: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        hold_ms: Option<u64>,
        /// The window of the loud-time rule, 2000..=60000 and at least twice the hold time.
        #[serde(skip_serializing_if = "Option::is_none")]
        window_ms: Option<u64>,
    },
    /// The sender stops monitoring on purpose (v3).
    StopNotice,
    /// Parent to baby, once, at the first verification: the parent secret and the parent device's
    /// name. Only ever sent over a verified DataChannel (`alpha-connection-model` design section 4).
    ParentPin {
        secret: ParentSecret,
        name: String,
        /// The four-digit check code the joining device shows (`parent-invites-parent`); `None`
        /// from an older parent, which shows none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        check: Option<String>,
    },
    /// Baby to parent: the secret was pinned, and the baby's device name (display data, never part
    /// of a proof; empty means none, and an old baby omits the field).
    PinAck {
        name: String,
    },
    /// Parent to baby after every later verification: the proof of the parent secret, bound to both
    /// DTLS fingerprints (`pairing::parent_proof_mac`), and the device's current name.
    ParentProof {
        mac: String,
        name: String,
    },
    /// Baby to parent, the "places full" outcome with its attempt-bound tag
    /// (`PinPurpose::PlacesFull`, `pairing::places_full_mac`).
    PlacesFull {
        mac: String,
    },
    /// Baby to parent: the baby keeps a tombstone for this pairing, a manager removed the parent
    /// device (`parent-manager-role`). Tagged like `PlacesFull` with the outcome bound into the
    /// input (`pairing::PlacesOutcome::Removed`); no new key.
    PlacesRemoved {
        mac: String,
    },
    /// Baby to a pinned parent, right after the parent proof checked out: the baby's own proof of
    /// the secret, bound to both DTLS fingerprints (`pairing::baby_proof_mac`), and the baby's
    /// current device name (display data, outside the MAC).
    BabyProof {
        mac: String,
        name: String,
    },
    /// Baby to parent after verification: the mailbox set the parent stores for later recoveries.
    Mailboxes {
        mailboxes: Vec<InviteMailbox>,
    },
    /// Parent to baby: the parent holds the talk button. `id` is the parent's own counter; every
    /// other talk message names it, and a message with another id than the current talk is stale.
    TalkRequest {
        id: u64,
    },
    /// Baby to parent: the talk may start; the baby ends it itself `max_ms` after this message.
    TalkGrant {
        id: u64,
        max_ms: u64,
    },
    /// Baby to parent: no talk. An unknown `reason` parses as `None`.
    TalkDeny {
        id: u64,
        reason: Option<TalkDenyReason>,
    },
    /// Either side ends the talk `id` (the parent released, the baby's deadline or switch).
    TalkEnd {
        id: u64,
        /// Additive and optional; an unknown word parses as `None`.
        reason: Option<TalkEndWire>,
    },
    /// Baby to parent, once per talk: the result of the playback check.
    TalkPlayback {
        id: u64,
        result: PlaybackResult,
    },
    /// Manager to baby hub: send the list of saved parent devices (`parent-manager-role`).
    ManageListRequest,
    /// Baby hub to manager: the saved parent devices and what is left of tonight's budget.
    ManagePlaces {
        places: Vec<ManagedPlace>,
        connected: u8,
    },
    /// Manager to baby hub: remove the saved parent device `id`.
    ManageRemove {
        id: u32,
    },
    /// Baby hub to manager: what became of the removal of `id`.
    ManageResult {
        id: u32,
        outcome: ManageOutcome,
    },
    /// Manager to baby hub: make an invite for another parent device (`parent-invites-parent`).
    InviteRequest,
    /// Baby hub to the manager: the invite text (the `invite` codec) to show as a QR code.
    InviteOffer {
        invite: InviteText,
    },
    /// Baby hub to the manager: no invite, and why. Authenticated by the channel.
    InviteRefused {
        reason: InviteRefusal,
    },
    /// Manager to baby hub: drop the open invite and whatever is pending on it.
    InviteCancel,
    /// Baby hub to the manager: a device proved the invite and waits; its own name and the four
    /// digit check code it shows. Neither carries key material.
    InviteJoined {
        device_name: String,
        check: String,
    },
    /// Baby hub to the joining device: the invite was not accepted (refused, timed out or ended),
    /// so it deletes the pairing it prepared. Authenticated by the channel; no new key or MAC.
    InviteDeclined,
    /// Manager to baby hub: add the waiting device (`accept`) or discard it.
    InviteConfirm {
        accept: bool,
    },
}
