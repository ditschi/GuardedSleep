use super::super::test_support::*;
use super::super::*;
use crate::protocol::NoiseEventRef;

const EVENT: NoiseEventRef = NoiseEventRef { nonce: 3, seq: 1 };

fn claim(claimer: u8, since: u64) -> Claim {
    Claim {
        event: EVENT,
        claimer: id(claimer),
        since,
    }
}

/// Two trusted links; link 0 is the one whose event is `EVENT`.
fn two_trusted_hub() -> BabyHub {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    trust(&mut hub, id(1));
    member_mut(&mut hub, id(0)).current_event_for_test(EVENT);
    hub
}

#[test]
fn a_trusted_link_is_open_and_a_waiting_or_forgotten_one_is_not() {
    let mut hub = started_hub(3);
    trust(&mut hub, id(0));
    assert!(hub.is_open(id(0)));
    assert!(!hub.is_open(id(1)));
    assert!(!hub.is_open(id(9)));
}

#[test]
fn a_trusted_link_is_not_forgotten() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    let actions = hub.handle(1_000, HubInput::ForgetLink { link: id(0) });
    assert!(events(&actions).contains(&&HubEvent::ForgetRefused { link: id(0) }));
    assert!(hub.holds_link(id(0)));
}

#[test]
fn a_message_goes_to_the_parent_of_an_open_link_only() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    let mut out = Vec::new();
    hub.send_to(id(0), &DataMessage::QuietRequest, &mut out);
    assert_eq!(of_link(&out, id(0)).len(), out.len());
    assert!(!out.is_empty());
    let mut none = Vec::new();
    hub.send_to(id(1), &DataMessage::QuietRequest, &mut none);
    assert!(none.is_empty());
}

#[test]
fn a_claim_tells_the_other_parent_and_answers_the_claimer() {
    let mut hub = two_trusted_hub();
    let mut out = Vec::new();
    hub.on_claim(
        id(0),
        ClaimAck {
            event: EVENT,
            current: true,
        },
        5_000,
        &mut out,
    );
    assert!(!of_link(&out, id(1)).is_empty(), "the other parent is told");
    assert!(
        !of_link(&out, id(0)).is_empty(),
        "the claimer hears the result"
    );
    assert!(hub.claim.is_some());
}

#[test]
fn a_claim_is_not_over_while_nothing_ended_it() {
    let hub = two_trusted_hub();
    assert!(!hub.claim_is_over(&claim(0, 1_000), 1_000));
    assert!(!hub.claim_is_over(&claim(0, 1_000), 1_000 + CLAIM_TTL_MS - 1));
}

#[test]
fn a_claim_is_over_when_its_time_ran_out_to_the_millisecond() {
    let hub = two_trusted_hub();
    assert!(hub.claim_is_over(&claim(0, 1_000), 1_000 + CLAIM_TTL_MS));
}

#[test]
fn a_claim_is_over_when_the_event_is_a_new_one() {
    let mut hub = two_trusted_hub();
    member_mut(&mut hub, id(0)).current_event_for_test(NoiseEventRef { nonce: 3, seq: 2 });
    assert!(hub.claim_is_over(&claim(0, 1_000), 2_000));
}

#[test]
fn a_claim_is_over_when_its_claimer_is_gone() {
    let mut hub = two_trusted_hub();
    lose(&mut hub, id(0));
    assert!(hub.claim_is_over(&claim(0, 1_000), 2_000));
}
