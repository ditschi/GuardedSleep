//! The claim of a parent (`parent-adjusts-sensitivity`, "claim replay"): the hub keeps it while
//! the sound goes on, so a parent whose own gate opens later is told too, and ends it at its
//! time limit, when the claimer's event is a new one or when the claimer is gone.

use std::collections::BTreeMap;

use super::grace::At;
use super::{BabyHub, HubAction, LinkGate, LinkId};
use crate::link::{CLAIM_TTL_MS, ClaimAck, GateOutcome};
use crate::noise::GateChange;
use crate::protocol::{DataMessage, NoiseEventRef};

/// A parent's claim for the current noise event, on the hub's clock.
pub(super) struct Claim {
    pub(super) event: NoiseEventRef,
    pub(super) claimer: LinkId,
    pub(super) since: u64,
    /// The hub sound span (a marker, never an event number): true while some gate has stayed
    /// open since the claim. A sound after every gate was quiet is a new one and rings.
    pub(super) span: bool,
    /// The links told of the claim, each with its own event number.
    pub(super) told: BTreeMap<LinkId, NoiseEventRef>,
}

impl BabyHub {
    /// A parent claims `ack.event`. It counts only for the current event of this run (an id from
    /// before a restart carries another nonce). The claim is kept while the sound goes on, so a
    /// parent whose gate opens later is told too. The claimer hears the outcome as
    /// `noise_ack_result`: `delivered` when another link had the event open, else `nobody_else`.
    pub(super) fn on_claim(
        &mut self,
        id: LinkId,
        ack: ClaimAck,
        now: u64,
        out: &mut Vec<HubAction>,
    ) {
        let event = ack.event;
        let mut delivered = false;
        if ack.current {
            // A second claim for the event that is already claimed changes nothing.
            if !self
                .claim
                .as_ref()
                .is_some_and(|c| c.event == event && c.claimer == id)
            {
                self.claim = Some(Claim {
                    event,
                    claimer: id,
                    since: now,
                    span: true,
                    told: BTreeMap::new(),
                });
            }
            self.tell_claim(out);
            delivered = self.claim.as_ref().is_some_and(|c| !c.told.is_empty());
        }
        let result = DataMessage::NoiseAckResult {
            event,
            delivered,
            nobody_else: ack.current && !delivered,
        };
        self.send_to(id, &result, out);
    }

    /// Tells every other link whose gate is open of the live claim, each with its own event
    /// number (once per event). Runs after the links' own alerts of the step, so a parent hears
    /// its alert before the claim.
    pub(super) fn tell_claim(&mut self, out: &mut Vec<HubAction>) {
        let Some(claim) = self.claim.as_ref().filter(|c| c.span) else {
            return;
        };
        let (claimer, since) = (claim.claimer, claim.since);
        let mut told = Vec::new();
        for link in self.open_others(claimer) {
            let Some(event) = self.open_event(link) else {
                continue;
            };
            if claim.told.get(&link) == Some(&event) {
                continue;
            }
            self.send_to(
                link,
                &DataMessage::NoiseAckedElsewhere { event, since },
                out,
            );
            told.push((link, event));
        }
        if let Some(claim) = self.claim.as_mut() {
            claim.told.extend(told);
        }
    }

    /// The event of `link` while its own gate is open.
    pub(super) fn open_event(&self, link: LinkId) -> Option<NoiseEventRef> {
        let gate = self.gates.get(usize::from(link.0))?;
        let event = gate.is_loud().then(|| gate.event()).flatten()?;
        (self.muted.get(usize::from(link.0)) != Some(&Some(event))).then_some(event)
    }

    /// A gate that opens while another parent's claim lives and its sound goes on raises no
    /// alert for its link: the event counts as handled, nothing is sent and nothing is logged.
    /// A re-report of the running event is held back whatever the span (the claim is the parent's
    /// word for that event); a full alarm after the span ended is a new sound and rings. The
    /// link's audio path still follows its own gate.
    pub(super) fn mute_under_claim(
        &mut self,
        link: LinkId,
        outcome: GateOutcome,
        now: At,
    ) -> GateOutcome {
        let re_report = matches!(outcome.change, Some(GateChange::ReReport { .. }));
        if !re_report && !matches!(outcome.change, Some(GateChange::Loud { .. })) {
            return outcome;
        }
        let handled = self.claim.as_ref().is_some_and(|c| {
            (c.span || re_report) && c.claimer != link && !self.claim_is_over(c, now)
        });
        if !handled {
            return outcome;
        }
        if !re_report && let Some(slot) = self.muted.get_mut(usize::from(link.0)) {
            *slot = outcome.event;
        }
        GateOutcome {
            change: None,
            ..outcome
        }
    }

    /// Whether `claim` ended at `now`: its time ran out, its claimer's event is a new one or its
    /// claimer's link is not open any more.
    pub(super) fn claim_is_over(&self, claim: &Claim, now: At) -> bool {
        let expired = now.0.saturating_sub(claim.since) >= CLAIM_TTL_MS;
        let newer = self
            .link(claim.claimer)
            .is_none_or(|l| l.current_event() != Some(claim.event));
        expired || newer || !self.is_open(claim.claimer)
    }

    /// Ends the claim when its time ran out (`CLAIM_TTL_MS`), its claimer's link is gone or the
    /// claimer's event is a new one; the alerts of the parents told resume. A parent whose gate
    /// opens after that is not told.
    pub(super) fn lapse_claim(&mut self, now: u64, out: &mut Vec<HubAction>) {
        self.send_owed_claim_ends(out);
        let Some(claim) = self.claim.as_ref() else {
            return;
        };
        if !self.claim_is_over(claim, At(now)) {
            return;
        }
        let Some(claim) = self.claim.take() else {
            return;
        };
        for (link, event) in claim.told {
            if self.is_open(link) {
                self.send_to(link, &DataMessage::NoiseClaimEnded { event }, out);
            } else {
                // Its parent was told of the claim and heard nothing since: it hears the end
                // when the link is open again.
                self.claim_end_owed.insert(link, event);
            }
        }
    }

    /// Tells the links that were away when their claim ended, once they are open again.
    fn send_owed_claim_ends(&mut self, out: &mut Vec<HubAction>) {
        let open: Vec<LinkId> = self
            .claim_end_owed
            .keys()
            .copied()
            .filter(|l| self.is_open(*l))
            .collect();
        for link in open {
            if let Some(event) = self.claim_end_owed.remove(&link) {
                self.send_to(link, &DataMessage::NoiseClaimEnded { event }, out);
            }
        }
    }

    /// The claim's sound span ends when no gate is open any more.
    pub(super) fn follow_span(&mut self) {
        if self.gates.iter().any(LinkGate::is_loud) {
            return;
        }
        if let Some(claim) = self.claim.as_mut() {
            claim.span = false;
        }
    }
}
