//! What the link asks the platform to do.

use serde::{Deserialize, Serialize};

use super::event::LinkEvent;
use crate::ice::IceServer;
use crate::mailbox::{MailboxId, MailboxKind};
use crate::protocol::IceCandidate;
use crate::talk::TalkLevel;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum LinkAction {
    /// Open a socket to exactly `url` for mailbox `id`.
    /// After `close_mailbox` the platform discards further events of that socket; a failed open is
    /// reported as `mailbox_closed`.
    OpenMailbox {
        id: MailboxId,
        kind: MailboxKind,
        url: String,
    },
    /// Send one WebSocket text frame on mailbox `id`.
    MailboxSend {
        id: MailboxId,
        frame: String,
    },
    CloseMailbox {
        id: MailboxId,
    },
    /// `ice_servers`: the STUN/TURN servers of the pairing's relays for this attempt (design
    /// section 7); the platform adds a user-entered TURN server. Empty (and then omitted) for a
    /// pairing without a relay mailbox: host candidates only.
    CreateAttempt {
        attempt: u32,
        offerer: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        ice_servers: Vec<IceServer>,
    },
    CloseAttempt {
        attempt: u32,
    },
    CreateOffer {
        attempt: u32,
    },
    SetRemoteDescription {
        attempt: u32,
        sdp_type: String,
        sdp: String,
    },
    CreateAnswer {
        attempt: u32,
    },
    AddIceCandidate {
        attempt: u32,
        candidate: IceCandidate,
    },
    SendData {
        attempt: u32,
        text: String,
    },
    SetMicEnabled {
        enabled: bool,
    },
    /// Baby: switch the phone to silent (ringer / DND), then answer with `quiet_applied`.
    ApplyQuiet,
    /// Baby: mix a synthetic tone into the outgoing stream; never play it on the baby phone.
    SendProbeTone {
        duration_ms: u64,
    },
    /// Parent: attach (`enabled`) or detach and dispose the microphone on the talk sender of
    /// `attempt`. Always `false` when a talk ends, whatever the reason.
    SetTalkMic {
        attempt: u32,
        enabled: bool,
    },
    /// Parent: mute (`ducked`) or resume the baby's audio of `attempt` while the button is held
    /// (half duplex). Alerts are not affected.
    SetPlaybackDucked {
        attempt: u32,
        ducked: bool,
    },
    /// Baby: play the talk chime at `level`, then report `talk_chime_done`. A later
    /// `set_talk_playback { enabled: false }` cancels it.
    PlayTalkChime {
        attempt: u32,
        level: TalkLevel,
    },
    /// Baby: open (`enabled`) or close the playback of the talk line of `attempt`. Opening is a
    /// lease: the media layer closes it by itself at `until_ms` (the core's clock), so a lost stop
    /// cannot leave the speaker on. Every other attempt's talk receiver stays disabled. Closing
    /// also cancels a running chime; `level`, `fade_in_ms` and `until_ms` then carry no meaning.
    SetTalkPlayback {
        attempt: u32,
        enabled: bool,
        level: TalkLevel,
        fade_in_ms: u64,
        until_ms: u64,
    },
    Emit {
        event: LinkEvent,
    },
}

impl LinkAction {
    /// A frame for relay mailbox `id`.
    pub(super) fn mailbox_send(id: MailboxId, frame: String) -> Self {
        LinkAction::MailboxSend { id, frame }
    }
}
