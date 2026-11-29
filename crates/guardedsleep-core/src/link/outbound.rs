//! Signaling payloads leaving the link: sealed to the peer's confirmed session and sent to every
//! joined relay, with one repeat when nobody answers (`signaling-mailboxes`, "Delivery is
//! acknowledged by the peer").

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::json;

use super::action::LinkAction;
use super::constants::RESEND_AFTER_MS;
use super::event::{LinkEvent, emit};
use super::state::{Link, PendingResend};
use crate::envelope::{MessageClass, SealError, Sealed};
use crate::mailbox::MailboxId;
use crate::protocol::{SignalPayload, encode_signal, signal_payload_json};

/// The envelope class of a signaling payload: it fixes the padded size on the wire.
pub(super) fn class_of(payload: &SignalPayload) -> MessageClass {
    match payload {
        SignalPayload::Sdp { .. } => MessageClass::Description,
        SignalPayload::Ice { .. } | SignalPayload::IceBundle { .. } => MessageClass::Candidates,
        SignalPayload::RequestOffer { .. } | SignalPayload::StopNotice => MessageClass::Control,
    }
}

/// An offer, answer or `request_offer` waits for the peer's reply; the others do not.
fn awaits_reply(payload: &SignalPayload) -> bool {
    matches!(
        payload,
        SignalPayload::RequestOffer { .. } | SignalPayload::Sdp { .. }
    )
}

impl Link {
    /// Seals `message` as `class` to the peer's confirmed session.
    pub(super) fn seal_signal(
        &mut self,
        class: MessageClass,
        message: &[u8],
    ) -> Result<Sealed, SealError> {
        let rng = self.csprng.as_mut().ok_or(SealError::Crypto)?;
        self.env
            .sess
            .seal_to_peer(&self.env.key, rng, class, message)
    }

    /// The `signal` frame that carries `sealed` to the member `to` of relay `mailbox`.
    pub(super) fn envelope_action(
        &self,
        mailbox: MailboxId,
        to: &str,
        sealed: &Sealed,
    ) -> LinkAction {
        LinkAction::mailbox_send(
            mailbox,
            encode_signal(
                &self.room,
                Some(to),
                json!({ "env": URL_SAFE_NO_PAD.encode(&sealed.bytes) }),
            ),
        )
    }

    /// The `signal` frames that carry `sealed` to the peer: one per joined relay on which a member
    /// with the peer's role exists. The same envelope id goes everywhere; the receiver processes
    /// the first copy.
    pub(super) fn envelope_actions(&self, sealed: &Sealed) -> Vec<LinkAction> {
        self.mb
            .relays
            .iter()
            .filter(|m| m.state == crate::mailbox::MailboxState::Joined)
            .filter_map(|m| {
                let to = &self.peer_member_of(m)?.client_id;
                Some(self.envelope_action(m.id, to, sealed))
            })
            .collect()
    }

    /// Sends one signaling payload, sealed to the peer's confirmed session, to every open
    /// mailbox. A message that does not fit its class is a sender bug: it is never truncated and
    /// surfaces as a failure reason.
    pub(super) fn send_payload(&mut self, payload: &SignalPayload, out: &mut Vec<LinkAction>) {
        let message = signal_payload_json(payload).to_string();
        match self.seal_signal(class_of(payload), message.as_bytes()) {
            Ok(sealed) => {
                out.extend(self.envelope_actions(&sealed));
                if awaits_reply(payload) {
                    self.env.resend = Some(PendingResend {
                        sealed,
                        sent_at: self.now,
                        resent: false,
                    });
                }
            }
            Err(SealError::Oversized) => emit(
                out,
                LinkEvent::Failed {
                    reason: "signal_oversized".into(),
                },
            ),
            // No confirmed peer session (or an exhausted counter): nothing to send to.
            Err(_) => {}
        }
    }

    /// An offer, answer or `request_offer` that nobody answered: once more, same envelope id, to
    /// every open mailbox.
    pub(super) fn resend_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(pending) = self.env.resend.as_mut() else {
            return;
        };
        if pending.resent || now.saturating_sub(pending.sent_at) < RESEND_AFTER_MS {
            return;
        }
        pending.resent = true;
        let sealed = pending.sealed.clone();
        out.extend(self.envelope_actions(&sealed));
    }
}
