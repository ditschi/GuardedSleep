//! Tombstones (`parent-manager-role` D4): the pairing of a parent device a manager removed stays
//! as a link that only answers its parent with the removed notice, at most [`TOMBSTONE_TTL_S`]
//! or until delivered, at most [`MAX_TOMBSTONES`]. A tombstone is not a saved parent and holds no
//! place: it never counts, never receives audio, alerts or status, and opens only in a join or
//! rejoin window (the grace rules treat it as a link that was never trusted).

use super::{BabyHub, HubAction, HubEvent, HubInput, LinkId};
use crate::link::{Link, LinkInput};
use serde::{Deserialize, Serialize};

/// How long a tombstone waits for its device: 30 days.
pub const TOMBSTONE_TTL_S: u64 = 30 * 24 * 60 * 60;
/// How many tombstones one baby hub keeps; a newer one drops the oldest.
pub const MAX_TOMBSTONES: usize = 10;

/// Why a tombstone ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum TombstoneEnd {
    /// The removed device heard "removed".
    Delivered,
    /// Thirty days passed.
    Expired,
    /// The oldest of more than ten, or forgotten with the other pairings.
    Dropped,
}

/// The inputs that are about the baby phone's audio and status: a tombstone never takes them.
fn is_for_trusted_links_only(input: &LinkInput) -> bool {
    matches!(
        input,
        LinkInput::AudioLevel { .. }
            | LinkInput::AmbientFrames { .. }
            | LinkInput::DeviceStatus { .. }
            | LinkInput::SetNoiseGate { .. }
            | LinkInput::SetAudioTail { .. }
            | LinkInput::SetMicrophoneAllowed { .. }
            | LinkInput::SetOtherParent { .. }
            | LinkInput::SetManageInfo { .. }
    )
}

/// When a pairing was removed: the wall clock second and the hub's clock.
#[derive(Clone, Copy)]
pub(super) struct Removal {
    pub(super) at_s: u64,
    pub(super) now: u64,
}

impl BabyHub {
    /// Whether link `id` is a tombstone that must not take `input`.
    pub(super) fn tombstone_ignores(&self, id: LinkId, input: &LinkInput) -> bool {
        self.link(id).is_some_and(Link::is_tombstone) && is_for_trusted_links_only(input)
    }

    pub(super) fn is_tombstone(&self, id: LinkId) -> bool {
        self.link(id).is_some_and(Link::is_tombstone)
    }

    /// The platform's wall clock, when it reported one.
    pub(super) fn note_wall_clock(&mut self, now_ms: u64, input: &HubInput) {
        if let HubInput::Shared {
            input: LinkInput::WallClock { unix_s },
        } = input
        {
            self.wall = Some((*unix_s, now_ms));
        }
    }

    /// The wall clock now in Unix seconds, `None` until the platform reported it.
    pub(super) fn wall_now_s(&self, now_ms: u64) -> Option<u64> {
        let (unix_s, at) = self.wall?;
        Some(unix_s.saturating_add(now_ms.saturating_sub(at) / 1000))
    }

    /// Turns the removed link `id` into a tombstone: closed, without its name and permission, and
    /// held back until a window opens. The oldest tombstone makes room when ten exist already.
    pub(super) fn keep_tombstone(&mut self, id: LinkId, when: Removal, out: &mut Vec<HubAction>) {
        let Removal { at_s, now } = when;
        while self.tombstone_ids().len() >= MAX_TOMBSTONES {
            let Some(oldest) = self.oldest_tombstone() else {
                break;
            };
            self.end_tombstone(oldest, TombstoneEnd::Dropped, now, out);
        }
        self.close_link(id, now, out);
        if let Some(Some(link)) = self.links.get_mut(usize::from(id.0)) {
            link.mark_removed(at_s);
        }
        self.grace.tombstone(id);
        self.clear_member_state(id, now);
        out.push(HubAction::Emit {
            event: HubEvent::TombstoneKept {
                link: id,
                removed_at_s: at_s,
            },
        });
    }

    /// The tombstone `id` is over: its key material is wiped and the platform deletes the record.
    pub(super) fn end_tombstone(
        &mut self,
        id: LinkId,
        reason: TombstoneEnd,
        now: u64,
        out: &mut Vec<HubAction>,
    ) {
        if !self.is_tombstone(id) {
            return;
        }
        self.drop_link(id, now, out);
        out.push(HubAction::Emit {
            event: HubEvent::TombstoneEnded { link: id, reason },
        });
    }

    fn tombstone_ids(&self) -> Vec<LinkId> {
        (0..self.links.len())
            .filter_map(|i| u8::try_from(i).ok().map(LinkId))
            .filter(|l| self.is_tombstone(*l))
            .collect()
    }

    fn oldest_tombstone(&self) -> Option<LinkId> {
        self.tombstone_ids()
            .into_iter()
            .min_by_key(|l| self.link(*l).and_then(Link::removed_at_s))
    }

    /// Ends the tombstones that are older than [`TOMBSTONE_TTL_S`] on the platform's wall clock.
    /// Without a wall clock nothing expires (and none is made).
    pub(super) fn lapse_tombstones(&mut self, now: u64, out: &mut Vec<HubAction>) {
        let Some(wall) = self.wall_now_s(now) else {
            return;
        };
        for id in self.tombstone_ids() {
            let at = self.link(id).and_then(Link::removed_at_s).unwrap_or(0);
            if wall >= at.saturating_add(TOMBSTONE_TTL_S) {
                self.end_tombstone(id, TombstoneEnd::Expired, now, out);
            }
        }
    }
}
