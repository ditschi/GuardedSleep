//! The child state lease of the baby hub (`one-quiet-rule` D5, `link-supervision` "Child state
//! lease in the baby hub"): one state keyed by the holder's `LinkId`, refreshed every 20 s, ended
//! by the holder, a lost link, a stale lease or a ceiling, and relayed to the other parent with the
//! holder's stored name. A restart forgets it; the holder sends it again after the link-up.

use super::loud_child::LoudRule;
use super::{BabyHub, HubAction, LinkId};
use crate::link::{
    CHILD_STATE_LOST_MS, CHILD_STATE_SEEN_MS, CHILD_STATE_STALE_MS, CHILD_STATE_STAY_CEILING_MS,
    CHILD_STATE_VISIT_CEILING_MS, ChildInbound,
};
use crate::protocol::{ChildStateMode, ChildStateReason, DataMessage, clean_device_name};

/// The state one parent holds.
struct Lease {
    holder: LinkId,
    id: u64,
    mode: ChildStateMode,
    /// The holder's last word (start, refresh or repeat), on the hub's clock.
    last_refresh: u64,
    /// The last start or repeat of the same or a new mode: the ceilings run from here.
    confirmed: u64,
}

/// The start the other parents have not answered with `child_state_seen` yet.
struct Delivery {
    id: u64,
    deadline: u64,
    awaiting: Vec<LinkId>,
}

/// Everything the hub keeps about the child state.
#[derive(Default)]
pub(in crate::hub) struct ChildHub {
    lease: Option<Lease>,
    delivery: Option<Delivery>,
    /// Since when the holder's link has not been open.
    holder_down_since: Option<u64>,
    /// Per link: whether the current state (or `none`) was told since it last opened.
    synced: Vec<bool>,
    pub(super) dropped: u32,
    /// The loud-child rule's memory (`loud_child.rs`).
    pub(super) loud: LoudRule,
    /// When the hub's gates last took a microphone sample; a gate that stopped hearing counts as
    /// quiet for the loud-child rule.
    pub(super) last_sample: Option<u64>,
}

impl ChildHub {
    pub(super) fn new(links: usize) -> Self {
        Self {
            synced: vec![false; links],
            ..Self::default()
        }
    }

    /// The holder, the id and the mode of the state, if any.
    pub(super) fn lease_ref(&self) -> Option<(LinkId, u64, ChildStateMode)> {
        self.lease.as_ref().map(|l| (l.holder, l.id, l.mode))
    }

    /// A start of the hub: no state (the holder sends it again).
    pub(super) fn reset(&mut self) {
        let dropped = self.dropped;
        *self = Self::new(self.synced.len());
        self.dropped = dropped;
    }
}

fn ceiling(mode: ChildStateMode) -> u64 {
    match mode {
        ChildStateMode::Stay => CHILD_STATE_STAY_CEILING_MS,
        _ => CHILD_STATE_VISIT_CEILING_MS,
    }
}

impl BabyHub {
    /// The link whose parent holds the child state, if any.
    pub(super) fn child_state_holder(&self) -> Option<LinkId> {
        self.child.lease.as_ref().map(|l| l.holder)
    }

    /// Makes `holder` the holder of a visit at `now` without any message (a removal test).
    #[cfg(test)]
    pub(super) fn hold_child_state_for_test(&mut self, holder: LinkId, now: u64) {
        self.child.lease = Some(Lease {
            holder,
            id: 1,
            mode: ChildStateMode::Visit,
            last_refresh: now,
            confirmed: now,
        });
    }

    /// How many child state messages the hub dropped (oversize or more than 1 per second per
    /// link). A count only: never an id, a name or a time.
    pub fn child_state_dropped(&self) -> u32 {
        self.child.dropped
    }

    /// The holder's stored name, cleaned, empty when none was given.
    pub(super) fn child_name(&self, id: LinkId) -> String {
        self.link(id)
            .map(|l| clean_device_name(l.parent_name()))
            .unwrap_or_default()
    }

    fn other_msg(
        &self,
        lease_holder: LinkId,
        id: u64,
        mode: ChildStateMode,
        lease_ms: u64,
        reason: Option<ChildStateReason>,
    ) -> DataMessage {
        DataMessage::ChildStateOther {
            id,
            mode,
            lease_ms: lease_ms.min(CHILD_STATE_STALE_MS),
            reason,
            name: self.child_name(lease_holder),
        }
    }

    /// A parent link handed over a child state message (already limited and checked by the link).
    pub(super) fn on_child_inbound(
        &mut self,
        from: LinkId,
        msg: ChildInbound,
        now: u64,
        out: &mut Vec<HubAction>,
    ) {
        match msg {
            ChildInbound::State {
                id,
                mode,
                lease_ms,
                reason,
            } => self.on_child_state(from, id, mode, lease_ms, reason, now, out),
            ChildInbound::Seen { id } => self.on_child_seen(from, id, out),
        }
    }

    #[allow(clippy::too_many_arguments)] // aihealth: one wire message, unpacked once
    fn on_child_state(
        &mut self,
        from: LinkId,
        id: u64,
        mode: ChildStateMode,
        lease_ms: u64,
        reason: Option<ChildStateReason>,
        now: u64,
        out: &mut Vec<HubAction>,
    ) {
        let holder = self.child.lease.as_ref().map(|l| l.holder);
        match mode {
            ChildStateMode::Visit | ChildStateMode::Stay => {
                if holder.is_some_and(|h| h != from) {
                    let other_name = holder.map(|h| self.child_name(h)).unwrap_or_default();
                    self.send_to(
                        from,
                        &DataMessage::ChildStateResult {
                            id,
                            delivered: false,
                            nobody_else: false,
                            held: true,
                            ask: false,
                            other_name,
                        },
                        out,
                    );
                    return;
                }
                // A repeated `stay` of the holder is its tap on the loud-child question.
                let tap = mode == ChildStateMode::Stay
                    && self
                        .child
                        .lease
                        .as_ref()
                        .is_some_and(|l| l.holder == from && l.mode == ChildStateMode::Stay);
                if tap {
                    self.child.loud.tapped(now);
                } else {
                    self.child.loud = LoudRule::default();
                }
                self.child.lease = Some(Lease {
                    holder: from,
                    id,
                    mode,
                    last_refresh: now,
                    confirmed: now,
                });
                self.child.holder_down_since = None;
                self.relay_start(from, id, mode, lease_ms, now, out);
            }
            ChildStateMode::Refresh if holder == Some(from) => {
                if let Some(lease) = self.child.lease.as_mut() {
                    lease.last_refresh = now;
                    lease.id = id;
                }
                let msg = self.other_msg(from, id, ChildStateMode::Refresh, lease_ms, None);
                for to in self.open_others(from) {
                    self.send_to(to, &msg, out);
                }
            }
            ChildStateMode::End if holder == Some(from) => {
                self.end_child_state(reason.unwrap_or(ChildStateReason::Ended), out);
            }
            _ => {}
        }
    }

    /// Tells the other parents of a start and waits for their `child_state_seen`.
    fn relay_start(
        &mut self,
        holder: LinkId,
        id: u64,
        mode: ChildStateMode,
        lease_ms: u64,
        now: u64,
        out: &mut Vec<HubAction>,
    ) {
        let others = self.open_others(holder);
        if others.is_empty() {
            self.child.delivery = None;
            self.send_to(
                holder,
                &DataMessage::ChildStateResult {
                    id,
                    delivered: false,
                    nobody_else: true,
                    held: false,
                    ask: false,
                    other_name: String::new(),
                },
                out,
            );
            return;
        }
        let msg = self.other_msg(holder, id, mode, lease_ms, None);
        for to in &others {
            self.send_to(*to, &msg, out);
            if let Some(synced) = self.child.synced.get_mut(usize::from(to.0)) {
                *synced = true;
            }
        }
        self.child.delivery = Some(Delivery {
            id,
            deadline: now.saturating_add(CHILD_STATE_SEEN_MS),
            awaiting: others,
        });
    }

    fn on_child_seen(&mut self, from: LinkId, id: u64, out: &mut Vec<HubAction>) {
        let Some(holder) = self.child.lease.as_ref().map(|l| l.holder) else {
            return;
        };
        let answered = self
            .child
            .delivery
            .as_ref()
            .is_some_and(|d| d.id == id && d.awaiting.contains(&from));
        if !answered {
            return;
        }
        self.child.delivery = None;
        let other_name = self.child_name(from);
        self.send_to(
            holder,
            &DataMessage::ChildStateResult {
                id,
                delivered: true,
                nobody_else: false,
                held: false,
                ask: false,
                other_name,
            },
            out,
        );
    }

    /// The lease is over: the other parents hear the end, the holder's pending start is moot.
    pub(super) fn end_child_state(&mut self, reason: ChildStateReason, out: &mut Vec<HubAction>) {
        let Some(lease) = self.child.lease.take() else {
            return;
        };
        self.child.delivery = None;
        self.child.holder_down_since = None;
        let msg = self.other_msg(lease.holder, lease.id, ChildStateMode::End, 0, Some(reason));
        for to in self.open_others(lease.holder) {
            self.send_to(to, &msg, out);
        }
    }

    /// Timeouts and the replay to a link that just opened; runs after every input.
    pub(super) fn settle_child_state(&mut self, now: u64, out: &mut Vec<HubAction>) {
        self.lapse_delivery(now, out);
        self.lapse_lease(now, out);
        self.run_loud_rule(now, out);
        self.replay_child_state(out);
    }

    /// The other parent did not answer within 5 s: it hears an end (`lost`), the holder hears
    /// "not reached".
    fn lapse_delivery(&mut self, now: u64, out: &mut Vec<HubAction>) {
        if !self
            .child
            .delivery
            .as_ref()
            .is_some_and(|d| now >= d.deadline)
        {
            return;
        }
        let Some(delivery) = self.child.delivery.take() else {
            return;
        };
        let Some(holder) = self.child_state_holder() else {
            return;
        };
        let end = self.other_msg(
            holder,
            delivery.id,
            ChildStateMode::End,
            0,
            Some(ChildStateReason::Lost),
        );
        for to in &delivery.awaiting {
            self.send_to(*to, &end, out);
        }
        self.send_to(
            holder,
            &DataMessage::ChildStateResult {
                id: delivery.id,
                delivered: false,
                nobody_else: false,
                held: false,
                ask: false,
                other_name: String::new(),
            },
            out,
        );
    }

    fn lapse_lease(&mut self, now: u64, out: &mut Vec<HubAction>) {
        let Some((holder, mode, last, confirmed)) = self
            .child
            .lease
            .as_ref()
            .map(|l| (l.holder, l.mode, l.last_refresh, l.confirmed))
        else {
            return;
        };
        if self.link(holder).is_none() {
            self.end_child_state(ChildStateReason::Lost, out);
            return;
        }
        if self.is_open(holder) {
            if self.child.holder_down_since.take().is_some()
                && let Some(lease) = self.child.lease.as_mut()
            {
                // The holder is back: the silence it kept while away does not count.
                lease.last_refresh = now;
            }
        } else {
            self.child.holder_down_since.get_or_insert(now);
        }
        let down_for = self
            .child
            .holder_down_since
            .map(|since| now.saturating_sub(since));
        let reason = if now.saturating_sub(confirmed) >= ceiling(mode) {
            Some(ChildStateReason::Unconfirmed)
        } else if down_for.is_some_and(|d| d >= CHILD_STATE_LOST_MS)
            || (down_for.is_none() && now.saturating_sub(last) >= CHILD_STATE_STALE_MS)
        {
            Some(ChildStateReason::Lost)
        } else {
            None
        };
        if let Some(reason) = reason {
            self.end_child_state(reason, out);
        }
    }

    /// A link that opened hears the state, or an explicit `none`; the holder sends its own.
    fn replay_child_state(&mut self, out: &mut Vec<HubAction>) {
        for i in 0..self.child.synced.len() {
            let Ok(n) = u8::try_from(i) else { continue };
            let id = LinkId(n);
            let open = self.is_open(id);
            let Some(synced) = self.child.synced.get_mut(i) else {
                continue;
            };
            if !open {
                *synced = false;
                continue;
            }
            if std::mem::replace(synced, true) {
                continue;
            }
            let msg = match self.child.lease.as_ref() {
                Some(l) if l.holder == id => continue,
                Some(l) => self.other_msg(l.holder, l.id, l.mode, CHILD_STATE_STALE_MS, None),
                None => DataMessage::ChildStateOther {
                    id: 0,
                    mode: ChildStateMode::None,
                    lease_ms: 0,
                    reason: None,
                    name: String::new(),
                },
            };
            self.send_to(id, &msg, out);
        }
    }
}
