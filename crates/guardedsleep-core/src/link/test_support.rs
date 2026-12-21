//! Test support for the hub tests: drives a link through the same steps a proven parent causes,
//! without a second device. The attempt is created by the link itself, the verdicts are fed to
//! its own handlers (`on_trusted`, `on_attempt_ended`), so every flag that makes a link trusted
//! is set by production code; only the DTLS and proof exchange that precede it are skipped.

// aihealth: disable=low_cohesion -- test-only accessors that each drive a different production handler of Link, they share no state of their own

use super::LinkAction;
use super::attempt::AttemptIds;
use super::state::{Link, Phase};
use crate::attempt::AttemptEvent;

impl Link {
    /// The parent announces `name` in a proven hello.
    pub(crate) fn announce_name_for_test(&mut self, name: &str) {
        self.note_parent_name(name);
    }

    /// A live attempt that verified and whose parent proved itself: the link is trusted.
    pub(crate) fn trust_for_test(&mut self) -> Vec<LinkAction> {
        let mut out = Vec::new();
        self.open_verified_attempt(&mut out);
        self.trust.proof_due = None;
        self.mark_talk_trusted();
        self.on_trusted(&mut out);
        out
    }

    /// The parent's secret is in the pin set (a first pin arrived and was kept).
    pub(crate) fn pin_for_test(&mut self) {
        self.trust.pin = Some(super::secret::SecretBytes(
            [7; crate::pairing::PARENT_SECRET_LEN],
        ));
    }

    /// A sender that cannot show the pin reaches the pinned baby (a stranger on this pairing).
    pub(crate) fn unknown_parent_for_test(&mut self) -> Vec<LinkAction> {
        let mut out = Vec::new();
        self.warn_unknown_parent(&mut out);
        out
    }

    /// A fresh attempt of the link that the DTLS level verified.
    fn open_verified_attempt(&mut self, out: &mut Vec<LinkAction>) {
        let ids = AttemptIds {
            own: self.fresh_aid(),
            remote: None,
        };
        self.create_attempt(ids, false, out);
        if let Some(live) = self.flow.live.as_mut() {
            live.attempt.mark_verified_for_test();
        }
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
        self.open_verified_attempt(&mut out);
        self.on_verified(&mut out);
        out
    }

    /// The peer was heard at `now` (the hub's next tick must not find the attempt dead).
    pub(crate) fn keep_alive_for_test(&mut self, now: u64) {
        if let Some(live) = self.flow.live.as_mut() {
            live.attempt
                .mark_alive_for_test(crate::time::MonoMs::new(now));
        }
    }

    /// The trusted parent sent `reopen_join` (the hub takes it with the next input).
    pub(crate) fn ask_rejoin_for_test(&mut self) {
        self.on_peer_reopen_join();
    }

    /// The link's own rules want its audio open (or not).
    pub(crate) fn want_mic_for_test(&mut self, on: bool) {
        self.audio.mic_enabled = on;
    }

    /// The events a released link took into its log: `(since, complete)`.
    pub(crate) fn released_seed_for_test(&self) -> Option<(u64, bool)> {
        self.audio.released_seed
    }

    /// A refusal that is in its linger ends: the attempt closes and the refusal is over.
    pub(crate) fn end_refusal_for_test(&mut self) -> Vec<LinkAction> {
        let mut out = Vec::new();
        self.trust.phase = Phase::Refusing { until: self.now };
        self.close_live(&mut out);
        out
    }
}
