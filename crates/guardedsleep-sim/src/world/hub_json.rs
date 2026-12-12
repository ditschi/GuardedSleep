//! The trace record of a hub event.

use guardedsleep_core::hub::HubEvent;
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
        HubEvent::InviteNeeded { by } => json!({"type": "hub_invite_needed", "by": by.0}),
        HubEvent::InviteEnded { link, added } => {
            json!({"type": "hub_invite_ended", "link": link.0, "added": added})
        }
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
