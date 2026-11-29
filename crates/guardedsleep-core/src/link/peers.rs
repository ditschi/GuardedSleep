//! The peer as the relay mailboxes show it: which room members speak for it, and whether a
//! confirmed session of it is reachable (`signaling-mailboxes`, "Session confirmation").

use super::inbound::Origin;
use super::state::Link;
use crate::mailbox::{Mailbox, MailboxId, MailboxState};
use crate::protocol::{Member, Role};

impl Link {
    /// The peer's confirmed session is current and reachable on the relay (for tests and
    /// diagnostics).
    pub fn peer_confirmed(&self) -> bool {
        self.peer_ready()
    }

    pub(super) fn other_role(&self) -> Role {
        match self.cfg.role {
            Role::Baby => Role::Parent,
            Role::Parent => Role::Baby,
        }
    }

    /// The room member of relay `id` that speaks for the peer: the one the confirmed session last
    /// spoke from there, otherwise the first member with the peer's role.
    pub(super) fn peer_member(&self, id: MailboxId) -> Option<&Member> {
        self.peer_member_of(self.mb.get(id)?)
    }

    pub(super) fn peer_member_of<'a>(&self, relay: &'a Mailbox) -> Option<&'a Member> {
        let other = self.other_role();
        let mut others = relay.members.iter().filter(|m| m.role == other);
        match relay.peer_client.as_deref() {
            Some(id) => relay
                .members
                .iter()
                .find(|m| m.role == other && m.client_id == id)
                .or_else(|| others.next()),
            None => others.next(),
        }
    }

    /// Attempts and requests need a peer that confirmed a session in this run and that is a room
    /// member right now on at least one relay.
    pub(super) fn peer_ready(&self) -> bool {
        self.mb.relays.iter().any(|m| self.relay_ready(m))
    }

    /// Some relay shows a member with the peer's role (not necessarily a confirmed session).
    pub(super) fn any_peer_present(&self) -> bool {
        self.mb.relays.iter().any(|m| m.peer_present())
    }

    /// Some relay lists a member with the peer's role right now.
    pub(super) fn peer_in_room(&self) -> bool {
        let other = self.other_role();
        self.mb
            .relays
            .iter()
            .any(|r| r.members.iter().any(|m| m.role == other))
    }

    /// Relay `m` is joined, a session of the peer is confirmed and the client id it last spoke
    /// from on this relay is still a member there.
    pub(super) fn relay_ready(&self, m: &Mailbox) -> bool {
        if m.state != MailboxState::Joined || self.env.sess.peer_session().is_none() {
            return false;
        }
        let other = self.other_role();
        m.peer_client.as_deref().is_some_and(|id| {
            m.members
                .iter()
                .any(|x| x.role == other && x.client_id == id)
        })
    }

    /// The relay carried a duplicate of an authenticated envelope from a member: when the session
    /// is confirmed, the relay has no route yet and the member has the peer's role there, that
    /// member is the route (the same trust `peer_member` already places in it).
    pub(super) fn learn_peer_route(&mut self, origin: &Origin) {
        if self.env.sess.peer_session().is_none() {
            return;
        }
        let other = self.other_role();
        let Some(m) = self.mb.get_mut(origin.relay) else {
            return;
        };
        if m.peer_client.is_some() {
            return;
        }
        let is_member = m
            .members
            .iter()
            .any(|x| x.role == other && x.client_id == origin.client);
        if is_member {
            m.peer_client = Some(origin.client.to_owned());
        }
    }

    /// A session of the peer ended or was replaced: where it was heard says nothing about the next.
    pub(super) fn forget_peer_routes(&mut self) {
        for m in &mut self.mb.relays {
            m.peer_client = None;
        }
    }
}
