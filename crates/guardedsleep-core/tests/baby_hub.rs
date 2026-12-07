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

fn loud_event(hub: &mut BabyHub, at: u64) -> guardedsleep_core::protocol::NoiseEventRef {
    hub.handle(at, HubInput::AudioLevel { rms: 0.01 });
    for step in 1..=20 {
        hub.handle(at + step * 100, HubInput::AudioLevel { rms: 0.9 });
    }
    hub.current_event()
        .expect("a loud room makes a noise event")
}

// spec: link-supervision/same-event-on-both-parents
// The ids of a run are numbered by one counter under that run's nonce, and a restart draws
// another nonce, so an id never repeats across restarts ("Shared noise gate and event ids").
#[test]
fn event_ids_carry_a_nonce_of_each_start_and_never_repeat_across_restarts() {
    let mut hub = BabyHub::new(two_pairings()).expect("two pairings are a valid hub");
    hub.handle(0, HubInput::Start { entropy: 3 });
    let first = loud_event(&mut hub, 10_000);
    hub.handle(60_000, HubInput::Stop);
    hub.handle(70_000, HubInput::Start { entropy: 4 });
    let second = loud_event(&mut hub, 80_000);
    assert_eq!(first.seq, second.seq, "each run counts from its own start");
    assert_ne!(first.nonce, second.nonce, "a restart draws another nonce");
}

// spec: link-supervision/same-event-on-both-parents
// One gate for the hub: a link that starts while the room is already loud joins the open event
// with its id; it neither opens an event of its own later nor has none.
#[test]
fn a_link_that_starts_while_the_room_is_loud_gets_the_open_event_id() {
    use guardedsleep_core::hub::LinkResume;
    let mut hub = BabyHub::new(two_pairings()).expect("two pairings are a valid hub");
    // A resumes in its grace period; B was trusted and released, so its probe opens it at
    // the start and again 10 minutes later.
    hub.set_resume(&[
        LinkResume {
            in_grace: true,
            trusted_in_session: true,
        },
        LinkResume {
            in_grace: false,
            trusted_in_session: true,
        },
    ]);
    hub.handle(0, HubInput::Start { entropy: 3 });
    let mut now = 590_000;
    hub.handle(now, HubInput::AudioLevel { rms: 0.01 });
    let probe_at = 600_000;
    while now < probe_at {
        now += 100;
        hub.handle(now, HubInput::AudioLevel { rms: 0.9 });
    }
    let open = hub.link_event(LinkId(0)).expect("A's gate opened an event");
    assert_eq!(
        hub.link_event(LinkId(1)),
        Some(open),
        "B started mid-noise and shares A's open event"
    );
}
