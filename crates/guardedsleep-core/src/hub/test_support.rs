//! Test support of the hub tests: a hub with parents that are trusted, lost or only half proven,
//! and the small readers the tests share (see `link::test_support` for how a link gets there).

use super::*;
use crate::invite::InviteMailbox;
use crate::mailbox::MailboxKind;
use crate::pairing::encode_psk;

fn link_config(i: u8) -> LinkConfig {
    let mut c = LinkConfig::with_defaults(Role::Baby, encode_psk(&[0x40 + i; 32]), &[8 + i; 32]);
    c.mailboxes = vec![InviteMailbox {
        kind: MailboxKind::Relay,
        url: "wss://relay.test".into(),
    }];
    c
}

/// A hub of `n` baby links that is started at 0 (entropy 1).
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

/// Link `link`'s trusted attempt dies.
pub(super) fn lose(hub: &mut BabyHub, link: LinkId) {
    member(hub, link).lose_for_test();
}

/// Link `link`'s attempt verified, its parent did not prove itself.
pub(super) fn verify_only(hub: &mut BabyHub, link: LinkId) {
    member(hub, link).verify_without_proof_for_test();
}

pub(super) fn tick(hub: &mut BabyHub, now: u64) -> Vec<HubAction> {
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

pub(super) fn state_of_link(hub: &BabyHub, link: LinkId) -> Option<HubLinkState> {
    hub.status()?
        .links
        .iter()
        .find(|l| l.link == link)
        .map(|l| l.state)
}
