//! Test support for the hub tests: drives a link through the same steps a proven parent causes,
//! without a second device. The attempt is created by the link itself, the verdicts are fed to
//! its own handlers (`on_trusted`, `on_attempt_ended`), so every flag that makes a link trusted
//! is set by production code; only the DTLS and proof exchange that precede it are skipped.

use super::LinkAction;
use super::attempt::AttemptIds;
use super::state::Link;
use crate::attempt::AttemptEvent;

impl Link {
    /// A live attempt that verified and whose parent proved itself: the link is trusted.
    pub(crate) fn trust_for_test(&mut self) -> Vec<LinkAction> {
        let mut out = Vec::new();
        let ids = AttemptIds {
            own: self.fresh_aid(),
            remote: None,
        };
        self.create_attempt(ids, false, &mut out);
        if let Some(live) = self.flow.live.as_mut() {
            live.attempt.mark_verified_for_test();
        }
        self.trust.proof_due = None;
        self.mark_talk_trusted();
        self.on_trusted(&mut out);
        out
    }

    /// The trusted attempt dies (liveness lost), as when the parent's phone goes away.
    pub(crate) fn lose_for_test(&mut self) -> Vec<LinkAction> {
        let mut out = Vec::new();
        self.process(vec![AttemptEvent::LivenessLost], &mut out);
        out
    }

    /// A live attempt that verified at the DTLS level but whose parent did not prove itself yet.
    pub(crate) fn verify_without_proof_for_test(&mut self) -> Vec<LinkAction> {
        let mut out = Vec::new();
        let ids = AttemptIds {
            own: self.fresh_aid(),
            remote: None,
        };
        self.create_attempt(ids, false, &mut out);
        if let Some(live) = self.flow.live.as_mut() {
            live.attempt.mark_verified_for_test();
        }
        self.on_verified(&mut out);
        out
    }
}
