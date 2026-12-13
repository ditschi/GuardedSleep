//! Helpers of the removed-outcome tests; the tag and the pinned pairing are in `common::places`.

use crate::common::*;
use guardedsleep_core::link::LinkEvent;

pub use crate::common::places::{SECRET, cleared, notice, pinned_cfg, waiting_parent};

pub fn removed_events(w: &World, n: usize) -> usize {
    w.count_events(n, 0, |e| matches!(e, LinkEvent::Removed))
}
