//! Local ICE candidates leave in batches, not one by one: the first batch a moment after the
//! first candidate, a second one no sooner than [`ICE_SECOND_BATCH_MS`] after the first.

use super::action::LinkAction;
use super::constants::{ICE_FLUSH_MS, ICE_SECOND_BATCH_MS};
use super::state::{IceBuf, Link};
use crate::ice::IceServer;
use crate::protocol::{IceCandidate, MAX_BUNDLED_CANDIDATES, SignalPayload};

impl IceBuf {
    /// Adds a candidate of the same batch; a full batch is due at once.
    fn add(&mut self, now: u64, candidate: IceCandidate) {
        if self.candidates.len() < MAX_BUNDLED_CANDIDATES {
            self.candidates.push(candidate);
        }
        if self.candidates.len() >= MAX_BUNDLED_CANDIDATES {
            self.due = now;
        }
    }
}

impl Link {
    /// Local candidates leave in batches (see [`ICE_FLUSH_MS`]).
    pub(super) fn buffer_ice(&mut self, aid: String, candidate: IceCandidate) {
        let now = self.now;
        if let Some(buf) = self.ice.buf.as_mut()
            && buf.aid == aid
        {
            buf.add(now, candidate);
            return;
        }
        self.ice.buf = Some(IceBuf {
            aid,
            candidates: vec![candidate],
            due: self.first_flush_due(),
        });
    }

    /// When a new batch is due: shortly after its first candidate, and not too soon after the
    /// previous batch.
    fn first_flush_due(&self) -> u64 {
        let spaced = match (self.ice.batches, self.ice.last_flush) {
            (n, Some(at)) if n >= 1 => at.saturating_add(ICE_SECOND_BATCH_MS),
            _ => 0,
        };
        self.now.saturating_add(ICE_FLUSH_MS).max(spaced)
    }

    /// Sends the batch that is due, if an attempt is still there to use it.
    pub(super) fn ice_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        if self.ice.buf.as_ref().is_none_or(|b| now < b.due) {
            return;
        }
        let Some(buf) = self.ice.buf.take() else {
            return;
        };
        if !self.has_unfinished_attempt() {
            return;
        }
        let payload = SignalPayload::IceBundle {
            aid: buf.aid,
            candidates: buf.candidates,
        };
        self.send_payload(&payload, out);
        self.ice.batches = self.ice.batches.saturating_add(1);
        self.ice.last_flush = Some(now);
    }

    /// The attempt's ICE servers: the union over the relay mailboxes (design section 7).
    pub(super) fn ice_servers(&mut self) -> Vec<IceServer> {
        let now = self.now;
        let mut list = Vec::new();
        for m in &mut self.mb.relays {
            if let Some(host) = m.host.as_deref() {
                m.ice.collect(now, host, &mut list);
            }
        }
        list
    }
}
