//! The loud-child rule of the baby hub (`one-quiet-rule` D6). While a parent stays with the child
//! (`stay`) and a second parent device is connected, the other parent is silenced. A noise event
//! on that parent's link, counted by that parent's own gate, must not go unanswered: at 2 min the
//! hub asks the holder (`child_state_result.ask`) and again every 30 s; a tap (a repeated `stay`)
//! covers 15 min from the tap; 3 min of quiet end the cover; 5 min of noise without a tap end the
//! state with `unconfirmed`, and the silenced parent alerts at once. With one parent device the
//! rule does not run.

use super::{BabyHub, HubAction, LinkId};
use crate::protocol::{ChildStateMode, ChildStateReason, DataMessage};

/// How long noise runs before the holder is asked.
const ASK_AFTER_MS: u64 = 2 * 60_000;
/// The time between two questions.
const ASK_EVERY_MS: u64 = 30_000;
/// How long noise runs without a tap before the state ends.
const UNCONFIRMED_AFTER_MS: u64 = 5 * 60_000;
/// How long a tap covers the noise.
const COVER_MS: u64 = 15 * 60_000;
/// How long without a loud sound ends the cover.
const QUIET_ENDS_COVER_MS: u64 = 3 * 60_000;
/// A gate that has heard nothing for this long is not loud (the microphone stopped).
const SAMPLE_STALE_MS: u64 = 3_000;

/// What the rule remembers about the noise it counts.
#[derive(Default)]
pub(super) struct LoudRule {
    /// A tap covers the noise until here.
    cover_until: Option<u64>,
    /// When the counted noise began (after the cover, from the cover's end).
    count_start: Option<u64>,
    /// Since when the silenced parent's gate has been closed.
    quiet_since: Option<u64>,
    last_ask: Option<u64>,
}

impl LoudRule {
    /// The holder tapped: the noise is covered for 15 min and counts from its end.
    pub(super) fn tapped(&mut self, now: u64) {
        *self = Self {
            cover_until: Some(now.saturating_add(COVER_MS)),
            ..Self::default()
        };
    }

    /// Follows how long the silenced gate has been quiet and drops the cover when it ends.
    fn track(&mut self, now: u64, loud: bool) {
        if loud {
            self.quiet_since = None;
        } else {
            self.quiet_since.get_or_insert(now);
        }
        let quiet_long = self
            .quiet_since
            .is_some_and(|q| now.saturating_sub(q) >= QUIET_ENDS_COVER_MS);
        let expired = self.cover_until.is_some_and(|c| now >= c);
        if quiet_long || expired {
            self.cover_until = None;
        }
    }

    /// Whether the noise has lasted long enough and the last ask is old enough to ask again.
    fn ask_due(&self, now: u64, age: u64) -> bool {
        age >= ASK_AFTER_MS
            && self
                .last_ask
                .is_none_or(|t| now.saturating_sub(t) >= ASK_EVERY_MS)
    }
}

impl BabyHub {
    /// Runs after every input: counts the noise on the silenced parent's link and asks or ends.
    pub(super) fn run_loud_rule(&mut self, now: u64, out: &mut Vec<HubAction>) {
        let Some((holder, id)) = self.child.lease_stay() else {
            self.child.loud = LoudRule::default();
            return;
        };
        let silenced = self.open_others(holder);
        let Some(first) = silenced.first().copied() else {
            self.child.loud = LoudRule::default();
            return;
        };
        let loud = self.silenced_loud(now, &silenced);
        self.child.loud.track(now, loud);
        let rule = &mut self.child.loud;
        if rule.cover_until.is_some() || !loud {
            rule.count_start = None;
            rule.last_ask = None;
            return;
        }
        let age = now.saturating_sub(*rule.count_start.get_or_insert(now));
        if age >= UNCONFIRMED_AFTER_MS {
            self.end_child_state(ChildStateReason::Unconfirmed, out);
            self.child.loud = LoudRule::default();
        } else if rule.ask_due(now, age) {
            rule.last_ask = Some(now);
            let other_name = self.child_name(first);
            self.send_to(
                holder,
                &DataMessage::ChildStateResult {
                    id,
                    delivered: true,
                    nobody_else: false,
                    held: false,
                    ask: true,
                    other_name,
                },
                out,
            );
        }
    }

    /// Whether the baby hears a sample that is loud on one of the silenced parents' gates.
    fn silenced_loud(&self, now: u64, silenced: &[LinkId]) -> bool {
        let hearing = self
            .child
            .last_sample
            .is_some_and(|t| now.saturating_sub(t) < SAMPLE_STALE_MS);
        hearing && silenced.iter().any(|l| self.gate_is_loud(*l))
    }

    fn gate_is_loud(&self, id: LinkId) -> bool {
        self.gates
            .get(usize::from(id.0))
            .is_some_and(super::gate::LinkGate::is_loud)
    }
}

impl super::child_state::ChildHub {
    /// The holder and the id of the state when it is a stay.
    fn lease_stay(&self) -> Option<(LinkId, u64)> {
        self.lease_ref()
            .filter(|(_, _, mode)| *mode == ChildStateMode::Stay)
            .map(|(holder, id, _)| (holder, id))
    }
}
