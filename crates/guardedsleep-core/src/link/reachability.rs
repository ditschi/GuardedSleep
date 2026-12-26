//! The mailboxes while an attempt is verified: closed on purpose, with a brief reachability check
//! every 30 minutes (`signaling-mailboxes`, "Mailboxes closed while connected").

use super::LinkAction;
use super::constants::{PROBE_EVERY_MS, PROBE_TIMEOUT_MS};
use super::message_keys::HINT_RECOVERY;
use super::state::{Link, Probe};
use crate::mailbox::{MailboxId, MailboxState};

impl Link {
    /// Closes the internet mailboxes (today only the relay; a `lan` listener would stay) when the
    /// attempt becomes a link. Nothing is a failure here: no backoff, and the first check is due in
    /// 30 minutes.
    pub(super) fn hold_mailboxes(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        self.close_all_relays(out);
        for m in &mut self.mb.relays {
            m.failures = 0;
            m.next_open_at = now;
        }
        self.flow.outstanding = None;
        self.flow.pending_request = None;
        self.flow.ready_since = None;
        self.probe.running = None;
        self.env.resend = None;
        self.ice.buf = None;
        self.probe.next_at = now.saturating_add(PROBE_EVERY_MS);
    }

    /// While an attempt is verified: start a check when it is due and give up on one that does not
    /// answer. A check opens every mailbox without sending anything of the pairing: the relay gets
    /// a connect and an application ping (no `hello`, so no room id).
    pub(super) fn probe_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        match &self.probe.running {
            None => self.start_probe_if_due(out),
            Some(p) => {
                if self.now.saturating_sub(p.started_at) >= PROBE_TIMEOUT_MS {
                    let ok = p.ok;
                    self.finish_probe(ok, out);
                }
            }
        }
    }

    /// The mailboxes a check asks: the servers, without this baby's own listener address. It
    /// would answer itself and say nothing about a way back.
    fn asked(&self) -> impl Iterator<Item = MailboxId> {
        self.mb
            .servers()
            .filter(|m| !self.is_own_address(&m.url))
            .map(|m| m.id)
    }

    /// The listener moved while a check runs: it no longer waits for an address that is now the
    /// own one (its socket is closed, so no failure would come). With nothing else to ask, the
    /// check ends without a verdict.
    pub(super) fn keep_probe_off_own_address(&mut self, out: &mut Vec<LinkAction>) {
        let asked: Vec<MailboxId> = self.asked().collect();
        let Some(p) = self.probe.running.as_mut() else {
            return;
        };
        let waited = p.pending.len();
        p.pending.retain(|id| asked.contains(id));
        if p.pending.len() == waited || !p.pending.is_empty() {
            return;
        }
        let ok = p.ok;
        if asked.is_empty() {
            self.probe.running = None;
        } else {
            self.finish_probe(ok, out);
        }
    }

    fn probe_due(&self) -> bool {
        if self.asked().next().is_none() || !self.mb.all_closed() {
            return false;
        }
        self.now >= self.probe.next_at
    }

    fn start_probe_if_due(&mut self, out: &mut Vec<LinkAction>) {
        if !self.probe_due() {
            return;
        }
        let ids: Vec<MailboxId> = self.asked().collect();
        for &id in &ids {
            self.open_relay(id, out);
        }
        self.probe.running = Some(Probe {
            started_at: self.now,
            pending: ids,
            ok: false,
        });
    }

    /// The check ended: close every socket still open and raise or clear the
    /// `recovery_path_unavailable` hint ("nothing reachable" is its verdict).
    pub(super) fn finish_probe(&mut self, reachable: bool, out: &mut Vec<LinkAction>) {
        let now = self.now;
        self.close_all_relays(out);
        self.probe.running = None;
        self.probe.next_at = now.saturating_add(PROBE_EVERY_MS);
        self.set_hint(HINT_RECOVERY, !reachable, out);
    }

    /// A mailbox of the reachability check failed to connect: no backoff, no reconnect (the
    /// mailboxes stay closed while the attempt is verified). The other mailboxes of the check may
    /// still answer.
    pub(super) fn on_probe_mailbox_closed(&mut self, id: MailboxId, out: &mut Vec<LinkAction>) {
        if let Some(m) = self.mb.get_mut(id) {
            m.state = MailboxState::Closed;
        }
        if let Some(p) = self.probe.running.as_mut() {
            p.pending.retain(|x| *x != id);
        }
        let (empty, ok) = self
            .probe
            .running
            .as_ref()
            .map_or((true, false), |p| (p.pending.is_empty(), p.ok));
        if empty {
            self.finish_probe(ok, out);
        }
    }
}
