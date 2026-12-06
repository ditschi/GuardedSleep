//! `BabyHub`: the sans-IO owner of every baby `Link` of a baby unit with up to two parent pairings
//! (`multi-parent-pairings`, design section 2). Platforms feed [`HubInput`]s and execute the
//! [`HubAction`]s; they never start, stop or prioritise links themselves. Mailbox ids and attempt
//! handles are link-local, so every [`LinkAction`] comes tagged with the [`LinkId`] it belongs to,
//! and so does every input that carries such an id.
//!
//! Slice a: one link per pairing, hub-wide inputs (start, stop, tick, the shared microphone level,
//! phone settings) reach every link, the microphone is opened per link, and the noise events of
//! all links carry one id (the links run the same gate on the same samples and share one start
//! entropy, so one event has one id on every link). Release, grace, join window and the claim
//! follow in later slices.

// Hub logic runs on peer-driven state: return values instead of panicking (AGENTS.md section 5.3).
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

use crate::link::{Link, LinkAction, LinkConfig, LinkInput, LinkState, LinkStatus};
use crate::protocol::Role;
use crate::session::ConfigError;
use crate::talk::TalkArbiter;

/// The hub's cap of parent links open at a time (design section 2).
pub const MAX_PARENT_LINKS: usize = 2;

/// A hub-local link id: the position of the pairing in [`HubConfig::links`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct LinkId(pub u8);

/// One baby [`LinkConfig`] per saved parent pairing (1 to 2, distinct PSKs, each with its own
/// seed).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct HubConfig {
    pub links: Vec<LinkConfig>,
}

// `LinkConfig` redacts its secrets in `Debug`; the hub config adds nothing.
impl std::fmt::Debug for HubConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HubConfig")
            .field("links", &self.links)
            .finish()
    }
}

/// The hub's inputs. Link-local ids (mailbox, attempt) only travel inside [`HubInput::Link`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum HubInput {
    /// Starts monitoring: every link starts.
    Start {
        entropy: u64,
    },
    /// Stops monitoring on purpose: every link announces it and closes.
    Stop,
    Tick,
    /// The shared microphone's level; every link's gate sees the same samples.
    AudioLevel {
        rms: f64,
    },
    /// A hub-wide input that every link takes (wall clock, network, phone status, gate
    /// settings, ...).
    Shared {
        input: LinkInput,
    },
    /// An input of one parent link: mailbox events, attempt events, the parent's data.
    Link {
        link: LinkId,
        input: LinkInput,
    },
}

impl HubInput {
    /// The hub input for a link input of `link`'s platform: hub-wide inputs become their hub
    /// form, the rest stays with the link. For a host that drives a hub through per-link input
    /// streams.
    pub fn from_link(link: LinkId, input: LinkInput) -> Self {
        match input {
            LinkInput::Start { entropy } => Self::Start { entropy },
            LinkInput::Stop => Self::Stop,
            LinkInput::Tick => Self::Tick,
            LinkInput::AudioLevel { rms } => Self::AudioLevel { rms },
            other if is_hub_wide(&other) => Self::Shared { input: other },
            other => Self::Link { link, input: other },
        }
    }
}

/// The inputs about the phone, not about one parent link.
fn is_hub_wide(input: &LinkInput) -> bool {
    matches!(
        input,
        LinkInput::WallClock { .. }
            | LinkInput::NetworkAvailable
            | LinkInput::DeviceStatus { .. }
            | LinkInput::SetNoiseGate { .. }
            | LinkInput::SetMicrophoneAllowed { .. }
            | LinkInput::AmbientFrames { .. }
    )
}

/// The hub's actions: the link actions with their link, the microphone per link, hub events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum HubAction {
    /// An action of one parent link. Mailbox ids and attempt handles are local to that link.
    Link {
        link: LinkId,
        action: LinkAction,
    },
    /// Open or close the audio of one link (replaces `set_mic_enabled`). One microphone serves
    /// every link; the platform keeps it open while any link is enabled.
    SetMic {
        link: LinkId,
        enabled: bool,
    },
    Emit {
        event: HubEvent,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum HubEvent {
    /// How many parent devices are connected and the state of each link, on change.
    Status { status: HubStatus },
}

/// The state of one parent link as the baby unit shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum HubLinkState {
    /// The hub is not monitoring.
    Stopped,
    /// Waiting for a parent that has not connected yet in this run.
    Waiting,
    Connected,
    /// A parent that was connected is down; the link keeps retrying.
    Recovering,
    /// The parent stopped monitoring on purpose; the link waits for a new session.
    PeerStopped,
    /// The link needs the user (its sticky failure).
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct HubLinkStatus {
    pub link: LinkId,
    pub state: HubLinkState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct HubStatus {
    /// Parent devices connected right now.
    pub connected: u8,
    /// Saved parent pairings of this hub.
    pub total: u8,
    pub links: Vec<HubLinkStatus>,
}

/// One or two links, all of them baby links.
fn is_valid_hub_shape(cfg: &HubConfig) -> bool {
    let n = cfg.links.len();
    n != 0 && n <= MAX_PARENT_LINKS && cfg.links.iter().all(|l| l.role == Role::Baby)
}

pub struct BabyHub {
    links: Vec<Link>,
    /// The one talk arbitration of the hub (one talker, cooldown, budget, noise pause), lent to
    /// the link that is driven.
    talk: TalkArbiter,
    running: bool,
    last_status: Option<HubStatus>,
}

impl BabyHub {
    /// One or two distinct baby pairings. The pairing store refuses a third parent pairing before
    /// monitoring, so a start never fails on the number of links.
    pub fn new(cfg: HubConfig) -> Result<Self, ConfigError> {
        if !is_valid_hub_shape(&cfg) {
            return Err(ConfigError::InvalidHub);
        }
        let mut links: Vec<Link> = Vec::with_capacity(cfg.links.len());
        for lc in cfg.links {
            let mut link = Link::new(lc)?;
            // Two links with one room would be one pairing twice.
            if links.iter().any(|l| l.room_id() == link.room_id()) {
                return Err(ConfigError::InvalidHub);
            }
            link.join_hub(0);
            links.push(link);
        }
        Ok(Self {
            links,
            talk: TalkArbiter::default(),
            running: false,
            last_status: None,
        })
    }

    /// Whether monitoring is on (between `start` and `stop`).
    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn link_count(&self) -> usize {
        self.links.len()
    }

    /// The PSK-derived room id of one link.
    pub fn room_id(&self, link: LinkId) -> Option<&str> {
        self.links.get(usize::from(link.0)).map(Link::room_id)
    }

    /// The status of one link's own state machine.
    pub fn link_status(&self, link: LinkId) -> Option<&LinkStatus> {
        self.links.get(usize::from(link.0)).and_then(Link::status)
    }

    pub fn status(&self) -> Option<&HubStatus> {
        self.last_status.as_ref()
    }

    pub fn handle(&mut self, now_ms: u64, input: HubInput) -> Vec<HubAction> {
        let mut out = Vec::new();
        match input {
            HubInput::Start { entropy } => {
                if !self.running {
                    self.running = true;
                    self.start_links(now_ms, entropy, &mut out);
                }
            }
            HubInput::Stop => {
                if self.running {
                    self.drive_all(now_ms, &LinkInput::Stop, &mut out);
                    self.running = false;
                }
            }
            HubInput::Tick => self.drive_all(now_ms, &LinkInput::Tick, &mut out),
            HubInput::AudioLevel { rms } => {
                self.drive_all(now_ms, &LinkInput::AudioLevel { rms }, &mut out);
            }
            HubInput::Shared { input } => self.drive_all(now_ms, &input, &mut out),
            HubInput::Link { link, input } => self.drive(link, now_ms, input, &mut out),
        }
        self.emit_status(&mut out);
        out
    }

    /// One nonce per run for every link (the shared id of a noise event) and a seed of its own
    /// per link, so that no two links draw the same random bytes.
    fn start_links(&mut self, now: u64, entropy: u64, out: &mut Vec<HubAction>) {
        let nonce = u32::try_from((entropy ^ (entropy >> 32)) & 0xFFFF_FFFF).unwrap_or(0);
        for i in 0..self.links.len() {
            let Ok(n) = u8::try_from(i) else { continue };
            if let Some(link) = self.links.get_mut(i) {
                link.join_hub(nonce);
            }
            let seed = entropy ^ u64::from(n).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            self.drive(LinkId(n), now, LinkInput::Start { entropy: seed }, out);
        }
    }

    fn drive_all(&mut self, now: u64, input: &LinkInput, out: &mut Vec<HubAction>) {
        for i in 0..self.links.len() {
            if let Ok(i) = u8::try_from(i) {
                self.drive(LinkId(i), now, input.clone(), out);
            }
        }
    }

    fn drive(&mut self, id: LinkId, now: u64, input: LinkInput, out: &mut Vec<HubAction>) {
        let Some(link) = self.links.get_mut(usize::from(id.0)) else {
            return;
        };
        link.swap_talk_arbiter(&mut self.talk, id.0);
        let actions = link.handle(now, input);
        link.swap_talk_arbiter(&mut self.talk, id.0);
        for action in actions {
            out.push(match action {
                LinkAction::SetMicEnabled { enabled } => HubAction::SetMic { link: id, enabled },
                action => HubAction::Link { link: id, action },
            });
        }
    }

    /// Tells the platform when the number of connected parents or a link's state changed.
    fn emit_status(&mut self, out: &mut Vec<HubAction>) {
        let links: Vec<HubLinkStatus> = self
            .links
            .iter()
            .enumerate()
            .map(|(i, l)| HubLinkStatus {
                link: LinkId(u8::try_from(i).unwrap_or(u8::MAX)),
                state: link_state(l),
            })
            .collect();
        let connected = links
            .iter()
            .filter(|l| l.state == HubLinkState::Connected)
            .count();
        let status = HubStatus {
            connected: u8::try_from(connected).unwrap_or(u8::MAX),
            total: u8::try_from(links.len()).unwrap_or(u8::MAX),
            links,
        };
        if self.last_status.as_ref() != Some(&status) {
            self.last_status = Some(status.clone());
            out.push(HubAction::Emit {
                event: HubEvent::Status { status },
            });
        }
    }
}

fn link_state(link: &Link) -> HubLinkState {
    match link.status().map(|s| s.state) {
        None | Some(LinkState::Stopped) => HubLinkState::Stopped,
        Some(LinkState::Connecting) => HubLinkState::Waiting,
        Some(LinkState::Connected) => HubLinkState::Connected,
        Some(LinkState::Reconnecting) => HubLinkState::Recovering,
        Some(LinkState::PeerStopped) => HubLinkState::PeerStopped,
        Some(LinkState::FailedNeedsUser) => HubLinkState::Failed,
    }
}
