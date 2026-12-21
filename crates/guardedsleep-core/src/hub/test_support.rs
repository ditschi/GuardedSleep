//! Test support of the hub tests: a hub with parents that are trusted, lost or only half proven,
//! and the small readers the tests share (see `link::test_support` for how a link gets there).

use super::*;
use crate::invite::InviteMailbox;
use crate::mailbox::MailboxKind;
use crate::pairing::encode_psk;
use crate::protocol::parse_data_message;

/// A link config of `role` for slot `i` (a hub takes baby links only; the tests that refuse a
/// parent link need the other role).
pub(super) fn role_link_config(role: Role, i: u8) -> LinkConfig {
    let mut c = LinkConfig::with_defaults(role, encode_psk(&[0x40 + i; 32]), &[8 + i; 32]);
    c.mailboxes = vec![InviteMailbox {
        kind: MailboxKind::Relay,
        url: "wss://relay.test".into(),
    }];
    c
}

pub(super) fn link_config(i: u8) -> LinkConfig {
    role_link_config(Role::Baby, i)
}

/// A hub of `n` baby links that is started at 0 (entropy 1).
/// A started hub of the two given links (entropy `entropy`), both pinned and trusted.
pub(super) fn trusted_pair(links: Vec<LinkConfig>, entropy: u64) -> BabyHub {
    let mut hub = BabyHub::new(HubConfig { links }).expect("a valid hub");
    hub.handle(0, HubInput::Start { entropy });
    for i in [0, 1] {
        pin(&mut hub, id(i));
        trust(&mut hub, id(i));
    }
    hub
}

pub(super) fn started_hub(n: u8) -> BabyHub {
    let links = (0..n).map(link_config).collect();
    let mut hub = BabyHub::new(HubConfig { links }).expect("a valid hub");
    hub.handle(0, HubInput::Start { entropy: 1 });
    hub
}

pub(super) fn id(i: u8) -> LinkId {
    LinkId(i)
}

fn member(hub: &mut BabyHub, link: LinkId) -> &mut Link {
    hub.links
        .get_mut(usize::from(link.0))
        .and_then(Option::as_mut)
        .expect("a live member")
}

/// Link `link`'s parent proves itself; the hub notices it with the next input.
pub(super) fn trust(hub: &mut BabyHub, link: LinkId) {
    member(hub, link).trust_for_test();
}

/// Link `link`'s parent announces `name` in a proven hello.
pub(super) fn announce(hub: &mut BabyHub, link: LinkId, name: &str) {
    member(hub, link).announce_name_for_test(name);
}

/// Link `link`'s trusted attempt dies.
pub(super) fn lose(hub: &mut BabyHub, link: LinkId) {
    member(hub, link).lose_for_test();
}

/// Link `link`'s parent secret is in the pin set.
pub(super) fn pin(hub: &mut BabyHub, link: LinkId) {
    member(hub, link).pin_for_test();
}

/// A sender that cannot show the pin reaches link `link`.
pub(super) fn unknown_parent(hub: &mut BabyHub, link: LinkId) {
    member(hub, link).unknown_parent_for_test();
}

/// Link `link`'s attempt verified, its parent did not prove itself.
pub(super) fn verify_only(hub: &mut BabyHub, link: LinkId) {
    member(hub, link).verify_without_proof_for_test();
}

/// A tick at `now` that finds every attempt alive (nobody sends heartbeats in these tests).
pub(super) fn tick(hub: &mut BabyHub, now: u64) -> Vec<HubAction> {
    for link in hub.links.iter_mut().flatten() {
        link.keep_alive_for_test(now);
    }
    hub.handle(now, HubInput::Tick)
}

pub(super) fn events(actions: &[HubAction]) -> Vec<&HubEvent> {
    actions
        .iter()
        .filter_map(|a| match a {
            HubAction::Emit { event } => Some(event),
            _ => None,
        })
        .collect()
}

pub(super) fn of_link(actions: &[HubAction], link: LinkId) -> Vec<&LinkAction> {
    actions
        .iter()
        .filter_map(|a| match a {
            HubAction::Link { link: l, action } if *l == link => Some(action),
            _ => None,
        })
        .collect()
}

/// The messages the hub sent to link `link`'s parent in `actions`.
pub(super) fn sent(actions: &[HubAction], link: LinkId) -> Vec<DataMessage> {
    of_link(actions, link)
        .into_iter()
        .filter_map(|a| match a {
            LinkAction::SendData { text, .. } => parse_data_message(text),
            _ => None,
        })
        .collect()
}

pub(super) fn state_of_link(hub: &BabyHub, link: LinkId) -> Option<HubLinkState> {
    hub.status()?
        .links
        .iter()
        .find(|l| l.link == link)
        .map(|l| l.state)
}

/// Two links: A trusted at 1 s, B never trusted and released once the join window is over.
pub(super) fn hub_with_b_released() -> BabyHub {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    tick(&mut hub, 1_000 + JOIN_WINDOW_MS);
    hub
}

pub(super) fn member_mut(hub: &mut BabyHub, link: LinkId) -> &mut Link {
    member(hub, link)
}

pub(super) fn released(actions: &[HubAction], link: LinkId) -> Option<Option<ReleaseReason>> {
    events(actions).into_iter().find_map(|e| match e {
        HubEvent::LinkReleased { link: l, reason } if *l == link => Some(*reason),
        _ => None,
    })
}

/// The scenario clock of the re-report tests starts here, after the hub's own set-up.
pub(super) const BASE: u64 = 2_000;

/// A hub of `parents` trusted parents with threshold 0.01, hold 5 s and window 30 s.
pub(super) fn trusted_hub_with_gate(parents: u8) -> BabyHub {
    let mut hub = started_hub(parents);
    for i in 0..parents {
        pin(&mut hub, id(i));
        trust(&mut hub, id(i));
    }
    tick(&mut hub, 1_000);
    hub.handle(
        1_000,
        HubInput::Shared {
            input: crate::link::LinkInput::SetNoiseGate {
                threshold: 0.01,
                hold_ms: 5_000,
                window_ms: Some(30_000),
            },
        },
    );
    hub
}
