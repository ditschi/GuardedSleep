//! What the link tells the platform and the UI happened.

use serde::{Deserialize, Serialize};

use super::StartVolumeWord;
use super::quality::{LinkQuality, QualityCause};
use super::status::LinkStatus;
use super::{AlertChannel, ChainToneKind, LinkAction, PauseEndReason};
use crate::invite::InviteMailbox;
use crate::pairing::ParentSecret;
use crate::protocol::{ChildStateMode, ChildStateReason, DeviceName, DeviceStatus, PlaybackResult};
use crate::talk::TalkState;

/// Where a parent's request for its own gate stands (`parent-adjusts-sensitivity` D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum GateRequestState {
    /// Sent; waiting for a status with every requested value (11 s window).
    Pending,
    /// A status carries every requested value.
    Applied,
    /// The window ran out without a matching status.
    Failed,
}

/// Who changed a baby's noise gate: the baby's own settings or a parent's request over its own
/// link (`parent-adjusts-sensitivity` D1). The baby's screen follows only the first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum GateSource {
    Local,
    Parent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum LinkEvent {
    /// Emitted whenever the status changes.
    Status {
        status: LinkStatus,
    },
    /// Escalation reached level 2: this must reach the user as an alarm. Once per outage.
    LinkLost {
        down_ms: u64,
    },
    /// Verified again after an outage that reached level 1 or higher.
    LinkRestored {
        down_ms: u64,
    },
    /// A peer with a wrong key tried to connect after a successful pairing (key in `message_keys`).
    SecurityWarning {
        key: String,
    },
    /// The peer stopped monitoring on purpose. Emitted once per stop.
    PeerStopped,
    /// Parent, never connected: a tone of the not-connected chain.
    ChainTone {
        tone: ChainToneKind,
    },
    /// Parent, never connected: the 5-minute prompt ("Keep trying" / "Stop monitoring").
    ChainPrompt,
    /// Parent: the link is proven and alive; play the positive tone once.
    ConnectedChime,
    AlarmAcknowledged {
        until_ms: u64,
    },
    /// The quality rating of the verified link changed (`quiet-link-no-rtp`).
    QualityChanged {
        quality: LinkQuality,
        cause: Option<QualityCause>,
    },
    /// Baby: the audio sender kept sending while quiet; shown once, with the estimated extra
    /// data per night (`kbps` over 10 h).
    QuietSendLeak {
        kbps: u32,
        mb_per_night: u32,
    },
    /// Parent: the baby unit's list of saved parent devices (`parent-manager-role`).
    ManagePlaces {
        places: Vec<crate::protocol::ManagedPlace>,
        connected: u8,
    },
    /// Parent: the baby unit's answer to a removal request.
    ManageResult {
        id: u32,
        outcome: crate::protocol::ManageOutcome,
    },
    /// Parent, first pairing: the four-digit check code this device shows next to the inviter's
    /// dialog (`parent-invites-parent`). Not key material.
    CheckCode {
        code: String,
    },
    /// Parent (inviter): the baby unit made an invite. Secret-class: it holds the PSK of the new
    /// pairing, so platforms show it as a QR code and never log, store or share it.
    InviteOffered {
        #[cfg_attr(feature = "tsify", tsify(type = "string"))]
        invite: crate::protocol::InviteText,
    },
    /// Parent (inviter): the baby unit refused or ended the invite, and why.
    InviteRefused {
        reason: crate::protocol::InviteRefusal,
    },
    /// Parent (joining device): the baby unit did not accept the invite; the platform deletes the
    /// pairing it prepared for it.
    InviteDeclined,
    /// Parent (inviter): a device proved the invite and waits for "Add": its name and check code.
    InviteJoined {
        #[cfg_attr(feature = "tsify", tsify(type = "string"))]
        name: DeviceName,
        check: String,
    },
    /// Parent: noise alert from the baby.
    NoiseAlert {
        rms: f64,
        probe: bool,
        /// The event this alert belongs to (0 for a probe while no event runs).
        event_id: u64,
        /// An event was already running: no new full alert, no new escalation count. A probe
        /// never starts an event, so for a probe it only says that one runs.
        continued: bool,
    },
    /// Parent: a re-report of the running event arrived (`alarm-on-intermittent-crying`): the
    /// platform vibrates once briefly and plays nothing else. It starts no alert and moves no
    /// window of the event.
    ShortVibration {
        event_id: u64,
    },
    /// Parent: the noise event is over (quiet for 2 minutes, or cleared after its pause).
    /// `ended_ms` is the core's clock when it noticed; `reacted` is acknowledged or paused.
    NoiseEnded {
        event_id: u64,
        last_loud_ms: u64,
        ended_ms: u64,
        reacted: bool,
    },
    /// Parent: a channel of the alert is due (vibration, sound); once per channel and event.
    AlertChannelDue {
        event_id: u64,
        channel: AlertChannel,
    },
    /// Parent: the warning tone plays now (every volume step until a reaction).
    AlertToneDue {
        event_id: u64,
        index: u8,
    },
    /// Parent: re-alert the notification (the wrist and other paired devices) at index 0 (alert
    /// start) and 1 to 4 (every 20 s) until a reaction or the event end; at most 5 per event
    /// (`add-watch-and-assistive-alerts` D0). The platform posts the notification again with
    /// alerting.
    NotificationRealertDue {
        event_id: u64,
        index: u8,
    },
    /// Parent: the audio continues at volume step `index` (0 to 4).
    AlertVolumeStep {
        event_id: u64,
        index: u8,
    },
    /// Parent: the local test alert decided its start volume; `word` is for the test sheet only
    /// (`parent-alerts` "Test alert names the start volume"), once per local test.
    StartVolumeTested {
        event_id: u64,
        word: StartVolumeWord,
    },
    /// Parent (holder): the hub's answer to a start of the child state. `delivered` means the
    /// other parent device answered in time, `nobody_else` that none was connected, `held` that
    /// the other parent holds the state already (this start holds nothing) and `ask` that the
    /// hub wants the holder to ask. `other_name` is the other parent's stored name (empty if none;
    /// the UI picks the fallback).
    ChildStateResult {
        id: u64,
        delivered: bool,
        nobody_else: bool,
        held: bool,
        ask: bool,
        other_name: String,
    },
    /// Parent: the other parent's child state changed. `mode` is `Visit`, `Stay` or `None` (the
    /// state ended; `reason` says why, and is `Lost` when the hub fell silent).
    OtherChildState {
        mode: ChildStateMode,
        name: String,
        reason: Option<ChildStateReason>,
        /// A visit: the time left to the holder's next question, in ms at this event (the
        /// platform turns it into a clock time). `None` for a stay and for a state without one.
        until_in_ms: Option<u64>,
    },
    /// Holder: the core asks "still with the child?" (`attempt` 1) or vibrates again after 1 min
    /// without an answer (`attempt` 2; `one-quiet-rule` D5).
    ChildStateAsk {
        attempt: u8,
    },
    /// Holder: the hub's loud-child question (`one-quiet-rule` D6): the other parent's noise runs
    /// and nobody tapped. The holder vibrates and asks again every time; a tap is a new `stay`.
    AskLoudChild {
        other_name: String,
    },
    /// Holder: the own state started or was confirmed; a visit's time left to the next question,
    /// in ms at this event (the platform turns it into a clock time). `None` for a stay.
    OwnChildStateTime {
        next_ask_in_ms: Option<u64>,
    },
    /// Holder: the own child state ended (`Unanswered`, `Lost`, `Ended`, ...).
    ChildStateEnded {
        reason: ChildStateReason,
    },
    /// Parent: Quiet runs until `until_ms`.
    PauseStarted {
        until_ms: u64,
    },
    /// Parent: the banner changed the duration; the pause now ends at `until_ms`.
    PauseChanged {
        until_ms: u64,
    },
    /// Parent: the pause is over.
    PauseEnded {
        reason: PauseEndReason,
    },
    /// Parent: a new noise event starts; `soft` alerts begin with display and vibration and
    /// add tone and audio only after loud time accumulated. `test` marks the compressed test
    /// event: the platform labels it and posts no missed alert.
    NoiseAlertStarted {
        event_id: u64,
        soft: bool,
        test: bool,
    },
    /// Parent: a pause ended through quiet and the soft alert window is open until `until_ms`.
    SoftWindowOpened {
        until_ms: u64,
    },
    /// Parent: a pause closed the open soft alert window (`talk-then-listen`, design D4); the
    /// platform forgets the stored end, so a restart restores nothing.
    SoftWindowClosed,
    PeerHeartbeat {
        seq: u64,
        rms: Option<f64>,
        /// Baby: the room is active (`add-room-activity`).
        active: bool,
    },
    PeerStatus {
        status: DeviceStatus,
    },
    /// Parent: the state of its request for its own gate (`parent-adjusts-sensitivity` D6).
    NoiseGateRequest {
        state: GateRequestState,
    },
    /// Parent: whether this device may change the baby's gate (`parent-adjusts-sensitivity` D2):
    /// false for a parent that was never pinned (it reconnects once). Told with the first status of
    /// a link and when it changes.
    GateControl {
        allowed: bool,
    },
    /// Parent: a request came less than 1 000 ms after the last and was not sent. Not a request
    /// state: the first request stays pending (`parent-adjusts-sensitivity` D5).
    NoiseGateRequestTooSoon,
    /// Parent: "Undo" is offered or gone again (`parent-adjusts-sensitivity` D10). Stub of the
    /// red step: never emitted yet.
    NoiseGateUndo {
        available: bool,
    },
    /// Parent: `<15 %` and not charging, or `<5 %`; once per crossing.
    LowBattery {
        pct: u8,
        critical: bool,
    },
    ChargerUnplugged,
    /// Parent: noise the baby buffered while the link was down. Show `count` only if `complete`.
    MissedEvents {
        count: u32,
        max_rms: f64,
        complete: bool,
        down_ms: u64,
    },
    /// Baby: the core handed a noise event (not a probe) to a trusted link, at level `rms`. It
    /// does not mean the parent displayed it.
    NoiseAlertSent {
        rms: f64,
    },
    /// Baby: the noise gate in effect changed through `set_noise_gate`.
    NoiseGateChanged {
        threshold: f64,
        hold_ms: u64,
        window_ms: u64,
        source: GateSource,
    },
    /// The Listen started or ended (Stop, its time ran out, or a talk release started it).
    ListenChanged {
        enabled: bool,
    },
    /// Parent: a Listen runs until `until_ms` (core clock): emitted at its start, at every
    /// "+1 min" and at every talk release that moves the end (`one-quiet-rule` D3). The platforms
    /// only show this end and never compute it.
    ListenUntil {
        until_ms: u64,
    },
    /// Parent, never connected since its start: a verified `places_full` ended the session.
    PlacesFull,
    /// Baby: this link was refused with `places_full`.
    RefusedPlacesFull,
    /// Parent: a verified `places_removed` ended the session; the baby device removed this device
    /// (`parent-manager-role`). The platform deletes the pairing and shows the card.
    Removed,
    /// Baby: a tombstone link answered its parent with `places_removed`.
    RefusedRemoved,
    /// Diagnostic reason of a failed or ended attempt; not a UI key.
    Failed {
        reason: String,
    },
    /// The parent secret to persist, next to the PSK, as `LinkConfig::pinned_parent` together with
    /// `window_until_s` as `LinkConfig::pin_window_until_s`. Emitted by the parent when it draws the
    /// secret and again before every repeat of `parent_pin` while the baby has not acknowledged it
    /// (`window_until_s`: the end of the first-pairing window), once more with `None` when the
    /// baby acknowledged it; and by the baby when it pins (`None`). Repeats are idempotent.
    ///
    /// **Binding rule:** the platform must durably persist the secret before it executes any later
    /// action of the same `handle` output (the `parent_pin` message follows in that very output). If
    /// persisting fails it must drop the rest of the output; the next repeat emits the event again.
    /// Secret-class: the one event that carries a secret, so platforms must never log it.
    ParentPinned {
        #[cfg_attr(feature = "tsify", tsify(type = "string"))]
        secret: ParentSecret,
        #[cfg_attr(feature = "tsify", tsify(optional))]
        window_until_s: Option<u64>,
    },
    /// Baby: the parent device that is now trusted for this attempt, by the name it sent over the
    /// verified DataChannel ("Connected to `<name>`"). Empty if the parent sent none.
    ParentConnected {
        #[cfg_attr(feature = "tsify", tsify(type = "string"))]
        name: DeviceName,
    },
    /// Parent: the baby device acknowledged the secret at the first verification of a pairing, by
    /// the name it sent over the verified DataChannel. Empty if it sent none (or an old baby
    /// omitted the field). Once per pairing; later verifications report no name.
    BabyConnected {
        #[cfg_attr(feature = "tsify", tsify(type = "string"))]
        name: DeviceName,
    },
    /// Parent: the baby sent its current mailbox set; the platform replaces its stored set.
    MailboxesUpdated {
        mailboxes: Vec<InviteMailbox>,
    },
    /// A calm hint appeared or went away (`active`); `key` is `clock_skew` or
    /// `recovery_path_unavailable`. Not an alarm.
    Hint {
        key: String,
        active: bool,
    },
    /// Parent: the talk state for the UI (one moment, speak now, ended, denied).
    TalkChanged {
        state: TalkState,
    },
    /// Baby: a parent's voice plays (`active`) or stopped, with how long it played. The baby unit
    /// shows its indicator and the "last talk" line from this.
    TalkActive {
        active: bool,
        duration_ms: u64,
    },
    /// Noise detection is paused (`paused`) or runs again: the baby's own gate, or the parent's
    /// reading of the baby's status. Every trusted parent shows it.
    NoisePaused {
        paused: bool,
    },
    /// Parent: the result of the baby unit's playback check of a talk. `unconfirmed` means the
    /// voice may not have been audible there.
    TalkPlayback {
        result: PlaybackResult,
    },
}

/// Puts `event` on the action list for the platform.
pub(super) fn emit(out: &mut Vec<LinkAction>, event: LinkEvent) {
    out.push(LinkAction::Emit { event });
}
