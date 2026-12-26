//! The mailbox set of a `Link` (`alpha-connection-model`, design section 1): the rendezvous
//! channels through which a pairing exchanges signaling. The core decides which mailbox is open
//! and speaks each kind's wire protocol; the platform only owns one socket per mailbox id, opens
//! it when the core emits `open_mailbox`, closes it on `close_mailbox`, and feeds
//! `mailbox_opened`, `mailbox_closed` and `mailbox_frame` back. A platform never reconnects, fails
//! over or retries a mailbox on its own.
//!
//! The set holds one mailbox per entry of the pairing (JSON text frames of the relay protocol;
//! the mailbox id is its position), plus the baby's own LAN listener when the platform offers a
//! path into it ([`ListenerRole`]). Entries are never removed, so an id stays valid.

use serde::{Deserialize, Serialize};

use crate::invite::InviteMailbox;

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

/// Whether a mailbox is the baby's own LAN listener. The listener is always reachable, so it
/// carries the peer like any mailbox but proves nothing about signaling or the recovery path
/// (`offline-lan`, "The Android baby unit waits on its own listener").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ListenerRole {
    /// A mailbox of the pairing.
    None,
    /// The listener's address now.
    Current,
    /// An address the listener had: never opened, and reused for the next address.
    Former,
}

/// One relay-protocol mailbox with the state its protocol needs: transport state, backoff, room
/// membership on this relay and what the core learned from the peer on it.
#[derive(Debug)]
pub(crate) struct Mailbox {
    pub id: MailboxId,
    pub kind: MailboxKind,
    pub listener: ListenerRole,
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
    /// Peer ids answered with `here` and when (bounded by the `members` cap per window).
    pub announced: Vec<(String, u64)>,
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
    /// When the platform last opened this candidate (`None`: never tried; tried ones rotate).
    pub tried_at: Option<u64>,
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
            listener: ListenerRole::None,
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
            announced: Vec::new(),
            peer_client: None,
            here_sent: 0,
            here_next_at: 0,
            unsupported: false,
            admit_sent: false,
            candidate: false,
            tried_at: None,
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
    /// First sight of recently reported candidate URLs, oldest first, for the eviction order.
    seen: Vec<(String, u64)>,
}

/// Admission tries against unconfirmed LAN candidates per [`LAN_TRY_WINDOW_MS`] (`offline-lan`,
/// "Recovery after a LAN address change": discovery must not turn into a scan).
const LAN_TRIES_PER_WINDOW: usize = 4;
const LAN_TRY_WINDOW_MS: u64 = 60_000;
/// Unconfirmed LAN candidates held at once; a closed one makes room for a newer address.
const MAX_LAN_CANDIDATES: usize = 4;
/// Candidate URLs remembered with their first sight.
const MAX_SEEN: usize = 64;

/// The port of a mailbox's `ws://host:port` URL.
fn port_of(m: &Mailbox) -> Option<u16> {
    m.url.rsplit_once(':')?.1.parse().ok()
}

/// An address the platform's service discovery reported at `at`.
pub(crate) struct Sighting<'a> {
    pub url: &'a str,
    pub at: u64,
}

/// A candidate address reported just now: on the stored port, and when it was first seen.
#[derive(Clone, Copy)]
struct Newcomer {
    on_stored: bool,
    seen: u64,
}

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
            seen: Vec::new(),
        }
    }

    /// The port of the first pairing entry that is a LAN address: where the baby listened last.
    fn stored_port(&self) -> Option<u16> {
        self.relays
            .iter()
            .find(|m| m.kind == MailboxKind::Lan && !m.candidate)
            .and_then(port_of)
    }

    fn on_stored_port(&self, m: &Mailbox) -> bool {
        self.stored_port().is_some() && port_of(m) == self.stored_port()
    }

    fn first_seen(&self, m: &Mailbox) -> Option<u64> {
        self.seen.iter().find(|(u, _)| *u == m.url).map(|(_, t)| *t)
    }

    /// Notes the first sight of `url` at `now` and returns it.
    fn note_seen(&mut self, s: &Sighting) -> u64 {
        let known = self.seen.iter().find(|(u, _)| u == s.url);
        if let Some((_, t)) = known {
            return *t;
        }
        if self.seen.len() >= MAX_SEEN {
            self.seen.remove(0);
        }
        self.seen.push((s.url.to_owned(), s.at));
        s.at
    }

    /// The closed candidate a newcomer of rank `stored` first seen at `seen` may replace: never a
    /// higher rank (a flood on other ports cannot push out a stored-port address), never one first
    /// seen at the same time or later (a flood cannot churn itself), tried ones before untried ones.
    fn victim(&self, newcomer: Newcomer) -> Option<MailboxId> {
        self.relays
            .iter()
            .filter(|m| m.candidate && m.state == MailboxState::Closed)
            .filter(|m| newcomer.on_stored || !self.on_stored_port(m))
            .filter(|m| self.first_seen(m).unwrap_or(0) < newcomer.seen)
            .min_by_key(|m| {
                (
                    self.on_stored_port(m),
                    m.tried_at.is_none(),
                    self.first_seen(m),
                )
            })
            .map(|m| m.id)
    }

    /// Adds an unconfirmed LAN candidate at `url`, seen at `now`. A known address is the same
    /// mailbox (`None`). Addresses on the pairing's stored port come first and hold at most
    /// `MAX_LAN_CANDIDATES - 1` slots, so another port stays reachable. With the slots taken, a
    /// newcomer first seen later than a closed candidate may take its id (see `victim`); otherwise
    /// the address is dropped and discovery reports it again.
    pub fn add_candidate(&mut self, sighting: &Sighting) -> Option<MailboxId> {
        let url = sighting.url;
        if self.relays.iter().any(|m| m.url == url) {
            return None;
        }
        let fresh = Mailbox::new(0, MailboxKind::Lan, url.to_owned());
        let newcomer = Newcomer {
            on_stored: self.on_stored_port(&fresh),
            seen: self.note_seen(sighting),
        };
        let held = self.relays.iter().filter(|m| m.candidate).count();
        let stored_held = self
            .relays
            .iter()
            .filter(|m| m.candidate && self.on_stored_port(m))
            .count();
        let room = held < MAX_LAN_CANDIDATES
            && !(newcomer.on_stored && stored_held >= MAX_LAN_CANDIDATES - 1);
        let id = if room {
            u32::try_from(self.relays.len()).ok()?
        } else {
            self.victim(newcomer)?
        };
        let mut m = Mailbox::new(id, MailboxKind::Lan, url.to_owned());
        m.candidate = true;
        match self.relays.get_mut(id as usize) {
            Some(slot) => *slot = m,
            None => self.relays.push(m),
        }
        Some(id)
    }

    /// The closed, due candidate to try next: untried before tried, the stored port first, then
    /// the least recently tried, so a flood of addresses cannot starve the others.
    fn next_candidate(&self, now: u64) -> Option<MailboxId> {
        self.relays
            .iter()
            .filter(|m| m.candidate && m.state == MailboxState::Closed && m.next_open_at <= now)
            .min_by_key(|m| (m.tried_at, !self.on_stored_port(m), m.id))
            .map(|m| m.id)
    }

    /// Takes one try of the candidate budget at `now` for candidate `id`, if it is the one to try
    /// next and a try is left.
    pub fn take_candidate_try(&mut self, id: MailboxId, now: u64) -> bool {
        if self.next_candidate(now) != Some(id) {
            return false;
        }
        self.lan_tries
            .retain(|t| now.saturating_sub(*t) < LAN_TRY_WINDOW_MS);
        if self.lan_tries.len() >= LAN_TRIES_PER_WINDOW {
            return false;
        }
        self.lan_tries.push(now);
        if let Some(m) = self.get_mut(id) {
            m.tried_at = Some(now);
        }
        true
    }

    /// The mailboxes of the pairing's signaling: all but the baby's own listener. Only these say
    /// whether a server or a recovery path works.
    pub fn servers(&self) -> impl Iterator<Item = &Mailbox> {
        self.relays
            .iter()
            .filter(|m| m.listener == ListenerRole::None)
    }

    /// The mailbox of the listener's address now.
    pub fn current_listener(&self) -> Option<&Mailbox> {
        self.relays
            .iter()
            .find(|m| m.listener == ListenerRole::Current)
    }

    /// The slot [`Self::set_listener`] takes for `entry`: the mailbox of its address, otherwise one
    /// the listener left. `None`: a new one.
    pub fn listener_slot(&self, entry: &InviteMailbox) -> Option<MailboxId> {
        let same = self.relays.iter().find(|m| m.url == entry.url);
        same.or_else(|| {
            self.relays
                .iter()
                .find(|m| m.listener == ListenerRole::Former)
        })
        .map(|m| m.id)
    }

    /// Makes `entry` the one mailbox of the listener, with a fresh state, in `slot`, the
    /// [`Self::listener_slot`] of `entry`. The caller first leaves the current listener, so that a
    /// former one never stays current, and closes the sockets of both.
    pub fn set_listener(&mut self, slot: Option<MailboxId>, entry: &InviteMailbox) {
        let id = slot.unwrap_or_else(|| u32::try_from(self.relays.len()).unwrap_or(u32::MAX));
        let mut own = Mailbox::new(id, MailboxKind::Lan, entry.url.clone());
        own.listener = ListenerRole::Current;
        match self.relays.get_mut(id as usize) {
            Some(slot) => *slot = own,
            None => self.relays.push(own),
        }
    }

    /// The listener is gone from its address.
    pub fn leave_listener(&mut self) {
        for m in &mut self.relays {
            if m.listener == ListenerRole::Current {
                m.listener = ListenerRole::Former;
            }
        }
    }

    /// A joined mailbox that is no unconfirmed candidate: the pairing has a proven path.
    pub fn any_proven_joined(&self) -> bool {
        self.relays.iter().any(|m| m.is_joined() && !m.candidate)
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

    /// Reports `n` addresses on `port`, all first seen at `at`.
    fn fill(s: &mut MailboxSet, (n, port): (u32, u16), at: u64) {
        for i in 0..n {
            let url = format!("ws://10.0.2.{i}:{port}");
            s.add_candidate(&Sighting { url: &url, at });
        }
    }

    fn add(s: &mut MailboxSet) -> impl FnMut(&str, u64) -> Option<MailboxId> + '_ {
        move |url, at| s.add_candidate(&Sighting { url, at })
    }

    fn lan_set() -> MailboxSet {
        MailboxSet::new(&[(MailboxKind::Lan, "ws://10.0.0.1:8787".into())])
    }

    #[test]
    fn a_flood_on_other_ports_never_evicts_a_stored_port_candidate() {
        let mut s = lan_set();
        assert!(add(&mut s)("ws://10.0.0.9:8787", 1).is_some());
        for at in 10..50 {
            add(&mut s)(&format!("ws://10.0.1.{at}:9000"), at);
        }
        assert!(s.relays.iter().any(|m| m.url == "ws://10.0.0.9:8787"));
    }

    #[test]
    fn stored_port_candidates_leave_a_slot_for_another_port() {
        let mut s = lan_set();
        fill(&mut s, (5, 8787), 1);
        assert!(add(&mut s)("ws://10.0.3.1:9999", 2).is_some());
    }

    #[test]
    fn a_newcomer_seen_later_replaces_a_closed_candidate_but_not_a_peer_of_its_own_sight() {
        let mut s = lan_set();
        fill(&mut s, (4, 9000), 1);
        assert!(add(&mut s)("ws://10.0.2.9:9000", 1).is_none());
        assert!(add(&mut s)("ws://10.0.2.8:8787", 2).is_some());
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
