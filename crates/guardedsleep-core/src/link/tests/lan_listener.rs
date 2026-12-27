//! The mailbox set around the baby's own LAN listener entry: one LAN entry of the listener, the
//! set capped at six, and the parent's merge dropping the stale address.
// aihealth: disable=primitive_obsession -- the helpers take addresses, clock readings in ms and mailbox ids, as the inputs they feed do

use super::common::*;
use crate::invite::{InviteMailbox, MAX_MAILBOXES};
use crate::link::*;
use crate::mailbox::{MailboxKind, MailboxState};
use crate::protocol::Role;
use serde_json::json;

fn lan(url: &str) -> InviteMailbox {
    InviteMailbox {
        kind: MailboxKind::Lan,
        url: url.into(),
    }
}

#[test]
fn the_parent_drops_the_stale_lan_entry_when_the_baby_sends_its_new_one() {
    let mut c = cfg(Role::Parent);
    c.mailboxes = vec![relay("wss://relay.test"), lan("ws://192.168.1.20:8787")];
    let mut l = Link::new(c).unwrap();
    let mut out = Vec::new();
    l.on_mailbox_update(
        &[lan("ws://192.168.1.77:8787"), relay("wss://relay.test")],
        &mut out,
    );
    assert_eq!(
        l.cfg.mailboxes,
        vec![lan("ws://192.168.1.77:8787"), relay("wss://relay.test")]
    );
}

/// A started baby with `mailboxes` that was told its listener is at 192.168.1.20:8787.
fn listening_baby(mailboxes: Vec<InviteMailbox>) -> Link {
    let mut l = started_baby(mailboxes);
    l.handle(1, listener_at("192.168.1.20", false));
    l
}

#[test]
fn a_full_set_keeps_the_listener_and_drops_the_last_entry() {
    let full = (0..MAX_MAILBOXES)
        .map(|i| relay(&format!("wss://r{i}.test")))
        .collect();
    let set = listening_baby(full).update_set();
    assert_eq!(set.len(), MAX_MAILBOXES);
    assert_eq!(set[0], lan("ws://192.168.1.20:8787"));
    assert_eq!(set[MAX_MAILBOXES - 1], relay("wss://r4.test"));
}

#[test]
fn the_same_address_twice_is_one_entry() {
    let set = listening_baby(vec![lan("ws://192.168.1.20:8787")]).update_set();
    assert_eq!(set, vec![lan("ws://192.168.1.20:8787")]);
}

const OWN: &str = "ws://192.168.1.20:8787";
const MOVED: &str = "ws://192.168.1.77:8787";

/// The listener of the baby at `ip`, with or without a path into it.
fn listener_at(ip: &str, join: bool) -> LinkInput {
    LinkInput::LanListener {
        host: ip.into(),
        port: 8787,
        join,
    }
}

fn started_baby(mailboxes: Vec<InviteMailbox>) -> Link {
    let mut c = cfg(Role::Baby);
    c.mailboxes = mailboxes;
    let mut l = Link::new(c).unwrap();
    l.handle(0, LinkInput::Start { entropy: 1 });
    l
}

/// Feeds `input` at `now` and lets one more second pass: every address that was opened.
fn opens_after(l: &mut Link, now: u64, input: LinkInput) -> Vec<String> {
    let mut actions = l.handle(now, input);
    actions.extend(l.handle(now + 1_000, LinkInput::Tick));
    opened(&actions)
}

/// The id of the mailbox of `url`.
fn mailbox_of(l: &Link, url: &str) -> u32 {
    let found: Vec<u32> =
        l.mb.relays
            .iter()
            .filter(|m| m.url == url)
            .map(|m| m.id)
            .collect();
    assert_eq!(found.len(), 1, "one mailbox for {url}");
    found[0]
}

/// The socket of mailbox `id` opens and the listener admits the baby.
fn admit(l: &mut Link, now: u64, id: u32) {
    l.handle(now, LinkInput::MailboxOpened { id });
    frame(
        l,
        at(now),
        id,
        json!({"type":"challenge","nonce":"AAAAAAAAAAAAAAAAAAAAAA"}),
    );
    frame(l, at(now), id, json!({"type":"welcome","clientId":"own"}));
    assert_eq!(
        l.mb.get(id).map(|m| m.state),
        Some(MailboxState::Joined),
        "admitted on its own listener"
    );
}

/// A baby admitted on its own listener at [`OWN`], with the id of that mailbox.
fn baby_on_own_listener() -> (Link, u32) {
    let mut l = started_baby(vec![relay("wss://relay.test")]);
    let opens = opens_after(&mut l, 1, listener_at("192.168.1.20", true));
    assert_eq!(opens, [OWN]);
    let id = mailbox_of(&l, OWN);
    admit(&mut l, 2_000, id);
    (l, id)
}

#[test]
fn a_configured_entry_of_the_own_address_is_the_one_own_mailbox() {
    // spec: offline-lan/both-units-meet-on-the-baby-s-listener
    let mut l = started_baby(vec![relay("wss://relay.test"), lan(OWN)]);
    l.handle(1, listener_at("192.168.1.20", true));
    let id = mailbox_of(&l, OWN);
    assert_ne!(
        l.mb.get(id).map(|m| m.state),
        Some(MailboxState::Closed),
        "it is opened, not refused as our own address"
    );
}

#[test]
fn the_own_mailbox_moves_with_the_listener_and_keeps_its_id() {
    // spec: offline-lan/own-listener-moves-to-a-new-address
    let (mut l, id) = baby_on_own_listener();
    let moved = l.handle(3_000, listener_at("192.168.1.77", true));
    assert!(
        moved.contains(&LinkAction::CloseMailbox { id }),
        "{moved:?}"
    );
    let mut actions = moved;
    actions.extend(l.handle(4_000, LinkInput::Tick));
    assert_eq!(opened(&actions), [MOVED]);
    assert_eq!(mailbox_of(&l, MOVED), id, "the own slot is reused");
    assert_eq!(l.mb.relays.len(), 2, "no entry is left behind");
    assert!(!opens_after(&mut l, 60_000, LinkInput::Tick).contains(&OWN.to_owned()));
}

#[test]
fn a_stopped_listener_is_left_and_not_joined_again_until_it_is_back() {
    // spec: offline-lan/own-listener-stops
    let (mut l, id) = baby_on_own_listener();
    let stopped = l.handle(3_000, LinkInput::LanListenerStopped);
    assert!(
        stopped.contains(&LinkAction::CloseMailbox { id }),
        "{stopped:?}"
    );
    for now in (4_000..600_000).step_by(1_000) {
        let out = l.handle(now, LinkInput::Tick);
        assert!(!opened(&out).contains(&OWN.to_owned()), "at {now}");
    }
    assert!(
        opens_after(&mut l, 600_000, listener_at("192.168.1.20", true)).contains(&OWN.to_owned())
    );
}

/// A baby whose relay never answers, with the listener joined if `join`, after `until` ms.
fn baby_without_server(join: bool, until: u64) -> Link {
    let mut l = started_baby(vec![relay("wss://relay.test")]);
    let opens = opens_after(&mut l, 1, listener_at("192.168.1.20", join));
    assert_eq!(opens.contains(&OWN.to_owned()), join, "{opens:?}");
    if join {
        let id = mailbox_of(&l, OWN);
        admit(&mut l, 2_000, id);
        // The listener keeps answering, so its mailbox is still joined at `until`.
        for now in [20_000, 45_000] {
            frame(&mut l, at(now), id, json!({"type":"pong"}));
            l.handle(now, LinkInput::Tick);
        }
    }
    l.handle(until, LinkInput::Tick);
    if join {
        let id = mailbox_of(&l, OWN);
        assert_eq!(l.mb.get(id).map(|m| m.state), Some(MailboxState::Joined));
    }
    l
}

#[test]
fn the_own_listener_does_not_change_the_cause_of_a_server_outage() {
    // spec: offline-lan/own-listener-hides-no-server-outage
    let without = baby_without_server(false, 61_000);
    let with = baby_without_server(true, 61_000);
    let cause = |l: &Link| l.status().unwrap().cause.clone();
    assert_eq!(cause(&without).as_deref(), Some("server_unreachable"));
    assert_eq!(cause(&with), cause(&without));
}

#[test]
fn a_server_that_refuses_the_version_is_reported_despite_the_own_listener() {
    // spec: offline-lan/own-listener-hides-no-server-outage
    let (mut l, _) = baby_on_own_listener();
    l.handle(3_000, LinkInput::MailboxOpened { id: 0 });
    let refused = json!({"type":"error","code":"UNSUPPORTED_PROTOCOL","message":"x"});
    frame(&mut l, at(3_001), 0, refused);
    let status = l.status().unwrap();
    assert_eq!(status.state, LinkState::FailedNeedsUser);
    assert_eq!(status.key.as_deref(), Some("update_required"));
}

#[test]
fn the_own_listener_is_no_proof_of_a_recovery_path() {
    // spec: offline-lan/own-listener-hides-no-server-outage
    let mut l = started_baby(vec![relay("wss://relay.test")]);
    l.handle(1, listener_at("192.168.1.20", true));
    let own = mailbox_of(&l, OWN);
    admit(&mut l, 2_000, own);
    l.trust_for_test();
    let due = 2_000 + 31 * 60 * 1000;
    l.keep_alive_for_test(due);
    let check = l.handle(due, LinkInput::Tick);
    assert_eq!(opened(&check), ["wss://relay.test"], "{check:?}");
    // Only the server is asked; it does not answer.
    l.keep_alive_for_test(due + 11_000);
    let verdict = events(l.handle(due + 11_000, LinkInput::Tick));
    assert!(
        verdict.iter().any(|e| matches!(
            e,
            LinkEvent::Hint { key, active: true } if key == "recovery_path_unavailable"
        )),
        "{verdict:?}"
    );
}

#[test]
fn a_platform_without_a_path_never_opens_its_own_address() {
    // spec: offline-lan/pc-baby-unit-keeps-off-its-own-address
    for set in [
        vec![relay("wss://relay.test")],
        vec![relay("wss://relay.test"), lan(OWN)],
    ] {
        let mut l = started_baby(set);
        // A configured own address was opened before the listener was known: it is closed.
        l.handle(1, listener_at("192.168.1.20", false));
        for now in (2_000..120_000).step_by(1_000) {
            let out = l.handle(now, LinkInput::Tick);
            assert!(!opened(&out).contains(&OWN.to_owned()), "at {now}");
        }
    }
}

#[test]
fn an_own_ipv6_address_is_the_same_in_every_spelling() {
    // spec: offline-lan/pc-baby-unit-keeps-off-its-own-address
    let mut l = started_baby(vec![
        relay("wss://relay.test"),
        lan("ws://[fd00:0:0:0:0:0:0:1]:8787"),
    ]);
    let mut seen = l.handle(1, listener_at("fd00:0:0:0:0:0:0:1", false));
    for now in (2_000..120_000).step_by(1_000) {
        seen.extend(l.handle(now, LinkInput::Tick));
    }
    assert!(l.is_own_address("ws://[fd00::1]:8787"));
    assert!(
        opened(&seen).iter().all(|url| url == "wss://relay.test"),
        "{:?}",
        opened(&seen)
    );
}

#[test]
fn the_own_mailbox_opens_again_at_once_when_verification_is_lost() {
    // spec: offline-lan/both-units-meet-on-the-baby-s-listener
    let mut l = started_baby(vec![relay("wss://relay.test")]);
    l.handle(1, listener_at("192.168.1.20", true));
    let own = mailbox_of(&l, OWN);
    // Two failures: the next try would wait on the backoff.
    for now in [2_000, 20_000] {
        l.handle(now - 1, LinkInput::Tick);
        let reason = "x".into();
        l.handle(now, LinkInput::MailboxClosed { id: own, reason });
    }
    l.handle(40_000, LinkInput::Tick);
    admit(&mut l, 40_000, own);
    l.trust_for_test();
    assert_eq!(l.mb.get(own).map(|m| m.state), Some(MailboxState::Closed));
    let mut lost = l.lose_for_test();
    lost.extend(l.handle(40_001, LinkInput::Tick));
    assert!(opened(&lost).contains(&OWN.to_owned()), "{lost:?}");
    assert_eq!(l.mb.get(own).map(|m| m.failures), Some(0));
}

#[test]
fn the_own_listener_does_not_lift_the_update_required_hint() {
    // spec: offline-lan/own-listener-hides-no-server-outage
    let mut l = started_baby(vec![relay("wss://relay.test")]);
    // A link that once verified keeps running and only shows the hint.
    l.outage.ever_verified = true;
    l.trust_for_test();
    l.lose_for_test();
    l.handle(1, LinkInput::Tick);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    let refused = json!({"type":"error","code":"UNSUPPORTED_PROTOCOL","message":"x"});
    frame(&mut l, at(2), 0, refused);
    let hint = |l: &Link| l.status().unwrap().cause.clone();
    assert_eq!(hint(&l).as_deref(), Some("update_required"));
    l.handle(3, listener_at("192.168.1.20", true));
    let own = mailbox_of(&l, OWN);
    admit(&mut l, 4, own);
    assert_eq!(hint(&l).as_deref(), Some("update_required"));
}

#[test]
fn a_listener_only_baby_names_no_unreachable_lan() {
    // spec: offline-lan/own-listener-hides-no-server-outage
    let cause = |join| {
        let mut l = started_baby(Vec::new());
        l.handle(1, listener_at("192.168.1.20", join));
        l.handle(61_000, LinkInput::Tick);
        l.status().unwrap().cause.clone()
    };
    assert_eq!(cause(true), cause(false));
}

#[test]
fn a_baby_told_before_its_start_keeps_off_an_address_it_has_no_path_into() {
    // spec: offline-lan/pc-baby-unit-keeps-off-its-own-address
    let mut c = cfg(Role::Baby);
    c.mailboxes = vec![relay("wss://relay.test"), lan(OWN)];
    let mut l = Link::new(c).unwrap();
    assert!(l.handle(0, listener_at("192.168.1.20", false)).is_empty());
    let started = l.handle(1, LinkInput::Start { entropy: 1 });
    assert_eq!(opened(&started), ["wss://relay.test"]);
}

/// The clock at which a link verified at 2 s checks its mailboxes.
const CHECK_DUE: u64 = 2_000 + 31 * 60 * 1000;

/// A PC baby (no path into its listener, told it is at [`OWN`]) whose verified link just reached
/// the reachability check: the link and what the check opened.
fn pc_baby_at_its_check(mailboxes: Vec<InviteMailbox>) -> (Link, Vec<String>) {
    let mut l = started_baby(mailboxes);
    l.handle(1, listener_at("192.168.1.20", false));
    l.trust_for_test();
    l.keep_alive_for_test(CHECK_DUE);
    let check = l.handle(CHECK_DUE, LinkInput::Tick);
    (l, opened(&check))
}

/// The recovery hint as the link reports it once an unanswered check has run out.
fn recovery_hints_after_the_check(l: &mut Link) -> Vec<bool> {
    l.keep_alive_for_test(CHECK_DUE + 11_000);
    events(l.handle(CHECK_DUE + 11_000, LinkInput::Tick))
        .into_iter()
        .filter_map(|e| match e {
            LinkEvent::Hint { key, active } if key == "recovery_path_unavailable" => Some(active),
            _ => None,
        })
        .collect()
}

#[test]
fn a_pc_baby_does_not_check_its_own_address() {
    // spec: offline-lan/pc-baby-unit-keeps-off-its-own-address
    let (mut l, asked) = pc_baby_at_its_check(vec![relay("wss://relay.test"), lan(OWN)]);
    assert_eq!(asked, ["wss://relay.test"]);
    assert_eq!(recovery_hints_after_the_check(&mut l), [true]);
}

#[test]
fn a_pc_baby_with_only_its_own_address_runs_no_check() {
    // spec: offline-lan/pc-baby-unit-keeps-off-its-own-address
    let (mut l, asked) = pc_baby_at_its_check(vec![lan(OWN)]);
    assert!(asked.is_empty(), "{asked:?}");
    assert!(recovery_hints_after_the_check(&mut l).is_empty());
}

#[test]
fn a_check_does_not_wait_for_an_address_that_became_the_own_one() {
    // spec: offline-lan/pc-baby-unit-keeps-off-its-own-address
    let (mut l, asked) = pc_baby_at_its_check(vec![relay("wss://relay.test"), lan(MOVED)]);
    assert_eq!(asked, ["wss://relay.test", MOVED]);
    l.handle(CHECK_DUE + 1, listener_at("192.168.1.77", false));
    let id = mailbox_of(&l, "wss://relay.test");
    let reason = "refused".to_owned();
    let verdict = events(l.handle(CHECK_DUE + 2, LinkInput::MailboxClosed { id, reason }));
    assert!(
        verdict.iter().any(|e| matches!(
            e,
            LinkEvent::Hint { key, active: true } if key == "recovery_path_unavailable"
        )),
        "the server alone decides: {verdict:?}"
    );
}

#[test]
fn a_check_of_nothing_but_the_new_own_address_is_dropped() {
    // spec: offline-lan/pc-baby-unit-keeps-off-its-own-address
    let (mut l, asked) = pc_baby_at_its_check(vec![lan(MOVED)]);
    assert_eq!(asked, [MOVED]);
    l.handle(CHECK_DUE + 1, listener_at("192.168.1.77", false));
    assert!(recovery_hints_after_the_check(&mut l).is_empty());
}
