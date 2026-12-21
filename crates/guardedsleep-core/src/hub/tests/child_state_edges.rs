//! Edges of the child state intake that the main scenarios do not reach: who may refresh or end a
//! state, what a refresh and a start relay, and whose `child_state_seen` counts.
// aihealth: disable=primitive_obsession -- the helpers take a link number and a clock reading in ms, like the fake-clock tests they serve

use super::super::test_support::*;
use super::super::*;
use super::child_state::{T0, held_state, named_hub, others, refresh, results, seen, start};
use super::remote_gate::deliver;
use crate::protocol::{ChildStateMode, DataMessage};

fn ask_in_ms_of(out: &[HubAction]) -> Option<Option<u64>> {
    match others(out, 1).as_slice() {
        [DataMessage::ChildStateOther { ask_in_ms, .. }] => Some(*ask_in_ms),
        _ => None,
    }
}

// spec: link-supervision/a-second-start-is-refused-failure
#[test]
fn a_refresh_from_the_parent_that_does_not_hold_is_ignored() {
    let mut hub = held_state("visit");
    let out = deliver(&mut hub, id(1), T0 + 5_000, &refresh(7));
    assert!(
        others(&out, 0).is_empty(),
        "nothing is relayed to the holder"
    );
    assert_eq!(hub.child_state_holder(), Some(id(0)));
    let out = deliver(&mut hub, id(0), T0 + 6_000, &refresh(1));
    assert!(matches!(
        &others(&out, 1)[..],
        [DataMessage::ChildStateOther { id: 1, .. }]
    ));
}

// spec: link-supervision/a-second-start-is-refused-failure
#[test]
fn an_end_from_the_parent_that_does_not_hold_changes_nothing() {
    let mut hub = held_state("visit");
    let text = r#"{"type":"child_state","v":3,"id":1,"mode":"end","lease_ms":0,"reason":"ended"}"#;
    let out = deliver(&mut hub, id(1), T0 + 5_000, text);
    assert_eq!(hub.child_state_holder(), Some(id(0)));
    assert!(others(&out, 0).is_empty());
}

// spec: link-supervision/the-other-parent-reads-the-time-of-the-next-question
#[test]
fn a_refresh_relays_ask_in_ms_of_a_visit_and_drops_it_on_a_stay() {
    let ask = |mode: &str| {
        let mut hub = held_state(mode);
        let text = r#"{"type":"child_state","v":3,"id":1,"mode":"refresh","lease_ms":90000,"ask_in_ms":42000}"#;
        ask_in_ms_of(&deliver(&mut hub, id(0), T0 + 5_000, text))
    };
    assert_eq!(ask("visit"), Some(Some(42_000)));
    assert_eq!(ask("stay"), Some(None));
}

// spec: link-supervision/the-hub-adds-the-holder-s-name
#[test]
fn a_start_is_relayed_without_a_reason() {
    let mut hub = named_hub();
    let text =
        r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000,"reason":"ended"}"#;
    let out = deliver(&mut hub, id(0), T0, text);
    for m in others(&out, 1) {
        assert!(
            matches!(
                m,
                DataMessage::ChildStateOther {
                    mode: ChildStateMode::Visit,
                    reason: None,
                    ..
                }
            ),
            "{m:?}"
        );
    }
}

// spec: link-supervision/a-late-answer-is-not-delivered-failure
#[test]
fn only_the_awaited_parent_with_the_matching_id_delivers_the_start() {
    let delivered = |who: u8, id_: u64| {
        let mut hub = named_hub();
        deliver(&mut hub, id(0), T0, &start(1, "visit"));
        let out = deliver(&mut hub, id(who), T0 + 100, &seen(id_));
        results(&out, 0).iter().any(|m| {
            matches!(
                m,
                DataMessage::ChildStateResult {
                    delivered: true,
                    ..
                }
            )
        })
    };
    assert!(delivered(1, 1), "the other parent, the right id");
    assert!(!delivered(1, 2), "the other parent, another id");
    assert!(!delivered(0, 1), "the holder is not awaited");
}

// spec: link-supervision/a-parent-joins-during-a-state
#[test]
fn the_holder_whose_link_opens_again_is_not_told_its_own_state() {
    let mut hub = held_state("visit");
    lose(&mut hub, id(0));
    tick(&mut hub, T0 + 2_000);
    trust(&mut hub, id(0));
    let out = tick(&mut hub, T0 + 3_000);
    assert!(others(&out, 0).is_empty(), "{:?}", others(&out, 0));
}
