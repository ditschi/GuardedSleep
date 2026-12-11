//! The sealed `here`: how the link announces itself to a room member and answers the sealed
//! handshake of a peer session that wants to be confirmed (`envelope`, "Sessions and freshness").

use super::LinkAction;
use super::constants::{ANNOUNCE_DEDUP_MS, HERE_BACKOFF_MS, HERE_LONG_MS, HERE_MESSAGE};
use super::state::Link;
use crate::envelope::{
    CHALLENGE_LEN, CHALLENGE_VALID_MS, MessageClass, Outbound, Reply, SealError, Sealed, SessionId,
};
use crate::mailbox::{Mailbox, MailboxId, MailboxState};

impl Link {
    /// The `here` message: a tag plus our wall clock when we know it.
    pub(super) fn here_message(&self) -> Vec<u8> {
        match self.wall_now() {
            Some(t) => format!(r#"{{"type":"here","t":{t}}}"#).into_bytes(),
            None => HERE_MESSAGE.as_bytes().to_vec(),
        }
    }

    /// An unsolicited presence message to the member `to` of relay `id`; schedules the next
    /// repeat.
    pub(super) fn send_here(&mut self, id: MailboxId, to: &str, out: &mut Vec<LinkAction>) {
        let joined = self
            .mb
            .get(id)
            .is_some_and(|m| m.state == MailboxState::Joined);
        if !joined {
            return;
        }
        let here = self.here_message();
        let sealed = match self.csprng.as_mut() {
            Some(rng) => self.env.sess.seal(
                &self.env.key,
                rng,
                &Outbound::new(MessageClass::Here, SessionId::NONE, &here),
            ),
            None => Err(SealError::Crypto),
        };
        if let Ok(sealed) = sealed {
            out.push(self.envelope_action(id, to, &sealed));
        }
        let now = self.now;
        if let Some(m) = self.mb.get_mut(id) {
            m.here_sent = m.here_sent.saturating_add(1);
            m.here_next_at = now.saturating_add(here_wait(m.here_sent));
        }
    }

    /// The `here` that answers a candidate or echoes a challenge (`Opened::reply`), to the member
    /// `to` of relay `id`.
    pub(super) fn send_reply(
        &mut self,
        id: MailboxId,
        to: &str,
        reply: &Reply,
        out: &mut Vec<LinkAction>,
    ) {
        if self.mb.get(id).is_none() {
            return;
        }
        self.reply_with(
            reply,
            |link, sealed| vec![link.envelope_action(id, to, sealed)],
            out,
        );
    }

    /// The answer to an envelope that came in over one relay goes out over every relay where the
    /// peer is a member: the relay it came over may be gone by the time the peer needs it, and the
    /// copies carry one envelope id, so the peer processes the first.
    pub(super) fn send_reply_everywhere(&mut self, reply: &Reply, out: &mut Vec<LinkAction>) {
        self.reply_with(reply, |link, sealed| link.envelope_actions(sealed), out);
    }

    fn reply_with(
        &mut self,
        reply: &Reply,
        route: impl FnOnce(&Self, &Sealed) -> Vec<LinkAction>,
        out: &mut Vec<LinkAction>,
    ) {
        let now = self.now;
        let here = self.here_message();
        let Some(rng) = self.csprng.as_mut() else {
            return;
        };
        if let Ok(sealed) = self.env.sess.seal_reply(&self.env.key, rng, reply, &here) {
            out.extend(route(self, &sealed));
        }
        // A reply with a challenge of ours waits for the peer's echo; remember it for a repeat.
        if reply.challenge != [0; CHALLENGE_LEN] {
            // A repeat keeps the first issue time: the challenge's 60 s do not restart.
            let issued = match self.env.pending_reply {
                Some((old, at)) if old.challenge == reply.challenge => at,
                _ => now,
            };
            self.env.pending_reply = Some((*reply, issued));
        }
    }

    /// Repeats `here` to a room member that has not confirmed a session (backoff 5, 15, 60 s, then
    /// every 5 minutes). On our relay this only covers a lost message; the relay is reliable.
    pub(super) fn here_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        for id in self.relay_ids() {
            let Some(m) = self.mb.get(id) else {
                continue;
            };
            if !self.here_is_due(m) {
                continue;
            }
            for client in m.known_peers.clone() {
                self.announce(id, &client, out);
            }
        }
    }

    /// Relay `m` lists peer members, none of which confirmed a session, and the next repeat of
    /// `here` is due.
    fn here_is_due(&self, m: &Mailbox) -> bool {
        if m.state != MailboxState::Joined || m.known_peers.is_empty() {
            return false;
        }
        if self.relay_ready(m) {
            return false;
        }
        self.now >= m.here_next_at
    }

    /// A presence message for the room member `to`, plus a repeat of the challenge we still wait
    /// on: halfway through the confirmation handshake a plain `here` would not move a peer that
    /// already confirmed us (the repeat makes it echo again), and a peer that restarted needs the
    /// plain one because it does not know our earlier reply.
    pub(super) fn announce(&mut self, id: MailboxId, to: &str, out: &mut Vec<LinkAction>) {
        let now = self.now;
        self.send_here(id, to, out);
        let pending = match self.env.pending_reply {
            Some((reply, at)) if now.saturating_sub(at) <= CHALLENGE_VALID_MS => Some(reply),
            _ => {
                self.env.pending_reply = None;
                None
            }
        };
        if let Some(reply) = pending {
            self.send_reply(id, to, &reply, out);
        }
    }
}

/// The wait after the `sent`th unsolicited `here` of a relay.
fn here_wait(sent: u32) -> u64 {
    HERE_BACKOFF_MS
        .get(sent.saturating_sub(1) as usize)
        .copied()
        .unwrap_or(HERE_LONG_MS)
}

/// The peer ids of `others` to answer with `here`: new to this relay and not answered within
/// [`ANNOUNCE_DEDUP_MS`]. They are noted; `others` holds at most `MAX_MEMBERS` ids, so the memo
/// stays that small.
pub(super) fn take_fresh_peers(m: &mut Mailbox, others: &[String], now: u64) -> Vec<String> {
    m.announced
        .retain(|(_, at)| now.saturating_sub(*at) < ANNOUNCE_DEDUP_MS);
    let fresh: Vec<String> = others
        .iter()
        .filter(|c| !m.known_peers.contains(c) && !m.announced.iter().any(|(a, _)| a == *c))
        .cloned()
        .collect();
    m.announced.extend(fresh.iter().map(|c| (c.clone(), now)));
    fresh
}
