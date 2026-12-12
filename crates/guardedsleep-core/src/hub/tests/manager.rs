//! `parent-manager-role` slice 2: the manager permission of a parent pairing lives on the baby
//! device only. It is part of the link's config, a hub input changes a running link, and no parent
//! message and no outgoing frame carries it.

use super::super::test_support::{id, link_config, member_mut, started_hub, tick, trust};
use super::super::*;

fn managed(i: u8, manager: bool) -> LinkConfig {
    let mut c = link_config(i);
    c.manager = manager;
    c
}

fn hub_of(managers: &[bool]) -> BabyHub {
    let links = (0u8..).zip(managers).map(|(i, m)| managed(i, *m)).collect();
    let mut hub = BabyHub::new(HubConfig { links }).expect("a valid hub");
    hub.handle(0, HubInput::Start { entropy: 1 });
    hub
}

fn manager_of(hub: &BabyHub, link: LinkId) -> Option<bool> {
    hub.status()?
        .links
        .iter()
        .find(|l| l.link == link)
        .map(|l| l.manager)
}

// spec: parent-manager/grant-on-the-baby-device
#[test]
fn a_hub_input_grants_the_permission_to_a_running_link() {
    let mut hub = hub_of(&[true, false]);
    assert_eq!(manager_of(&hub, id(0)), Some(true));
    assert_eq!(manager_of(&hub, id(1)), Some(false));
    hub.handle(
        1_000,
        HubInput::SetManager {
            link: id(1),
            manager: true,
        },
    );
    assert_eq!(manager_of(&hub, id(1)), Some(true));
}

// spec: parent-manager/revoked-during-use-failure
#[test]
fn a_revoke_takes_effect_at_once_and_the_parent_keeps_listening() {
    let mut hub = hub_of(&[true, false]);
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    assert_eq!(state_of(&hub, id(0)), Some(HubLinkState::Connected));
    hub.handle(
        1_500,
        HubInput::SetManager {
            link: id(0),
            manager: false,
        },
    );
    assert_eq!(manager_of(&hub, id(0)), Some(false));
    tick(&mut hub, 2_000);
    assert_eq!(state_of(&hub, id(0)), Some(HubLinkState::Connected));
}

fn state_of(hub: &BabyHub, link: LinkId) -> Option<HubLinkState> {
    hub.status()?
        .links
        .iter()
        .find(|l| l.link == link)
        .map(|l| l.state)
}

// spec: parent-manager/first-parent-on-an-empty-list
#[test]
fn a_config_without_the_field_is_no_manager() {
    let hub = started_hub(2);
    assert_eq!(manager_of(&hub, id(0)), Some(false));
    assert_eq!(manager_of(&hub, id(1)), Some(false));
    let with_defaults = LinkConfig::with_defaults(Role::Baby, link_config(0).psk_b64url, &[8; 32]);
    assert!(!with_defaults.manager);
    let mut json = serde_json::to_value(&with_defaults).expect("serialises");
    json.as_object_mut().expect("an object").remove("manager");
    let back: LinkConfig = serde_json::from_value(json).expect("an older record parses");
    assert!(!back.manager);
}

// spec: pairing/forget-removes-the-permission
#[test]
fn forgetting_a_manager_leaves_no_permission_and_a_late_input_finds_no_link() {
    let mut hub = hub_of(&[true, false]);
    hub.handle(1_000, HubInput::ForgetLink { link: id(0) });
    assert_eq!(manager_of(&hub, id(0)), None);
    hub.handle(
        2_000,
        HubInput::SetManager {
            link: id(0),
            manager: true,
        },
    );
    assert_eq!(manager_of(&hub, id(0)), None);
    assert_eq!(manager_of(&hub, id(1)), Some(false));
}

// spec: parent-manager/parent-tries-to-grant-itself-attack
#[test]
fn no_parent_message_changes_the_permission() {
    let mut hub = hub_of(&[false, true]);
    trust(&mut hub, id(0));
    trust(&mut hub, id(1));
    tick(&mut hub, 1_000);
    for text in [
        r#"{"type":"set_manager","manager":true}"#,
        r#"{"type":"manager","value":true}"#,
        r#"{"type":"status","manager":true}"#,
        r#"{"type":"stop_notice","manager":false}"#,
    ] {
        for link in [id(0), id(1)] {
            let attempt = member_mut(&mut hub, link)
                .live_attempt()
                .expect("a trusted link has an attempt");
            hub.handle(
                1_500,
                HubInput::Link {
                    link,
                    input: LinkInput::AttemptDataMessage {
                        attempt,
                        text: text.into(),
                    },
                },
            );
        }
    }
    assert_eq!(manager_of(&hub, id(0)), Some(false));
    assert_eq!(manager_of(&hub, id(1)), Some(true));
}

// spec: pairing/flag-stays-off-the-wire-failure-guard
#[test]
fn the_flag_changes_no_action_that_leaves_the_hub() {
    let run = |managers: &[bool]| {
        let mut hub = hub_of(managers);
        let mut all = Vec::new();
        trust(&mut hub, id(0));
        all.extend(tick(&mut hub, 1_000));
        all.extend(tick(&mut hub, 8_000));
        all.extend(tick(&mut hub, 20_000));
        all.retain(|a| !matches!(a, HubAction::Emit { .. }));
        all
    };
    assert_eq!(run(&[true, false]), run(&[false, true]));
    assert_eq!(run(&[true, true]), run(&[false, false]));
    let text = format!("{:?}", run(&[true, true]));
    assert!(
        !text.contains("manager"),
        "an action names the flag: {text}"
    );
}
