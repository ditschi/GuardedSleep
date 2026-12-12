//! Manage places (`parent-manager-role`): what the baby unit does when a manager asks for the
//! list of parent devices or removes an offline one. The decision lives here once; the platform
//! only relays the messages and deletes the pairing that `HubEvent::ParentRemoved` names.

use super::grace::PARENT_GRACE_MS;
use super::tombstone::Removal;
use super::{BabyHub, HubAction, HubEvent, LinkId};
use crate::link::ManageAsk;
use crate::protocol::{
    DataMessage, MAX_MANAGE_CHANGES, MAX_MANAGED_PLACES, ManageOutcome, ManagedPlace,
};

/// Who asked, and when (the hub's clock).
#[derive(Clone, Copy)]
struct Asker {
    link: LinkId,
    now: u64,
}

impl BabyHub {
    /// The id of `link`'s place on the wire. A random value of this run, mixed one way from the
    /// run's entropy and the link index: never derived from the PSK, the room id or a secret,
    /// and not stable across runs.
    pub fn place_id(&self, link: LinkId) -> Option<u32> {
        self.link(link)?;
        let mut x = self.entropy ^ u64::from(link.0).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        u32::try_from(x & 0xFFFF_FFFF).ok()
    }

    /// The requests a trusted manager link `from` made since the last input.
    pub(super) fn on_manage_asks(
        &mut self,
        from: LinkId,
        asks: &[ManageAsk],
        now: u64,
        out: &mut Vec<HubAction>,
    ) {
        let who = Asker { link: from, now };
        for ask in asks {
            match *ask {
                ManageAsk::List => self.send_places(who, out),
                ManageAsk::Invite => self.on_invite_request(from, out),
                ManageAsk::InviteCancel => self.on_invite_answer(from, None, now, out),
                ManageAsk::InviteConfirm { accept } => {
                    self.on_invite_answer(from, Some(accept), now, out);
                }
                ManageAsk::Remove { id } => {
                    let outcome = self.remove_place(who, id, out);
                    self.send_to(from, &DataMessage::ManageResult { id, outcome }, out);
                    self.send_places(who, out);
                }
            }
        }
    }

    fn send_places(&self, who: Asker, out: &mut Vec<HubAction>) {
        let places = (0..self.links.len())
            .filter_map(|i| u8::try_from(i).ok().map(LinkId))
            .filter_map(|l| self.place_of(who, l))
            .take(MAX_MANAGED_PLACES)
            .collect();
        let connected = (0..self.links.len())
            .filter_map(|i| u8::try_from(i).ok().map(LinkId))
            .filter(|l| self.is_open(*l))
            .count();
        let msg = DataMessage::ManagePlaces {
            places,
            connected: u8::try_from(connected).unwrap_or(u8::MAX),
            changes_left: MAX_MANAGE_CHANGES.saturating_sub(self.manage_changes),
        };
        self.send_to(who.link, &msg, out);
    }

    fn place_of(&self, who: Asker, l: LinkId) -> Option<ManagedPlace> {
        let link = self.live(l)?;
        Some(ManagedPlace {
            id: self.place_id(l)?,
            name: link.parent_name().to_owned(),
            connected: self.is_open(l),
            manager: link.is_manager(),
            you: l == who.link,
            removable: self.removable(who, l),
        })
    }

    /// Whether `from` may remove `target` right now (the budget aside): an offline non-manager
    /// that no claim and no grace window still depends on.
    fn removable(&self, who: Asker, target: LinkId) -> bool {
        let Some(link) = self.live(target) else {
            return false;
        };
        let in_grace = self
            .grace
            .down_since(target)
            .is_some_and(|since| who.now.saturating_sub(since) < PARENT_GRACE_MS);
        let claims = self.claim.is_some_and(|c| c.claimer == target);
        target != who.link && !link.is_manager() && !self.is_open(target) && !in_grace && !claims
    }

    fn remove_place(&mut self, who: Asker, id: u32, out: &mut Vec<HubAction>) -> ManageOutcome {
        let target = (0..self.links.len())
            .filter_map(|i| u8::try_from(i).ok().map(LinkId))
            .find(|l| self.place_id(*l) == Some(id));
        let Some(target) = target.filter(|t| self.removable(who, *t)) else {
            return ManageOutcome::OnlyBabyDevice;
        };
        if self.manage_changes >= MAX_MANAGE_CHANGES {
            return ManageOutcome::NoMoreChanges;
        }
        self.manage_changes += 1;
        // The tombstone needs a wall clock to expire; without one the pairing is simply dropped.
        match self.wall_now_s(who.now) {
            Some(at_s) => {
                let when = Removal { at_s, now: who.now };
                self.keep_tombstone(target, when, out);
            }
            None => self.drop_link(target, who.now, out),
        }
        out.push(HubAction::Emit {
            event: HubEvent::ParentRemoved { link: target },
        });
        ManageOutcome::Removed
    }
}
