use super::super::test_support::*;
use super::super::*;
use crate::protocol::NoiseEventRef;

#[test]
fn a_link_that_never_proved_itself_is_released_with_its_event_when_the_join_window_is_over() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    let actions = tick(&mut hub, 1_000 + JOIN_WINDOW_MS);
    assert_eq!(released(&actions, id(1)), Some(None));
    assert_eq!(state_of_link(&hub, id(1)), Some(HubLinkState::Released));
    assert_eq!(hub.released_since[1], Some(1_000 + JOIN_WINDOW_MS));
    assert_eq!(hub.released_since[0], None);
}

#[test]
fn the_end_of_a_refusal_releases_the_link_with_the_reason_places_full() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    member_mut(&mut hub, id(1)).end_refusal_for_test();
    let actions = tick(&mut hub, 1_000);
    assert_eq!(
        released(&actions, id(1)),
        Some(Some(ReleaseReason::PlacesFull))
    );
    assert!(hub.grace.is_released(id(1)));
}

#[test]
fn the_end_of_a_refusal_after_a_stop_releases_nothing() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    member_mut(&mut hub, id(1)).end_refusal_for_test();
    hub.running = false;
    let actions = tick(&mut hub, 1_000);
    assert_eq!(released(&actions, id(1)), None);
}

#[test]
fn the_places_are_full_for_a_third_link_beside_two_trusted_ones_and_not_for_a_trusted_one() {
    let mut hub = started_hub(3);
    trust(&mut hub, id(0));
    assert!(!hub.places_full_for(id(2), 1_000), "one place is left");
    trust(&mut hub, id(1));
    assert!(hub.places_full_for(id(2), 1_000));
    assert!(!hub.places_full_for(id(0), 1_000), "it holds its place");
}

#[test]
fn a_link_that_restarts_after_its_release_takes_the_events_it_missed() {
    let mut hub = hub_with_b_released();
    let since = 1_000 + JOIN_WINDOW_MS;
    let event = NoiseEventRef { nonce: 7, seq: 1 };
    hub.alerts.note(1, Some(event), Some((since + 5_000, 0.5)));
    member_mut(&mut hub, id(0)).ask_rejoin_for_test();
    tick(&mut hub, since + 10_000);
    assert!(
        member_mut(&mut hub, id(1))
            .released_seed_for_test()
            .is_some()
    );
    assert_eq!(
        member_mut(&mut hub, id(1))
            .released_seed_for_test()
            .map(|s| s.0),
        Some(since)
    );
}

#[test]
fn a_link_that_was_not_released_takes_no_missed_events_when_it_starts() {
    let mut hub = started_hub(2);
    hub.seed_missed(id(1), 5_000);
    assert_eq!(member_mut(&mut hub, id(1)).released_seed_for_test(), None);
}

/// The baby sets 0.2 and a 2 s hold through its link; the hub holds it for every link.
fn set_gate_of_the_hub(hub: &mut BabyHub) {
    let input = LinkInput::SetNoiseGate {
        threshold: 0.2,
        hold_ms: 2_000,
        window_ms: None,
    };
    hub.handle(500, HubInput::Shared { input });
}

#[test]
fn a_noise_gate_the_baby_sets_through_a_link_is_the_one_of_the_hub() {
    // spec: link-supervision/local-change-before-any-own-setting
    let mut hub = started_hub(2);
    let before = hub.gates[0].params_for_test();
    set_gate_of_the_hub(&mut hub);
    let after = hub.gates[0].params_for_test();
    assert_ne!(before, after);
    assert_eq!(after.threshold, 0.2);
}

#[test]
fn an_input_that_is_not_a_gate_setting_leaves_the_hub_gate_alone() {
    let mut hub = started_hub(2);
    let before = hub.gates[0].params_for_test();
    hub.follow_gate_settings(&LinkInput::NetworkAvailable);
    assert_eq!(before, hub.gates[0].params_for_test());
}

#[test]
fn a_gate_of_a_link_that_is_closed_keeps_its_settings_when_the_others_change() {
    // spec: link-supervision/link-leaves-the-hub
    let mut hub = started_hub(2);
    hub.close_link(id(1), 400, &mut Vec::new());
    // The gate holds a setting its link does not, so a copy from the link would show.
    let mut own = hub.gates[1].params_for_test();
    own.threshold = 0.77;
    hub.gates[1].set_params(own);
    let before = hub.gates[1].params_for_test();
    set_gate_of_the_hub(&mut hub);
    assert_eq!(hub.gates[1].params_for_test(), before);
    assert_eq!(hub.gates[0].params_for_test().threshold, 0.2);
}
