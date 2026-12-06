//! The mailbox set of a `Link` (`alpha-connection-model`, design section 1): the rendezvous
//! channels through which a pairing exchanges signaling. The core decides which mailbox is open
//! and speaks each kind's wire protocol; the platform only owns one socket per mailbox id, opens
//! it when the core emits `open_mailbox`, closes it on `close_mailbox`, and feeds
//! `mailbox_opened`, `mailbox_closed` and `mailbox_frame` back. A platform never reconnects, fails
//! over or retries a mailbox on its own.
//!
//! The set holds one mailbox per `relay` entry of the pairing (JSON text frames of the relay
//! protocol; the mailbox id is its position). The LAN listener joins with `add-offline-lan`.

use serde::{Deserialize, Serialize};

use crate::ice::{RelayHost, RelayIce};
use crate::protocol::Member;

/// Identifies one mailbox of the set for the lifetime of a `Link`. A mailbox keeps its id across
/// closing and reopening; the platform's socket for it does not (late events of a closed socket
/// are the platform's to discard).
pub type MailboxId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum MailboxKind {
    /// Our signaling relay (`signaling-relay`): `hello`/`welcome`/`members`/`peer`/`signal`.
    Relay,
    /// A LAN mailbox (`l:` in an invite); the listener joins with `add-offline-lan`.
    Lan,
}

/// Transport state of one mailbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MailboxState {
    Closed,
    Opening,
    /// Socket open, `hello` sent, no `welcome` yet.
    Open,
    Joined,
}

/// One relay-protocol mailbox with the state its protocol needs: transport state, backoff, room
/// membership on this relay and what the core learned from the peer on it.
#[derive(Debug)]
pub(crate) struct Mailbox {
    pub id: MailboxId,
    pub kind: MailboxKind,
    /// The address the platform opens for this mailbox (one `r:` or `l:` entry of the pairing).
    pub url: String,
    pub state: MailboxState,
    pub changed_at: u64,
    pub failures: u32,
    pub next_open_at: u64,
    pub last_rx: u64,
    pub last_ping: u64,
    pub client_id: Option<String>,
    pub members: Vec<Member>,
    /// Relay client ids of the members that carry the peer's role, as of the last `members`.
    pub known_peers: Vec<String>,
    /// The client id the peer's confirmed session last spoke from on this relay. A confirmed
    /// session counts as reachable here only while a member with this id exists.
    pub peer_client: Option<String>,
    /// Unsolicited `here`s sent since a peer member appeared on this relay, and the next repeat.
    pub here_sent: u32,
    pub here_next_at: u64,
    /// A LAN mailbox answered its `challenge` with `admit` on this connection.
    pub admit_sent: bool,
    /// A LAN address the platform's service discovery reported and no admission has confirmed
    /// yet: it opens only inside the retry budget and only while no mailbox works.
    pub candidate: bool,
    /// This relay answered `hello` with `UNSUPPORTED_PROTOCOL` (cleared by a `welcome`).
    pub unsupported: bool,
    /// Lower-case host of a relay mailbox's URL: the only host its ICE servers may name.
    pub host: Option<RelayHost>,
    /// The ICE servers this relay supplied (design section 7); survive a reconnect.
    pub ice: RelayIce,
}

impl Mailbox {
    fn new(id: MailboxId, kind: MailboxKind, url: String) -> Self {
        Self {
            id,
            kind,
            host: if kind == MailboxKind::Relay {
                RelayHost::of_mailbox(&url)
            } else {
                None
            },
            ice: RelayIce::default(),
            url,
            state: MailboxState::Closed,
            changed_at: 0,
            failures: 0,
            next_open_at: 0,
            last_rx: 0,
            last_ping: 0,
            client_id: None,
            members: Vec::new(),
            known_peers: Vec::new(),
            peer_client: None,
            here_sent: 0,
            here_next_at: 0,
            unsupported: false,
            admit_sent: false,
            candidate: false,
        }
    }

    pub fn is_joined(&self) -> bool {
        self.state == MailboxState::Joined
    }

    /// A discovered LAN address that has just admitted us.
    pub fn is_admitted_lan_candidate(&self) -> bool {
        self.candidate && self.kind == MailboxKind::Lan && self.is_joined()
    }

    pub fn peer_present(&self) -> bool {
        !self.known_peers.is_empty()
    }
}

/// The set: one mailbox per `relay` or `lan` entry of the pairing (a LAN signaling server speaks
/// the relay protocol too), with ids 0, 1, ... in the order of the entries. The LAN listener of
/// `add-offline-lan` joins later.
#[derive(Debug)]
pub(crate) struct MailboxSet {
    pub relays: Vec<Mailbox>,
    lan_tries: Vec<u64>,
}

/// Admission tries against unconfirmed LAN candidates per [`LAN_TRY_WINDOW_MS`] (`offline-lan`,
/// "Recovery after a LAN address change": discovery must not turn into a scan).
const LAN_TRIES_PER_WINDOW: usize = 4;
const LAN_TRY_WINDOW_MS: u64 = 60_000;
/// Unconfirmed LAN candidates held at once; a closed one makes room for a newer address.
const MAX_LAN_CANDIDATES: usize = 4;

impl MailboxSet {
    /// `entries` are the validated `(kind, url)` pairs; duplicates by URL are dropped.
    pub fn new(entries: &[(MailboxKind, String)]) -> Self {
        let mut relays: Vec<Mailbox> = Vec::new();
        for (kind, url) in entries {
            if relays.iter().any(|m| m.url == *url) {
                continue;
            }
            let id = u32::try_from(relays.len()).unwrap_or(u32::MAX);
            relays.push(Mailbox::new(id, *kind, url.clone()));
        }
        Self {
            relays,
            lan_tries: Vec::new(),
        }
    }

    /// Adds an unconfirmed LAN candidate at `url`. A known address is the same mailbox (`None`).
    /// With the candidate slots taken, a closed candidate gives its id (and nothing else) to the
    /// new address; if none is closed the address is dropped, discovery reports it again.
    pub fn add_candidate(&mut self, url: &str) -> Option<MailboxId> {
        if self.relays.iter().any(|m| m.url == url) {
            return None;
        }
        let held = self.relays.iter().filter(|m| m.candidate).count();
        let id = if held < MAX_LAN_CANDIDATES {
            u32::try_from(self.relays.len()).ok()?
        } else {
            self.relays
                .iter()
                .find(|m| m.candidate && m.state == MailboxState::Closed)?
                .id
        };
        let mut m = Mailbox::new(id, MailboxKind::Lan, url.to_owned());
        m.candidate = true;
        match self.relays.get_mut(id as usize) {
            Some(slot) => *slot = m,
            None => self.relays.push(m),
        }
        Some(id)
    }

    /// Takes one try of the candidate budget at `now`, if one is left.
    pub fn take_lan_try(&mut self, now: u64) -> bool {
        self.lan_tries
            .retain(|t| now.saturating_sub(*t) < LAN_TRY_WINDOW_MS);
        if self.lan_tries.len() >= LAN_TRIES_PER_WINDOW {
            return false;
        }
        self.lan_tries.push(now);
        true
    }

    /// Some mailbox is joined: the pairing has a working path.
    pub fn any_joined(&self) -> bool {
        self.relays.iter().any(Mailbox::is_joined)
    }

    pub fn get(&self, id: MailboxId) -> Option<&Mailbox> {
        self.relays.get(id as usize)
    }

    pub fn get_mut(&mut self, id: MailboxId) -> Option<&mut Mailbox> {
        self.relays.get_mut(id as usize)
    }

    /// No mailbox holds a socket (also true for an empty set).
    pub fn all_closed(&self) -> bool {
        self.relays.iter().all(|m| m.state == MailboxState::Closed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set() -> MailboxSet {
        MailboxSet::new(&[
            (MailboxKind::Relay, "wss://a.test".into()),
            (MailboxKind::Lan, "ws://10.0.0.1:1".into()),
            (MailboxKind::Relay, "wss://a.test".into()),
        ])
    }

    #[test]
    fn ids_are_positions_and_duplicates_collapse() {
        let s = set();
        assert_eq!(s.relays.len(), 2);
        assert_eq!(s.get(1).map(|m| m.url.as_str()), Some("ws://10.0.0.1:1"));
        assert!(s.get(2).is_none());
    }

    #[test]
    fn get_mut_addresses_by_id() {
        let mut s = set();
        s.get_mut(1).unwrap().state = MailboxState::Open;
        assert_eq!(s.relays[1].state, MailboxState::Open);
        assert!(s.get_mut(9).is_none());
    }

    #[test]
    fn all_closed_follows_the_states() {
        let mut s = set();
        assert!(s.all_closed());
        s.get_mut(0).unwrap().state = MailboxState::Opening;
        assert!(!s.all_closed());
        assert!(MailboxSet::new(&[]).all_closed());
    }
}
