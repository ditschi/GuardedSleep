//! The setup of an attempt over the signaling mailboxes: who asks for an offer, who offers, and
//! what to do with the offer, the answer, the candidates and the stop notice of the peer
//! (`Offer direction`).

use super::LinkAction;
use super::attempt::AttemptIds;
use super::constants::BABY_OFFER_GRACE_MS;
use super::inbound::Origin;
use super::state::Link;
use crate::attempt::{Description, PeerDescription, apply_opus_profile};
use crate::envelope::SessionId;
use crate::protocol::{IceCandidate, Role, SignalPayload};

impl Link {
    /// `payload` came out of an envelope that authenticated, named our session and was sent by the
    /// peer's confirmed session.
    pub(super) fn on_signal(
        &mut self,
        origin: &Origin,
        sender: SessionId,
        payload: SignalPayload,
        out: &mut Vec<LinkAction>,
    ) {
        // Signaling of a closed attempt is dropped, silently, before it touches any state.
        if self.names_a_closed_attempt(&payload) {
            return;
        }
        if !matches!(payload, SignalPayload::StopNotice) {
            // The peer answered (or went on): nothing to resend.
            self.env.resend = None;
        }
        match &payload {
            SignalPayload::StopNotice => self.on_signal_stop(sender, out),
            SignalPayload::RequestOffer { aid } if self.cfg.role == Role::Baby => {
                self.on_request_offer(origin, aid.clone(), out)
            }
            SignalPayload::RequestOffer { .. } => {}
            SignalPayload::Sdp { .. } => self.on_remote_sdp(origin, &payload, out),
            SignalPayload::Ice { aid, candidate } => {
                self.add_remote_candidates(aid, std::slice::from_ref(candidate), out)
            }
            SignalPayload::IceBundle { aid, candidates } => {
                self.add_remote_candidates(aid, candidates, out)
            }
        }
    }

    fn names_a_closed_attempt(&self, payload: &SignalPayload) -> bool {
        match payload {
            SignalPayload::Sdp { aid, .. }
            | SignalPayload::Ice { aid, .. }
            | SignalPayload::IceBundle { aid, .. } => self.is_closed_aid(aid),
            SignalPayload::RequestOffer { .. } | SignalPayload::StopNotice => false,
        }
    }

    /// Remote candidates for the live attempt. A verified attempt is done negotiating; late
    /// candidates are only noise.
    fn add_remote_candidates(
        &mut self,
        aid: &str,
        candidates: &[IceCandidate],
        out: &mut Vec<LinkAction>,
    ) {
        let Some(live) = self.flow.live.as_ref() else {
            return;
        };
        if !live.attempt.accepts_ice(aid) {
            return;
        }
        for candidate in candidates {
            out.push(LinkAction::AddIceCandidate {
                attempt: live.attempt.handle(),
                candidate: candidate.clone(),
            });
        }
    }

    /// A stop that reached here authenticated under the envelope key, names our current session
    /// and comes from the peer's confirmed session, so it is that session's own deliberate stop.
    /// A stored stop of an earlier run cannot get here: its sender session is retired or was never
    /// confirmed. The stop retires the session for good.
    fn on_signal_stop(&mut self, sender: SessionId, out: &mut Vec<LinkAction>) {
        self.env.sess.retire(sender);
        self.forget_peer_routes();
        self.stop_peer(out);
    }

    /// The peer announced that it stopped (over a mailbox or the DataChannel): the verified attempt
    /// ends without alarm and nothing escalates.
    pub(super) fn stop_peer(&mut self, out: &mut Vec<LinkAction>) {
        let verified_since = self
            .flow
            .live
            .as_ref()
            .filter(|l| self.trusted(l))
            .map(|l| l.attempt.last_alive().as_millis());
        self.set_peer_stopped();
        self.close_live(out);
        if let Some(last_alive) = verified_since {
            self.on_verified_attempt_lost(last_alive, out);
        }
    }

    fn set_peer_stopped(&mut self) {
        // The event is emitted by `refresh_status` on the transition into `peer_stopped`.
        self.outage.peer_stopped = true;
        self.outage.stop_pending_absence = true;
    }

    /// Baby: the parent asks for an offer.
    fn on_request_offer(&mut self, origin: &Origin, aid: String, out: &mut Vec<LinkAction>) {
        if !self.is_parent_member(origin) || self.live_verified() {
            return;
        }
        // Duplicate of the request the live (unverified) attempt already answers.
        let answered = self
            .flow
            .live
            .as_ref()
            .is_some_and(|l| l.attempt.remote_aid() == Some(aid.as_str()));
        if answered || self.flow.pending_request.as_ref() == Some(&aid) {
            return;
        }
        self.flow.pending_request = Some(aid);
        // An unverified attempt may be replaced; a request inside the backoff window waits for it.
        if self.now >= self.flow.next_try_at {
            self.start_baby_attempt(out);
        }
    }

    /// The relay the request came over lists `origin`'s client as a member with the parent role.
    fn is_parent_member(&self, origin: &Origin) -> bool {
        self.mb.get(origin.relay).is_some_and(|r| {
            r.members
                .iter()
                .any(|m| m.client_id == origin.client && m.role == Role::Parent)
        })
    }

    /// Baby: offer, answering the pending request if there is one.
    pub(super) fn start_baby_attempt(&mut self, out: &mut Vec<LinkAction>) {
        // A request answers only while a parent is still a member of some relay; without one
        // there is nobody to answer, and an unasked offer needs a peer member as well.
        if !self.peer_in_room() {
            self.flow.pending_request = None;
            return;
        }
        let remote_aid = self.flow.pending_request.take();
        let own = self.fresh_aid();
        self.create_attempt(
            AttemptIds {
                own,
                remote: remote_aid,
            },
            true,
            out,
        );
    }

    /// The baby offers on its own only after [`BABY_OFFER_GRACE_MS`] of a ready peer without a
    /// request, so that the parent's request normally comes first and one attempt serves the
    /// setup. `true` once the grace is over.
    pub(super) fn baby_offer_grace_over(&mut self) -> bool {
        let now = self.now;
        let since = *self.flow.ready_since.get_or_insert(now);
        now.saturating_sub(since) >= BABY_OFFER_GRACE_MS
    }

    /// An offer or answer of the peer.
    pub(super) fn on_remote_sdp(
        &mut self,
        origin: &Origin,
        payload: &SignalPayload,
        out: &mut Vec<LinkAction>,
    ) {
        let SignalPayload::Sdp {
            aid,
            sdp_type,
            sdp,
            re,
        } = payload
        else {
            return;
        };
        if self.cfg.role == Role::Parent && sdp_type == "offer" {
            if !self.adopt_offer(origin, aid, re.as_deref(), out) {
                return;
            }
        } else if !is_baby_answer(self.cfg.role, sdp_type)
            || !self.answers_live_offer(re.as_deref())
        {
            return;
        }
        self.apply_remote_description(aid, sdp_type, sdp, out);
    }

    /// Parent: a new attempt takes the baby's offer. `false` when the offer is not for us to
    /// take: a stranger's, a verified link's, one we already answer or one of our own requests.
    fn adopt_offer(
        &mut self,
        origin: &Origin,
        aid: &str,
        re: Option<&str>,
        out: &mut Vec<LinkAction>,
    ) -> bool {
        if !self.is_from_baby(origin) || self.live_verified() {
            return false;
        }
        if self.is_known_offer(aid) {
            return false;
        }
        let own = self.attempt_id_for_offer(re);
        self.create_attempt(AttemptIds { own, remote: None }, false, out);
        true
    }

    /// Baby: the answer names the offer of the live attempt. No fallback for an answer without
    /// `re` (`link-supervision`, "Answers name their offer").
    fn answers_live_offer(&self, re: Option<&str>) -> bool {
        let live = self.flow.live.as_ref();
        matches!((live, re), (Some(l), Some(re)) if l.attempt.own_aid() == re)
    }

    fn is_from_baby(&self, origin: &Origin) -> bool {
        self.peer_member(origin.relay)
            .is_some_and(|m| m.client_id == origin.client)
    }

    fn is_known_offer(&self, aid: &str) -> bool {
        let answered = self
            .flow
            .live
            .as_ref()
            .is_some_and(|l| l.attempt.remote_aid() == Some(aid));
        let own_request = self
            .flow
            .outstanding
            .as_ref()
            .is_some_and(|(_, own)| own == aid);
        answered || own_request
    }

    /// Adopt the request id as own attempt id only for the offer that answers it.
    fn attempt_id_for_offer(&mut self, re: Option<&str>) -> String {
        let answers_request =
            matches!((&self.flow.outstanding, re), (Some((_, r)), Some(re)) if r == re);
        match self.flow.outstanding.take() {
            Some((_, requested)) if answers_request => requested,
            other => {
                // An unsolicited offer keeps the request alive for its real answer.
                self.flow.outstanding = other;
                self.fresh_aid()
            }
        }
    }

    /// Hands the remote description to the live attempt and asks the platform to apply it.
    fn apply_remote_description(
        &mut self,
        aid: &str,
        sdp_type: &str,
        sdp: &str,
        out: &mut Vec<LinkAction>,
    ) {
        let now = self.clock();
        let Some(live) = self.flow.live.as_mut() else {
            return;
        };
        let handle = live.attempt.handle();
        let events = Description::parse(sdp_type, sdp).and_then(|description| {
            let peer = PeerDescription { aid, description };
            live.attempt.on_remote_description(now, peer)
        });
        let Some(events) = events else {
            // A parent attempt that cannot take its offer is useless; a baby keeps waiting.
            if self.cfg.role == Role::Parent {
                self.close_live(out);
            }
            return;
        };
        // An answer with a bad direction finished the attempt: it is never applied.
        if !live.attempt.is_finished() {
            out.push(LinkAction::SetRemoteDescription {
                attempt: handle,
                sdp_type: sdp_type.to_owned(),
                // The attempt checked the received text; only what the engine gets is munged.
                sdp: apply_opus_profile(sdp),
            });
        }
        if self.cfg.role == Role::Parent {
            out.push(LinkAction::CreateAnswer { attempt: handle });
        }
        self.process(events, out);
    }
}

/// The baby takes an answer, nothing else.
fn is_baby_answer(role: Role, sdp_type: &str) -> bool {
    role == Role::Baby && sdp_type == "answer"
}
