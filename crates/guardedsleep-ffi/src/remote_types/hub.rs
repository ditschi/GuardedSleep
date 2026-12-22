//! UniFFI declarations for the baby hub types (`multi-parent-pairings`, see the parent module).

use guardedsleep_core::hub::{
    HubAction, HubConfig, HubEvent, HubInput, HubLinkState, HubLinkStatus, HubStatus, Inviter,
    LinkId, LinkResume, LocalInviteEnd, ReleaseReason, TombstoneEnd,
};
use guardedsleep_core::link::{LinkAction, LinkConfig, LinkInput};
use guardedsleep_core::protocol::InviteText;

// ---- baby hub (`multi-parent-pairings`) -------------------------------------------------------

// A link id crosses the boundary as its `u8`.
// `remote`: the type lives in the core, which carries no binding attributes.
uniffi::custom_type!(LinkId, u8, {
    remote,
    lower: |id| id.0,
    try_lift: |v| Ok(LinkId(v)),
});

#[uniffi::remote(Record)]
pub struct HubConfig {
    pub links: Vec<LinkConfig>,
}

#[uniffi::remote(Enum)]
pub enum HubInput {
    Start {
        entropy: u64,
    },
    Stop,
    Tick,
    ReopenJoin,
    ResetAllParents,
    ForgetLink {
        link: LinkId,
    },
    OpenInvite {
        by: Inviter,
        config: LinkConfig,
        invite: InviteText,
    },
    RequestLocalInvite,
    AnswerLocalInvite {
        accept: Option<bool>,
    },
    LocalInviteAlive,
    SetManager {
        link: LinkId,
        manager: bool,
    },
    SetSavedName {
        link: LinkId,
        name: String,
    },
    AudioLevel {
        rms: f64,
    },
    Shared {
        input: LinkInput,
    },
    Link {
        link: LinkId,
        input: LinkInput,
    },
}

#[uniffi::remote(Enum)]
pub enum Inviter {
    Parent(LinkId),
    BabyUnit,
}

#[uniffi::remote(Enum)]
pub enum LocalInviteEnd {
    Added,
    Declined,
    Expired,
    Unanswered,
    Burned,
    Busy,
    Full,
    Unnamed,
    Unsupported,
    Cancelled,
}

#[uniffi::remote(Enum)]
pub enum HubAction {
    Link { link: LinkId, action: LinkAction },
    SetMic { link: LinkId, enabled: bool },
    Emit { event: HubEvent },
}

#[uniffi::remote(Enum)]
pub enum HubEvent {
    Status {
        status: HubStatus,
    },
    InviteNeeded {
        by: Inviter,
    },
    LocalInviteOffer {
        invite: InviteText,
        deadline_ms: u64,
    },
    LocalInviteJoined {
        device_name: String,
        check: String,
        deadline_ms: u64,
    },
    LocalInviteEnded {
        reason: LocalInviteEnd,
    },
    InviteOpened {
        link: LinkId,
    },
    InviteEnded {
        link: LinkId,
        added: bool,
    },
    LinkReleased {
        link: LinkId,
        reason: Option<ReleaseReason>,
    },
    LinkForgotten {
        link: LinkId,
    },
    ParentRemoved {
        link: LinkId,
    },
    TombstoneKept {
        link: LinkId,
        removed_at_s: u64,
    },
    TombstoneEnded {
        link: LinkId,
        reason: TombstoneEnd,
    },
    ForgetRefused {
        link: LinkId,
    },
    Resume {
        links: Vec<LinkResume>,
    },
}

#[uniffi::remote(Record)]
pub struct LinkResume {
    pub in_grace: bool,
    pub trusted_in_session: bool,
}

#[uniffi::remote(Enum)]
pub enum ReleaseReason {
    PlacesFull,
}

#[uniffi::remote(Enum)]
pub enum TombstoneEnd {
    Delivered,
    Expired,
    Dropped,
}

#[uniffi::remote(Enum)]
pub enum HubLinkState {
    Stopped,
    Waiting,
    Connected,
    Recovering,
    PeerStopped,
    Failed,
    Released,
    Allowed,
    PlacesFull,
    NeedsPairAgain,
}

#[uniffi::remote(Record)]
pub struct HubLinkStatus {
    pub link: LinkId,
    pub state: HubLinkState,
    pub manager: bool,
}

#[uniffi::remote(Record)]
pub struct HubStatus {
    pub connected: u8,
    pub total: u8,
    pub links: Vec<HubLinkStatus>,
}
