//! The trace record of a hub event.

use guardedsleep_core::hub::{HubEvent, Inviter};
use serde_json::{Value, json};

/// The trace record of a hub event.
pub(super) fn hub_event_json(event: &HubEvent) -> Value {
    match event {
        HubEvent::Status { status } => json!({"type": "hub_status", "status": {
            "connected": status.connected, "total": status.total,
            "link_states": status.links.iter()
                .map(|l| (l.link.0.to_string(), json!(l.state)))
                .collect::<serde_json::Map<String, Value>>()}}),
        HubEvent::LinkReleased { link, .. }
        | HubEvent::LinkForgotten { link }
        | HubEvent::ParentRemoved { link }
        | HubEvent::TombstoneKept { link, .. }
        | HubEvent::ForgetRefused { link }
        | HubEvent::InviteOpened { link } => json!({"type": link_kind(event), "link": link.0}),
        HubEvent::TombstoneEnded { link, reason } => {
            json!({"type": "hub_tombstone_ended", "link": link.0, "reason": reason})
        }
        HubEvent::InviteNeeded { .. }
        | HubEvent::LocalInviteOffer { .. }
        | HubEvent::LocalInviteJoined { .. }
        | HubEvent::LocalInviteEnded { .. }
        | HubEvent::InviteEnded { .. } => invite_event_json(event),
        HubEvent::Resume { links } => json!({"type": "hub_resume", "links": links.iter()
            .map(|r| json!({"in_grace": r.in_grace, "trusted_in_session": r.trusted_in_session}))
            .collect::<Vec<Value>>()}),
    }
}

/// The trace type of the events that carry only a link.
fn link_kind(event: &HubEvent) -> &'static str {
    match event {
        HubEvent::LinkReleased { .. } => "hub_link_released",
        HubEvent::LinkForgotten { .. } => "hub_link_forgotten",
        HubEvent::ParentRemoved { .. } => "hub_parent_removed",
        HubEvent::TombstoneKept { .. } => "hub_tombstone_kept",
        HubEvent::ForgetRefused { .. } => "hub_forget_refused",
        _ => "hub_invite_opened",
    }
}

/// The trace record of the invite events (a parent's and the baby unit's own).
fn invite_event_json(event: &HubEvent) -> Value {
    match event {
        HubEvent::InviteNeeded { by } => {
            let by = match by {
                Inviter::Parent(link) => json!(link.0),
                Inviter::BabyUnit => json!("baby_unit"),
            };
            json!({"type": "hub_invite_needed", "by": by})
        }
        HubEvent::LocalInviteOffer { deadline_ms, .. } => {
            json!({"type": "hub_local_invite_offer", "deadline_ms": deadline_ms})
        }
        HubEvent::LocalInviteJoined { deadline_ms, .. } => {
            json!({"type": "hub_local_invite_joined", "deadline_ms": deadline_ms})
        }
        HubEvent::LocalInviteEnded { reason } => {
            json!({"type": "hub_local_invite_ended", "reason": format!("{reason:?}")})
        }
        HubEvent::InviteEnded { link, added } => {
            json!({"type": "hub_invite_ended", "link": link.0, "added": added})
        }
        _ => json!({"type": "hub_event"}),
    }
}
