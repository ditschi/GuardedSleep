//! Signaling payloads arriving at the link: the sealed envelope of a relay frame, opened,
//! checked against the sessions of the run and handed on. Every failure is silent and changes
//! nothing: an open error must never cause a reply (no error or timing oracle for whoever sent
//! it).

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::Value;

use super::LinkAction;
use super::outbound::class_of;
use super::state::Link;
use crate::envelope::{MessageClass, OpenError, Opened};
use crate::mailbox::MailboxId;
use crate::protocol::{Role, parse_signal_payload};

/// Where a relayed envelope came from: the relay it arrived over and the room member that
/// forwarded it.
pub(super) struct Origin<'a> {
    pub(super) relay: MailboxId,
    pub(super) client: &'a str,
}

impl Link {
    /// One inbound `signal` payload of a relay: a sealed envelope or noise.
    pub(super) fn on_envelope(
        &mut self,
        origin: &Origin,
        payload: &Value,
        out: &mut Vec<LinkAction>,
    ) {
        let Some(text) = payload.get("env").and_then(Value::as_str) else {
            return;
        };
        if text.len() > MessageClass::Candidates.wire_len().div_ceil(3) * 4 {
            return;
        }
        let Ok(bytes) = URL_SAFE_NO_PAD.decode(text) else {
            return;
        };
        self.open_envelope(origin, &bytes, out);
    }

    /// One inbound sealed envelope.
    fn open_envelope(&mut self, origin: &Origin, bytes: &[u8], out: &mut Vec<LinkAction>) {
        if bytes.len() > MessageClass::Candidates.wire_len() {
            return;
        }
        let Some(opened) = self.open_sealed(origin, bytes, out) else {
            return;
        };
        // Only a sealed message of the paired peer proves the address: `welcome` proves nothing
        // about the relay (admission proves the client to the relay, not the reverse).
        self.confirm_candidate(origin.relay, out);
        self.note_sender(origin, &opened);
        if let Some(reply) = &opened.reply {
            self.send_reply_everywhere(reply, out);
        }
        if opened.confirmed {
            // The peer echoed our challenge: nothing is pending any more.
            self.env.pending_reply = None;
            self.on_peer_confirmed(out);
        }
        if opened.class == MessageClass::Here {
            return self.on_here(&opened, out);
        }
        self.on_sealed_payload(origin, &opened, out);
    }

    /// Opens `bytes` with the envelope key. The failures that tell something are noted, none of
    /// them answers.
    fn open_sealed(
        &mut self,
        origin: &Origin,
        bytes: &[u8],
        out: &mut Vec<LinkAction>,
    ) -> Option<Opened> {
        let now = self.now;
        let rng = self.csprng.as_mut()?;
        match self.env.sess.open(&self.env.key, rng, now, bytes) {
            Ok(opened) => Some(opened),
            // Another device that holds the PSK: a warning, never a reply.
            Err(OpenError::NotPinned) => {
                self.warn_unpinned_sender(out);
                None
            }
            // The same envelope came through another relay first. The copy still shows that the
            // peer's member on this relay forwards for it, which is what readiness of this relay
            // needs when the first copy came over a relay that has since gone.
            Err(OpenError::Duplicate) => {
                self.learn_peer_route(origin);
                None
            }
            Err(_) => None,
        }
    }

    fn warn_unpinned_sender(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role == Role::Baby {
            self.warn_unknown_parent(out);
        } else {
            self.warn_wrong_key(out);
            self.count_untagged_baby(out);
        }
    }

    /// What an authenticated envelope says about where its sender is.
    fn note_sender(&mut self, origin: &Origin, opened: &Opened) {
        if opened.confirmed {
            // A new session: where the old one was heard says nothing about it.
            self.forget_peer_routes();
        }
        if self.env.sess.peer_session() == Some(opened.sender_session)
            && let Some(m) = self.mb.get_mut(origin.relay)
        {
            m.peer_client = Some(origin.client.to_owned());
        }
        // A parent is there, but this baby holds no secret for it and its invite is over: only a
        // new code on this device can pair them. (Nothing here can connect; the hint is sticky
        // until an attempt is trusted.)
        if self.baby_needs_new_code() {
            self.trust.pair_again = true;
        }
    }

    /// A `here` of the peer's confirmed session carries its wall clock.
    fn on_here(&mut self, opened: &Opened, out: &mut Vec<LinkAction>) {
        if self.env.sess.peer_session() == Some(opened.sender_session) {
            self.check_clock(&opened.message, out);
        }
    }

    /// A signaling payload inside an authenticated envelope.
    fn on_sealed_payload(&mut self, origin: &Origin, opened: &Opened, out: &mut Vec<LinkAction>) {
        let Ok(value) = serde_json::from_slice::<Value>(&opened.message) else {
            return;
        };
        // The class is authenticated: a payload that claims another class is not ours.
        match parse_signal_payload(&value) {
            Some(payload) if class_of(&payload) == opened.class => {
                self.on_signal(origin, opened.sender_session, payload, out);
            }
            _ => {}
        }
    }

    /// A new session of the peer confirmed: whatever was in flight belongs to the previous one.
    fn on_peer_confirmed(&mut self, out: &mut Vec<LinkAction>) {
        self.flow.pending_request = None;
        if self.flow.live.as_ref().is_some_and(|l| !self.trusted(l)) {
            self.close_live(out);
        }
        self.immediate_retry();
    }
}
