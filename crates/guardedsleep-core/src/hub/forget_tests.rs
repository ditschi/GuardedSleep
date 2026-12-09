//! `baby-hub-five-parents` slice 6.1: forgetting a parent link that is not connected (design
//! section 5). The trusted cases run end to end in `guardedsleep-sim` (`forget-*` scenarios);
//! here the hub is driven without parents, so every link is waiting or released.

use super::*;
use crate::invite::InviteMailbox;
use crate::mailbox::MailboxKind;
use crate::pairing::encode_psk;

fn link_config(role: Role, i: u8) -> LinkConfig {
    let mut c = LinkConfig::with_defaults(role, encode_psk(&[0x40 + i; 32]), &[8 + i; 32]);
    c.mailboxes = vec![InviteMailbox {
        kind: MailboxKind::Relay,
        url: "wss://relay.test".into(),
    }];
    c
}

fn hub(n: u8) -> BabyHub {
    let links = (0..n).map(|i| link_config(Role::Baby, i)).collect();
    BabyHub::new(HubConfig { links }).expect("a valid hub")
}

#[test]
fn a_hub_takes_one_to_five_baby_links_only() {
    let n = MAX_SAVED_PARENT_LINKS as u8;
    let _ = hub(n);
    let six = (0..=n).map(|i| link_config(Role::Baby, i)).collect();
    assert!(matches!(
        BabyHub::new(HubConfig { links: six }),
        Err(ConfigError::InvalidHub)
    ));
    let with_parent = vec![link_config(Role::Baby, 0), link_config(Role::Parent, 1)];
    assert!(matches!(
        BabyHub::new(HubConfig { links: with_parent }),
        Err(ConfigError::InvalidHub)
    ));
}

fn events(actions: &[HubAction]) -> Vec<&HubEvent> {
    actions
        .iter()
        .filter_map(|a| match a {
            HubAction::Emit { event } => Some(event),
            _ => None,
        })
        .collect()
}

fn of_link(actions: &[HubAction], id: LinkId) -> Vec<&LinkAction> {
    actions
        .iter()
        .filter_map(|a| match a {
            HubAction::Link { link, action } if *link == id => Some(action),
            _ => None,
        })
        .collect()
}

fn assert_closed_for_good(actions: &[HubAction], id: LinkId) {
    let evs = events(actions);
    assert!(
        evs.contains(&&HubEvent::LinkForgotten { link: id }),
        "LinkForgotten is emitted: {evs:?}"
    );
    assert!(!evs.contains(&&HubEvent::ForgetRefused { link: id }));
    let acts = of_link(actions, id);
    assert!(
        acts.iter()
            .any(|a| matches!(a, LinkAction::CloseMailbox { .. })),
        "the mailboxes close: {acts:?}"
    );
    assert!(
        !acts
            .iter()
            .any(|a| matches!(a, LinkAction::SendData { .. })),
        "no stop notice: {acts:?}"
    );
}

// spec: link-supervision/forget-b-while-a-keeps-listening
#[test]
fn a_waiting_link_is_forgotten_for_good_and_the_others_keep_their_ids() {
    let mut h = hub(3);
    h.handle(0, HubInput::Start { entropy: 1 });
    let room_c = h.room_id(LinkId(2)).map(str::to_owned);
    let actions = h.handle(60_000, HubInput::ForgetLink { link: LinkId(1) });
    assert_closed_for_good(&actions, LinkId(1));
    assert!(h.holds_link(LinkId(0)) && h.holds_link(LinkId(2)));
    assert!(!h.holds_link(LinkId(1)), "a forgotten member holds no Link");
    assert_eq!(
        h.room_id(LinkId(2)).map(str::to_owned),
        room_c,
        "ids are stable"
    );
    assert_eq!(
        h.status().map(|s| s.total),
        Some(2),
        "the tombstone is not counted"
    );
}

// spec: link-supervision/forget-b-while-a-keeps-listening
#[test]
fn a_released_link_is_forgotten_for_good() {
    let mut h = hub(2);
    h.handle(0, HubInput::Start { entropy: 1 });
    // Nobody joined: both links are released after the join window.
    h.handle(JOIN_WINDOW_MS + 5_000, HubInput::Tick);
    let actions = h.handle(
        JOIN_WINDOW_MS + 6_000,
        HubInput::ForgetLink { link: LinkId(1) },
    );
    assert!(!h.holds_link(LinkId(1)));
    let evs = events(&actions);
    assert!(
        evs.contains(&&HubEvent::LinkForgotten { link: LinkId(1) }),
        "{evs:?}"
    );
    assert!(
        !of_link(&actions, LinkId(1))
            .iter()
            .any(|a| matches!(a, LinkAction::SendData { .. }))
    );
}

// spec: link-supervision/forgotten-parent-can-no-longer-connect-failure
#[test]
fn a_forgotten_member_is_skipped_by_every_fan_out_and_never_reopened() {
    let mut h = hub(3);
    h.handle(0, HubInput::Start { entropy: 1 });
    h.handle(1_000, HubInput::ForgetLink { link: LinkId(1) });
    let gone = LinkId(1);
    let inputs = [
        HubInput::Tick,
        HubInput::AudioLevel { rms: 0.5 },
        HubInput::Shared {
            input: LinkInput::WallClock { unix_s: 5 },
        },
        HubInput::Link {
            link: gone,
            input: LinkInput::Tick,
        },
        HubInput::ReopenJoin,
    ];
    for (i, input) in inputs.into_iter().enumerate() {
        let now = 2_000 + 1_000 * i as u64;
        let actions = h.handle(now, input);
        assert!(
            of_link(&actions, gone).is_empty(),
            "input {i} reached the forgotten member: {actions:?}"
        );
        assert!(!h.holds_link(gone));
    }
    // Past the join window and a restart of the session: still not reopened.
    let actions = h.handle(JOIN_WINDOW_MS + 10_000, HubInput::Tick);
    assert!(of_link(&actions, gone).is_empty());
    h.handle(JOIN_WINDOW_MS + 11_000, HubInput::Stop);
    let actions = h.handle(JOIN_WINDOW_MS + 12_000, HubInput::Start { entropy: 2 });
    assert!(
        of_link(&actions, gone).is_empty(),
        "a start never reopens a forgotten link"
    );
}
