//! The baby's default gate, "Reset all parents" and the relation of two parents' gates
//! (`parent-adjusts-sensitivity` D8 and D9, slice 8). A link whose parent asked for values of its
//! own keeps them when the baby's own settings change; every other link follows the default.

use super::{BabyHub, HubAction, HubInput, LinkId};
use crate::link::{LinkInput, round4};
use crate::noise::{GateParams, validate_gate_params};
use crate::protocol::GateRelation;
use crate::time::DurationMs;

/// Compares the other parent's gate with this one's, as the status reports them.
/// The threshold decides, because it decides whether a sound counts at all; the hold only breaks
/// a tie on an equal threshold.
pub(super) fn relation(own: GateParams, other: GateParams) -> GateRelation {
    let (own_t, other_t) = (round4(own.threshold), round4(other.threshold));
    // A higher threshold or a longer hold alerts later: less sensitive.
    let ordering = other_t
        .total_cmp(&own_t)
        .then(other.hold.as_millis().cmp(&own.hold.as_millis()));
    match ordering {
        std::cmp::Ordering::Greater => GateRelation::LessSensitive,
        std::cmp::Ordering::Less => GateRelation::MoreSensitive,
        std::cmp::Ordering::Equal => GateRelation::Same,
    }
}

impl BabyHub {
    /// The baby's own settings changed: the default moves, and so does every link without values
    /// of its own.
    pub(super) fn set_default(
        &mut self,
        now: u64,
        threshold: f64,
        hold_ms: u64,
        out: &mut Vec<HubAction>,
    ) {
        if validate_gate_params(Some(threshold), Some(hold_ms)).is_none() {
            return;
        }
        self.default_gate = GateParams {
            threshold,
            hold: DurationMs::new(hold_ms),
        };
        for i in 0..self.links.len() {
            if self.own_gate.get(i).copied().unwrap_or(false) {
                continue;
            }
            if let Ok(n) = u8::try_from(i) {
                self.drive(
                    LinkId(n),
                    now,
                    LinkInput::SetNoiseGate { threshold, hold_ms },
                    out,
                );
            }
        }
    }

    /// "Reset all parents": every link returns to the default and none has values of its own.
    pub(super) fn reset_all_parents(&mut self, now: u64, out: &mut Vec<HubAction>) {
        self.own_gate.fill(false);
        let default = self.default_gate;
        let input = HubInput::Shared {
            input: LinkInput::SetNoiseGate {
                threshold: default.threshold,
                hold_ms: default.hold.as_millis(),
            },
        };
        self.on_hub_wide(now, input, out);
    }

    /// A parent asked for values: they are the link's own from now on.
    pub(super) fn mark_own_gate(&mut self, id: LinkId) {
        if let Some(own) = self.own_gate.get_mut(usize::from(id.0)) {
            *own = true;
        }
    }

    /// The relation of the other connected parent's gate to link `id`'s, if one is connected.
    pub(super) fn gate_relation_for(&self, id: LinkId) -> Option<GateRelation> {
        let own = self.gates.get(usize::from(id.0))?.params();
        let other = *self.open_others(id).first()?;
        let other = self.gates.get(usize::from(other.0))?.params();
        Some(relation(own, other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate(threshold: f64, hold_ms: u64) -> GateParams {
        GateParams {
            threshold,
            hold: DurationMs::new(hold_ms),
        }
    }

    // spec: audio-monitoring/other-parent-is-less-sensitive
    #[test]
    fn the_threshold_decides_and_the_hold_only_breaks_a_tie() {
        let own = gate(0.01, 5_000);
        // Higher threshold but shorter hold: still less sensitive.
        assert_eq!(
            relation(own, gate(0.02, 1_000)),
            GateRelation::LessSensitive
        );
        // Lower threshold but longer hold: still more sensitive.
        assert_eq!(
            relation(own, gate(0.005, 15_000)),
            GateRelation::MoreSensitive
        );
        assert_eq!(
            relation(own, gate(0.01, 9_000)),
            GateRelation::LessSensitive
        );
        assert_eq!(relation(own, gate(0.01, 5_000)), GateRelation::Same);
    }

    #[test]
    fn thresholds_that_round_alike_are_equal() {
        // The status reports four places, so 0.01004 and 0.01 are the same to a parent.
        assert_eq!(
            relation(gate(0.01, 5_000), gate(0.01004, 5_000)),
            GateRelation::Same
        );
    }
}
