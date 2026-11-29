//! The per-run session state: identities, pins and the peer's sessions.

use super::budget::ReplyBudget;
use super::peers::{Candidates, PeerSession, Retired};
use super::pin::PinTags;
use super::session_id::SessionId;
use super::window::ReplayWindow;
use crate::protocol::Role;

/// Who this device is in the run.
pub(super) struct Identity {
    pub(super) role: Role,
    pub(super) session: SessionId,
}

/// Everything one `Link` run knows about envelopes: its own session, the peer's candidate,
/// confirmed and retired sessions, the sequence windows and the run-wide replay window. There is
/// deliberately no way to clear any of it: reopening a mailbox must not forget what was seen.
///
/// Opening lives in `open`, sealing in `outbox`, the peer's sessions in `roster`.
pub struct SessionState {
    pub(super) id: Identity,
    pub(super) next_seq: Option<u32>,
    pub(super) peer: Option<PeerSession>,
    pub(super) candidates: Candidates,
    pub(super) retired: Retired,
    pub(super) budget: ReplyBudget,
    pub(super) replay: ReplayWindow,
    pub(super) pins: PinTags,
}

impl SessionState {
    /// `own` is this run's fresh session id ([`SessionId::random`]).
    pub fn new(role: Role, own: SessionId) -> Self {
        Self {
            id: Identity { role, session: own },
            next_seq: Some(0),
            peer: None,
            candidates: Candidates::new(),
            retired: Retired::new(),
            budget: ReplyBudget::new(),
            replay: ReplayWindow::new(),
            pins: PinTags::none(),
        }
    }

    /// Sets (or clears) the parent secret. Wrong lengths clear it. Every envelope we seal carries
    /// our pin tag from now on. With `require_peer_tag` every envelope of the peer role must carry
    /// the peer's valid tag or it is refused ([`super::OpenError::NotPinned`]) before any session
    /// check: the baby requires it once pinned, the parent once the baby acknowledged the pin.
    pub fn set_parent_pin(&mut self, secret: Option<&[u8]>, require_peer_tag: bool) {
        self.pins.set(self.id.role, secret, require_peer_tag);
    }

    /// Whether a parent secret is set.
    pub fn has_parent_pin(&self) -> bool {
        self.pins.has_own()
    }

    /// Whether envelopes of the peer role must carry a valid pin tag.
    pub fn requires_peer_tag(&self) -> bool {
        self.pins.requires_peer()
    }

    /// A state that already confirmed `peer` and retired the given sessions (conformance vectors).
    #[cfg(any(test, feature = "conformance"))]
    pub fn with_peer(
        role: Role,
        own: SessionId,
        peer: Option<SessionId>,
        retired: &[SessionId],
    ) -> Self {
        let mut state = Self::new(role, own);
        for r in retired {
            state.retired.insert(*r);
        }
        if let Some(p) = peer {
            state.promote(p);
        }
        state
    }

    pub fn own_session(&self) -> SessionId {
        self.id.session
    }
}
