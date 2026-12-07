//! The baby hub of `multi-parent-pairings`, slice a: two parent pairings run as two links under
//! one sans-IO hub. The rules between the links (grace, release, shared noise gate, audio per
//! link) run end to end in the simulation (`guardedsleep-sim`, scenarios `multi-parent-*`).

mod common;

use common::{PSK_A, PSK_B, cfg};
use guardedsleep_core::hub::{BabyHub, HubAction, HubConfig, HubInput, LinkId};
use guardedsleep_core::link::LinkAction;
use guardedsleep_core::protocol::Role;

fn two_pairings() -> HubConfig {
    let mut b = cfg(Role::Baby, &PSK_B);
    b.seed = vec![8; 32];
    HubConfig {
        links: vec![cfg(Role::Baby, &PSK_A), b],
    }
}

fn opened_links(actions: &[HubAction]) -> Vec<LinkId> {
    let mut ids: Vec<LinkId> = actions
        .iter()
        .filter_map(|a| match a {
            HubAction::Link {
                link,
                action: LinkAction::OpenMailbox { .. },
            } => Some(*link),
            _ => None,
        })
        .collect();
    ids.dedup();
    ids
}

// spec: link-supervision/two-parent-pairings
#[test]
fn two_parent_pairings_get_a_link_each_with_its_own_room_and_mailboxes() {
    let mut hub = BabyHub::new(two_pairings()).expect("two pairings are a valid hub");
    let actions = hub.handle(0, HubInput::Start { entropy: 1 });
    assert_eq!(hub.link_count(), 2, "one link per parent pairing");
    assert_eq!(
        opened_links(&actions),
        vec![LinkId(0), LinkId(1)],
        "each link opens its own mailboxes"
    );
    let (a, b) = (hub.room_id(LinkId(0)), hub.room_id(LinkId(1)));
    assert!(a.is_some() && b.is_some(), "both links have a room");
    assert_ne!(a, b, "each pairing has its own room");
}

// spec: pairing/third-parent-device
#[test]
fn monitoring_starts_with_the_two_saved_pairings_whatever_was_asked_for_a_third() {
    // The pairing store refuses a third invite (Kotlin `RolePairingsTest`); the hub the platform
    // builds from the two saved pairings never fails the start.
    let mut hub = BabyHub::new(two_pairings()).expect("the constructor never fails the start");
    let actions = hub.handle(0, HubInput::Start { entropy: 2 });
    assert_eq!(hub.link_count(), 2);
    assert_eq!(
        opened_links(&actions).len(),
        2,
        "both pairings are monitored"
    );
}

// Guard (slice c, "Rejoin limits"): with no released link a rejoin request does nothing.
#[test]
fn a_rejoin_request_without_a_released_link_does_nothing() {
    let mut hub = BabyHub::new(two_pairings()).expect("two pairings are a valid hub");
    hub.handle(0, HubInput::Start { entropy: 3 });
    let actions = hub.handle(5_000, HubInput::ReopenJoin);
    let link_actions: Vec<&HubAction> = actions
        .iter()
        .filter(|a| !matches!(a, HubAction::Emit { .. }))
        .collect();
    assert!(
        link_actions.is_empty(),
        "nothing is released, so nothing opens: {link_actions:?}"
    );
}
