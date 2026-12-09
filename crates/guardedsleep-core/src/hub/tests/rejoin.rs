use super::super::test_support::*;
use super::super::*;

#[test]
fn a_parent_asking_for_a_rejoin_opens_the_window_for_the_released_link_and_counts_it() {
    let mut hub = hub_with_b_released();
    assert_eq!(hub.parent_rejoins, 0);
    member_mut(&mut hub, id(0)).ask_rejoin_for_test();
    let at = 2_000 + JOIN_WINDOW_MS;
    let actions = tick(&mut hub, at);
    assert_eq!(hub.parent_rejoins, 1);
    assert!(
        !of_link(&actions, id(1)).is_empty(),
        "the released link starts again"
    );
    assert!(!hub.grace.can_rejoin(At(at + 1)), "a window is open now");
}

#[test]
fn a_rejoin_request_with_nothing_released_is_not_counted() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    member_mut(&mut hub, id(0)).ask_rejoin_for_test();
    tick(&mut hub, 2_000);
    assert_eq!(hub.parent_rejoins, 0);
}

#[test]
fn a_rejoin_is_allowed_below_the_limit_and_refused_from_it_on() {
    let mut hub = hub_with_b_released();
    let now = At(2_000 + JOIN_WINDOW_MS);
    for count in 0..MAX_PARENT_REJOINS {
        hub.parent_rejoins = count;
        assert!(hub.may_rejoin_for_parent(now), "{count} windows so far");
    }
    hub.parent_rejoins = MAX_PARENT_REJOINS;
    assert!(!hub.may_rejoin_for_parent(now), "the limit is reached");
}

#[test]
fn no_rejoin_is_allowed_while_the_hub_is_stopped_or_nothing_is_released() {
    let mut hub = hub_with_b_released();
    let now = At(2_000 + JOIN_WINDOW_MS);
    hub.running = false;
    assert!(!hub.may_rejoin_for_parent(now), "stopped");
    let mut hub = started_hub(2);
    assert!(!hub.may_rejoin_for_parent(At(1_000)), "nothing released");
    hub.parent_rejoins = MAX_PARENT_REJOINS;
    assert!(!hub.may_rejoin_for_parent(At(1_000)));
}

#[test]
fn the_limit_holds_even_while_a_link_is_released_and_no_window_is_open() {
    let mut hub = hub_with_b_released();
    hub.parent_rejoins = MAX_PARENT_REJOINS;
    assert!(!hub.may_rejoin_for_parent(At(2_000 + JOIN_WINDOW_MS)));
}

#[test]
fn six_rejoin_requests_open_a_window_each_and_the_seventh_does_not() {
    let mut hub = hub_with_b_released();
    let mut now = 2_000 + JOIN_WINDOW_MS;
    for n in 1..=MAX_PARENT_REJOINS {
        member_mut(&mut hub, id(0)).ask_rejoin_for_test();
        tick(&mut hub, now);
        assert_eq!(hub.parent_rejoins, n);
        now += REJOIN_WINDOW_MS + 1_000;
        tick(&mut hub, now);
    }
    member_mut(&mut hub, id(0)).ask_rejoin_for_test();
    tick(&mut hub, now + 1_000);
    assert_eq!(hub.parent_rejoins, MAX_PARENT_REJOINS);
}
