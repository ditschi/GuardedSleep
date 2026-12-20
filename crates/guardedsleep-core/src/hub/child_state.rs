//! The child state lease of the baby hub (`one-quiet-rule` D5, `link-supervision` "Child state
//! lease in the baby hub"): one state keyed by the holder's `LinkId`, refreshed every 20 s, ended
//! by the holder, a lost link, a stale lease or a ceiling, and relayed to the other parent with the
//! holder's stored name. It replaces `claim.rs` in the green step.
//!
//! Red stub: nothing is held or relayed yet; the accessors below exist for the tests only.

use super::BabyHub;
#[cfg(test)]
use super::LinkId;

impl BabyHub {
    /// The link whose parent holds the child state, if any.
    #[cfg(test)]
    pub(super) fn child_state_holder(&self) -> Option<LinkId> {
        None
    }

    /// How many child state messages the hub dropped (oversize or more than 1 per second per link).
    #[cfg(test)]
    pub(super) fn child_state_dropped(&self) -> u32 {
        0
    }
}
