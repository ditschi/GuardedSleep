//! `one-quiet-rule` slice 3 (red): the child state lease in the baby hub and the four messages
//! between a holder, the hub and the other parent. Parent 0 ("Anna") holds, parent 1 ("Ben") is
//! the other one. Every test drives the real intake (`AttemptDataMessage` on a pinned, trusted link)
//! with raw JSON, so the parser, the intake and the lease are all under test.
// aihealth: disable=primitive_obsession -- the helpers take a link number and a clock reading in ms, like the fake-clock tests they serve

use super::super::test_support::*;
use super::super::*;
use super::remote_gate::deliver;
use crate::protocol::{ChildStateMode, ChildStateReason, DataMessage};

pub(super) const T0: u64 = 10_000;

/// Two trusted, pinned parents with the given stored names, ticked once.
fn hub_with_names(names: [&str; 2]) -> BabyHub {
    let links = (0u8..2)
        .zip(names)
        .map(|(i, name)| {
            let mut c = link_config(i);
            c.parent_name = name.into();
            c
        })
        .collect();
    let mut hub = trusted_pair(links, 7);
    tick(&mut hub, 1_000);
    hub
}

pub(super) fn named_hub() -> BabyHub {
    hub_with_names(["Anna", "Ben"])
}

/// Ben's link closes and opens again; what he hears on the way back.
fn reopen_ben(hub: &mut BabyHub, closed_at: u64) -> Vec<DataMessage> {
    lose(hub, id(1));
    tick(hub, closed_at);
    trust(hub, id(1));
    let out = tick(hub, closed_at + 1_000);
    others(&out, 1)
}

/// The state ended as `lost` on Ben's link.
fn assert_ended_lost(out: &[HubAction]) {
    assert!(
        ended_with(out, 1, ChildStateReason::Lost),
        "{:?}",
        others(out, 1)
    );
}

/// Anna still holds at `before_ms` and is gone, ended as `lost` on Ben's link, at `at_ms`.
fn assert_holder_lapses_at(hub: &mut BabyHub, before_ms: u64, at_ms: u64) {
    tick(hub, before_ms);
    assert_eq!(hub.child_state_holder(), Some(id(0)), "{before_ms} ms");
    let out = tick(hub, at_ms);
    assert_eq!(hub.child_state_holder(), None, "{at_ms} ms");
    assert_ended_lost(&out);
}

/// Anna's link goes down 20 s into a state: it ends as `lost` at 60 s down, not at 59.9.
fn assert_down_holder_is_lost_at_60_seconds(mode: &str) {
    let mut hub = held_state(mode);
    deliver(&mut hub, id(0), T0 + 20_000, &refresh(1));
    lose(&mut hub, id(0));
    tick(&mut hub, T0 + 20_000);
    assert_holder_lapses_at(&mut hub, T0 + 79_900, T0 + 80_000);
}

pub(super) fn start(id: u64, mode: &str) -> String {
    format!(r#"{{"type":"child_state","v":3,"id":{id},"mode":"{mode}","lease_ms":90000}}"#)
}

pub(super) fn refresh(id: u64) -> String {
    start(id, "refresh")
}

pub(super) fn seen(id: u64) -> String {
    format!(r#"{{"type":"child_state_seen","v":3,"id":{id}}}"#)
}

pub(super) fn others(actions: &[HubAction], link: u8) -> Vec<DataMessage> {
    sent(actions, id(link))
        .into_iter()
        .filter(|m| matches!(m, DataMessage::ChildStateOther { .. }))
        .collect()
}

pub(super) fn results(actions: &[HubAction], link: u8) -> Vec<DataMessage> {
    sent(actions, id(link))
        .into_iter()
        .filter(|m| matches!(m, DataMessage::ChildStateResult { .. }))
        .collect()
}

pub(super) fn ended_with(actions: &[HubAction], link: u8, why: ChildStateReason) -> bool {
    others(actions, link).iter().any(|m| {
        matches!(m, DataMessage::ChildStateOther { mode: ChildStateMode::End, reason: Some(r), .. } if *r == why)
    })
}

/// Anna starts `mode` at `T0`, Ben sees it 100 ms later: the state is held and delivered.
pub(super) fn held_state(mode: &str) -> BabyHub {
    let mut hub = named_hub();
    deliver(&mut hub, id(0), T0, &start(1, mode));
    deliver(&mut hub, id(1), T0 + 100, &seen(1));
    hub
}

// spec: link-supervision/the-hub-adds-the-holder-s-name
#[test]
fn a_start_makes_the_sender_the_holder_and_tells_the_other_parent_with_the_name() {
    let mut hub = named_hub();
    let out = deliver(&mut hub, id(0), T0, &start(1, "visit"));
    assert_eq!(hub.child_state_holder(), Some(id(0)));
    let relayed = others(&out, 1);
    assert!(
        matches!(&relayed[..], [DataMessage::ChildStateOther { mode: ChildStateMode::Visit, name, .. }] if name == "Anna"),
        "{relayed:?}"
    );
}

// spec: link-supervision/refreshes-stop-while-the-link-stays-up-failure
#[test]
fn a_refresh_every_20_seconds_keeps_the_state_past_the_stale_limit() {
    let mut hub = held_state("visit");
    for k in 1..=6 {
        deliver(&mut hub, id(0), T0 + k * 20_000, &refresh(1));
        tick(&mut hub, T0 + k * 20_000 + 500);
    }
    assert_eq!(
        hub.child_state_holder(),
        Some(id(0)),
        "120 s in, still held"
    );
}

// spec: link-supervision/refreshes-stop-while-the-link-stays-up-failure
#[test]
fn no_refresh_for_90_seconds_ends_the_state_as_lost_but_not_a_moment_before() {
    let mut hub = held_state("visit");
    assert_holder_lapses_at(&mut hub, T0 + 89_900, T0 + 90_000);
}

// spec: link-supervision/holder-s-connection-lost-during-a-visit-failure
#[test]
fn a_holder_link_down_for_60_seconds_ends_the_state_as_lost_not_at_59_9() {
    assert_down_holder_is_lost_at_60_seconds("visit");
}

// spec: link-supervision/holder-s-connection-lost-while-staying-failure
#[test]
fn a_staying_holder_link_down_for_60_seconds_ends_the_state_as_lost_not_at_59_9() {
    assert_down_holder_is_lost_at_60_seconds("stay");
}

// spec: link-supervision/a-parent-joins-during-a-state
#[test]
fn the_other_parent_that_connects_while_a_state_is_held_gets_it_replayed() {
    let mut hub = held_state("stay");
    let relayed = reopen_ben(&mut hub, T0 + 5_000);
    assert!(
        matches!(&relayed[..], [DataMessage::ChildStateOther { mode: ChildStateMode::Stay, name, .. }] if name == "Anna"),
        "{relayed:?}"
    );
}

// spec: link-supervision/the-hub-restarts-failure
#[test]
fn a_link_that_opens_while_nothing_is_held_gets_an_explicit_none() {
    let mut hub = named_hub();
    let relayed = reopen_ben(&mut hub, T0);
    assert!(
        matches!(
            &relayed[..],
            [DataMessage::ChildStateOther {
                mode: ChildStateMode::None,
                ..
            }]
        ),
        "{relayed:?}"
    );
}

// spec: link-supervision/the-hub-restarts-failure
#[test]
fn a_hub_that_starts_afresh_holds_no_state() {
    let hub = named_hub();
    assert_eq!(hub.child_state_holder(), None);
}

// spec: link-supervision/a-second-start-is-refused-failure
// spec: link-supervision/the-hub-answers-with-the-other-parent-s-name
#[test]
fn a_second_start_while_one_is_held_gets_held_and_the_first_holder_stays() {
    let mut hub = held_state("visit");
    let out = deliver(&mut hub, id(1), T0 + 2_000, &start(7, "visit"));
    let got = results(&out, 1);
    assert!(
        matches!(&got[..], [DataMessage::ChildStateResult { id: 7, held: true, other_name, .. }] if other_name == "Anna"),
        "{got:?}"
    );
    assert_eq!(hub.child_state_holder(), Some(id(0)));
}

// spec: link-supervision/no-confirmation-for-32-minutes-failure
#[test]
fn a_visit_with_no_confirmation_for_32_minutes_ends_as_unconfirmed_though_refreshed() {
    let mut hub = held_state("visit");
    let mut now = T0;
    while now + 20_000 < T0 + 32 * 60_000 - 100 {
        now += 20_000;
        deliver(&mut hub, id(0), now, &refresh(1));
        tick(&mut hub, now);
    }
    tick(&mut hub, T0 + 32 * 60_000 - 100);
    assert_eq!(hub.child_state_holder(), Some(id(0)), "31:59.9");
    deliver(&mut hub, id(0), T0 + 32 * 60_000 - 10, &refresh(1));
    let out = tick(&mut hub, T0 + 32 * 60_000);
    assert_eq!(hub.child_state_holder(), None, "32:00.0");
    assert!(
        ended_with(&out, 1, ChildStateReason::Unconfirmed),
        "{:?}",
        others(&out, 1)
    );
}

// spec: link-supervision/no-confirmation-for-32-minutes-failure
#[test]
fn a_repeated_visit_start_is_a_confirmation_and_restarts_the_32_minutes() {
    let mut hub = held_state("visit");
    let confirmed = T0 + 31 * 60_000;
    let mut now = T0;
    while now + 20_000 < confirmed {
        now += 20_000;
        deliver(&mut hub, id(0), now, &refresh(1));
    }
    deliver(&mut hub, id(0), confirmed, &start(1, "visit"));
    now = confirmed;
    while now + 20_000 <= T0 + 33 * 60_000 {
        now += 20_000;
        deliver(&mut hub, id(0), now, &refresh(1));
    }
    assert_eq!(
        hub.child_state_holder(),
        Some(id(0)),
        "33 min in, 2 min after the confirmation"
    );
}

// spec: link-supervision/no-confirmation-for-8-hours-and-2-minutes-failure
#[test]
fn a_stay_with_no_confirmation_for_8_hours_2_minutes_ends_as_unconfirmed() {
    let mut hub = held_state("stay");
    let end = T0 + (8 * 60 + 2) * 60_000;
    let mut now = T0;
    while now + 20_000 < end - 100 {
        now += 20_000;
        deliver(&mut hub, id(0), now, &refresh(1));
        tick(&mut hub, now);
    }
    tick(&mut hub, end - 100);
    assert_eq!(hub.child_state_holder(), Some(id(0)), "8:01:59.9");
    deliver(&mut hub, id(0), end - 10, &refresh(1));
    let out = tick(&mut hub, end);
    assert_eq!(hub.child_state_holder(), None, "8:02:00.0");
    assert!(
        ended_with(&out, 1, ChildStateReason::Unconfirmed),
        "{:?}",
        others(&out, 1)
    );
}

// spec: link-supervision/a-late-answer-is-not-delivered-failure
#[test]
fn the_other_parent_answering_within_5_seconds_means_delivered() {
    let mut hub = named_hub();
    deliver(&mut hub, id(0), T0, &start(1, "visit"));
    let out = deliver(&mut hub, id(1), T0 + 4_900, &seen(1));
    let got = results(&out, 0);
    assert!(
        matches!(&got[..], [DataMessage::ChildStateResult { id: 1, delivered: true, other_name, .. }] if other_name == "Ben"),
        "{got:?}"
    );
}

// spec: link-supervision/message-does-not-reach-the-other-device-failure
#[test]
fn no_answer_within_5_seconds_ends_it_on_the_other_link_and_tells_the_holder_not_reached() {
    let mut hub = named_hub();
    deliver(&mut hub, id(0), T0, &start(1, "visit"));
    tick(&mut hub, T0 + 4_900);
    let out = tick(&mut hub, T0 + 5_000);
    let got = results(&out, 0);
    assert!(
        matches!(
            &got[..],
            [DataMessage::ChildStateResult {
                id: 1,
                delivered: false,
                nobody_else: false,
                ..
            }]
        ),
        "{got:?}"
    );
    assert!(
        ended_with(&out, 1, ChildStateReason::Lost),
        "{:?}",
        others(&out, 1)
    );
}

// spec: link-supervision/only-one-parent-device-connected
#[test]
fn a_start_with_no_other_parent_connected_says_nobody_else() {
    let mut hub = named_hub();
    lose(&mut hub, id(1));
    tick(&mut hub, T0 - 500);
    let out = deliver(&mut hub, id(0), T0, &start(1, "visit"));
    let got = results(&out, 0);
    assert!(
        matches!(
            &got[..],
            [DataMessage::ChildStateResult {
                delivered: false,
                nobody_else: true,
                ..
            }]
        ),
        "{got:?}"
    );
}

// spec: link-supervision/a-long-name-is-cut
#[test]
fn the_hub_cuts_the_relayed_name_to_64_characters() {
    let mut hub = hub_with_names(["😀".repeat(80).as_str(), "😀".repeat(80).as_str()]);
    let out = deliver(&mut hub, id(0), T0, &start(1, "visit"));
    let relayed = others(&out, 1);
    assert!(
        matches!(&relayed[..], [DataMessage::ChildStateOther { name, .. }] if name.chars().count() == 64),
        "{relayed:?}"
    );
}

// spec: link-supervision/an-empty-name-falls-back
#[test]
fn a_holder_with_no_stored_name_is_relayed_with_an_empty_name() {
    let mut hub = hub_with_names(["", ""]);
    let out = deliver(&mut hub, id(0), T0, &start(1, "visit"));
    let relayed = others(&out, 1);
    assert!(
        matches!(&relayed[..], [DataMessage::ChildStateOther { name, .. }] if name.is_empty()),
        "{relayed:?}"
    );
}

// spec: link-supervision/a-parent-sends-a-hub-only-reason-failure
#[test]
fn a_parent_that_sends_a_hub_only_reason_is_rejected_and_changes_nothing() {
    for why in ["lost", "unconfirmed"] {
        let mut hub = held_state("visit");
        let text = format!(
            r#"{{"type":"child_state","v":3,"id":1,"mode":"end","lease_ms":0,"reason":"{why}"}}"#
        );
        let out = deliver(&mut hub, id(0), T0 + 1_000, &text);
        assert_eq!(hub.child_state_holder(), Some(id(0)), "{why}");
        assert!(others(&out, 1).is_empty(), "{why}: nothing relayed");
    }
}

// spec: link-supervision/active-ending
#[test]
fn a_parent_end_with_an_allowed_reason_ends_the_state() {
    let mut hub = held_state("visit");
    let text = r#"{"type":"child_state","v":3,"id":1,"mode":"end","lease_ms":0,"reason":"ended"}"#;
    let out = deliver(&mut hub, id(0), T0 + 1_000, text);
    assert_eq!(hub.child_state_holder(), None);
    assert!(
        ended_with(&out, 1, ChildStateReason::Ended),
        "{:?}",
        others(&out, 1)
    );
}

// spec: link-supervision/a-parent-sends-a-name-failure
#[test]
fn a_child_state_with_a_name_field_is_rejected() {
    let mut hub = named_hub();
    let text =
        r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000,"name":"Mallory"}"#;
    let out = deliver(&mut hub, id(0), T0, text);
    assert_eq!(hub.child_state_holder(), None);
    assert!(others(&out, 1).is_empty());
}

// spec: link-supervision/an-oversize-or-too-frequent-message-is-dropped-failure
#[test]
fn a_child_state_over_512_bytes_is_dropped_and_counted() {
    let mut hub = named_hub();
    let mut text = start(1, "visit");
    text.push_str(&" ".repeat(513 - text.len()));
    assert_eq!(text.len(), 513);
    deliver(&mut hub, id(0), T0, &text);
    assert_eq!(hub.child_state_holder(), None);
    assert_eq!(hub.child_state_dropped(), 1);
}

// spec: link-supervision/an-oversize-or-too-frequent-message-is-dropped-failure
#[test]
fn a_second_child_state_within_a_second_is_dropped_and_counted_but_not_at_1000_ms() {
    let mut hub = held_state("visit");
    let dropped = hub.child_state_dropped();
    deliver(&mut hub, id(0), T0 + 5_000, &refresh(1));
    deliver(&mut hub, id(0), T0 + 5_999, &refresh(1));
    assert_eq!(hub.child_state_dropped(), dropped + 1, "999 ms apart");
    deliver(&mut hub, id(0), T0 + 6_999, &refresh(1));
    assert_eq!(hub.child_state_dropped(), dropped + 1, "1000 ms apart");
}

// spec: link-supervision/an-oversize-or-too-frequent-message-is-dropped-failure
#[test]
fn a_child_state_from_a_link_that_is_not_pinned_and_trusted_is_ignored() {
    let mut hub = started_hub(2);
    pin(&mut hub, id(0));
    trust(&mut hub, id(0));
    verify_only(&mut hub, id(1));
    tick(&mut hub, 1_000);
    let out = deliver(&mut hub, id(1), T0, &start(1, "visit"));
    assert_eq!(hub.child_state_holder(), None);
    assert!(others(&out, 0).is_empty());
}

// spec: link-supervision/a-parent-sends-a-hub-only-reason-failure
#[test]
fn hub_only_messages_from_a_parent_are_ignored() {
    let mut hub = held_state("visit");
    let result = r#"{"type":"child_state_result","v":3,"id":1,"delivered":true,"nobody_else":false,"held":false,"ask":false,"other_name":""}"#;
    let other = r#"{"type":"child_state_other","v":3,"id":1,"mode":"end","lease_ms":0,"reason":"ended","name":""}"#;
    for text in [result, other] {
        let out = deliver(&mut hub, id(0), T0 + 2_000, text);
        assert_eq!(hub.child_state_holder(), Some(id(0)), "{text}");
        assert!(others(&out, 1).is_empty(), "{text}");
    }
}

// spec: link-supervision/an-old-noise-acknowledgment-is-ignored-failure
#[test]
fn an_old_noise_ack_changes_neither_the_state_nor_the_other_parent() {
    let mut hub = held_state("visit");
    let ack = r#"{"type":"noise_ack","v":3,"event":{"nonce":7,"seq":2}}"#;
    let out = deliver(&mut hub, id(0), T0 + 2_000, ack);
    assert_eq!(hub.child_state_holder(), Some(id(0)));
    assert!(sent(&out, id(1)).is_empty(), "{:?}", sent(&out, id(1)));
}

// spec: link-supervision/the-other-parent-reads-the-time-of-the-next-question
#[test]
fn the_hub_relays_ask_in_ms_unchanged_and_never_on_a_stay() {
    let mut hub = named_hub();
    let visit =
        r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000,"ask_in_ms":123456}"#;
    let out = deliver(&mut hub, id(0), T0, visit);
    assert!(
        matches!(
            &others(&out, 1)[..],
            [DataMessage::ChildStateOther {
                ask_in_ms: Some(123_456),
                ..
            }]
        ),
        "{:?}",
        others(&out, 1)
    );
    let mut hub = named_hub();
    let out = deliver(&mut hub, id(0), T0, &start(1, "stay"));
    assert!(
        matches!(
            &others(&out, 1)[..],
            [DataMessage::ChildStateOther {
                ask_in_ms: None,
                ..
            }]
        ),
        "{:?}",
        others(&out, 1)
    );
}

// spec: link-supervision/the-hub-adds-the-holder-s-name
#[test]
fn a_stop_of_the_hub_drops_the_state_and_a_start_does_not_bring_it_back() {
    let mut hub = held_state("visit");
    assert_eq!(hub.child_state_holder(), Some(id(0)));
    hub.handle(T0 + 1_000, HubInput::Stop);
    assert_eq!(hub.child_state_holder(), None);
    hub.handle(T0 + 2_000, HubInput::Start { entropy: 9 });
    assert_eq!(hub.child_state_holder(), None);
}
