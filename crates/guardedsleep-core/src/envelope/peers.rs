//! What a device remembers about the peer's sessions: confirmed, candidates and retired.

use std::collections::{BTreeSet, VecDeque};

use super::session_id::SessionId;
use super::units::Challenge;
use super::window::SeqWindow;
use super::{CANDIDATES_KEEP, CHALLENGE_VALID_MS, HARD_CAP};
use crate::time::MonoMs;

/// The peer's confirmed current session.
pub(super) struct PeerSession {
    pub(super) id: SessionId,
    pub(super) seqs: SeqWindow,
}

/// A challenge we issued and the moment we issued it.
pub(super) struct OpenChallenge {
    pub(super) value: Challenge,
    pub(super) issued: MonoMs,
}

/// A peer session that announced itself but has not answered a challenge yet.
pub(super) struct Candidate {
    pub(super) id: SessionId,
    /// Our challenge for it, until it is used or replaced.
    pub(super) open: Option<OpenChallenge>,
    /// The last peer challenge we echoed, so a repeat is not answered twice.
    echoed: Option<Challenge>,
}

impl Candidate {
    fn new(id: SessionId) -> Self {
        Self {
            id,
            open: None,
            echoed: None,
        }
    }

    /// Our open challenge for this candidate while it is still valid.
    pub(super) fn live_challenge(&self, now: MonoMs) -> Option<Challenge> {
        self.open
            .as_ref()
            .filter(|o| now.since(o.issued).as_millis() <= CHALLENGE_VALID_MS)
            .map(|o| o.value)
    }

    /// Whether the peer's challenge `theirs` still wants an echo.
    pub(super) fn needs_echo(&self, theirs: &Challenge) -> bool {
        theirs.is_set() && self.echoed != Some(*theirs)
    }

    /// Records our answer: `issued_now` is set when it carried a new challenge `value`.
    pub(super) fn record_answer(
        &mut self,
        value: Challenge,
        issued_now: Option<MonoMs>,
        theirs: Challenge,
    ) {
        if let Some(issued) = issued_now {
            self.open = Some(OpenChallenge { value, issued });
        }
        if theirs.is_set() {
            self.echoed = Some(theirs);
        }
    }
}

/// The newest [`CANDIDATES_KEEP`] unconfirmed peer sessions.
pub(super) struct Candidates(VecDeque<Candidate>);

impl Candidates {
    pub(super) fn new() -> Self {
        Self(VecDeque::new())
    }

    pub(super) fn find(&self, id: SessionId) -> Option<&Candidate> {
        self.0.iter().find(|c| c.id == id)
    }

    /// The candidate for `id`; a session not seen before is added (the oldest candidate makes
    /// room when the list is full).
    pub(super) fn entry(&mut self, id: SessionId) -> Option<&mut Candidate> {
        let ix = self
            .0
            .iter()
            .position(|c| c.id == id)
            .unwrap_or_else(|| self.insert(id));
        self.0.get_mut(ix)
    }

    /// Adds a new candidate and returns its index.
    fn insert(&mut self, id: SessionId) -> usize {
        self.0.push_back(Candidate::new(id));
        while self.0.len() > CANDIDATES_KEEP {
            self.0.pop_front();
        }
        self.0.len().saturating_sub(1)
    }

    pub(super) fn remove(&mut self, id: SessionId) {
        self.0.retain(|c| c.id != id);
    }

    /// The newest candidate (test support).
    #[cfg(any(test, feature = "testing"))]
    pub(super) fn newest(&self) -> Option<&Candidate> {
        self.0.back()
    }
}

/// Peer sessions that are over for good, kept for the whole run (up to [`HARD_CAP`]).
pub(super) struct Retired {
    set: BTreeSet<SessionId>,
    order: VecDeque<SessionId>,
}

impl Retired {
    pub(super) fn new() -> Self {
        Self {
            set: BTreeSet::new(),
            order: VecDeque::new(),
        }
    }

    pub(super) fn contains(&self, id: &SessionId) -> bool {
        self.set.contains(id)
    }

    pub(super) fn insert(&mut self, id: SessionId) {
        if !self.set.insert(id) {
            return;
        }
        self.order.push_back(id);
        while self.order.len() > HARD_CAP {
            if let Some(old) = self.order.pop_front() {
                self.set.remove(&old);
            }
        }
    }
}
