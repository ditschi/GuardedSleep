use super::super::test_support::*;
use super::super::*;
use crate::link::{PROBE_TAIL_MS, PROBE_TONE_MS};

fn setup() -> BabyHub {
    let mut hub = started_hub(3);
    member_mut(&mut hub, id(1)).want_mic_for_test(true);
    hub
}

fn set_mic(link: u8, enabled: bool) -> HubAction {
    HubAction::SetMic {
        link: id(link),
        enabled,
    }
}

#[test]
fn a_test_tone_closes_the_audio_of_every_other_link_that_wants_it() {
    let mut hub = setup();
    let mut out = Vec::new();
    hub.start_probe(id(0), 1_000, &mut out);
    assert_eq!(out, vec![set_mic(1, false)]);
    assert!(hub.held[1]);
    assert!(!hub.held[2], "a link that wanted no audio is not held");
    assert!(hub.probe.holds(id(1), 1_001));
}

#[test]
fn the_links_the_tone_held_open_again_when_the_window_is_over() {
    let mut hub = setup();
    let mut out = Vec::new();
    hub.start_probe(id(0), 1_000, &mut out);
    let mut end = Vec::new();
    hub.end_probe(1_000 + PROBE_TONE_MS + PROBE_TAIL_MS - 1, &mut end);
    assert!(end.is_empty(), "the window is still open");
    hub.end_probe(1_000 + PROBE_TONE_MS + PROBE_TAIL_MS, &mut end);
    assert_eq!(end, vec![set_mic(1, true)]);
    assert!(!hub.held[1]);
}

#[test]
fn a_link_that_no_longer_wants_audio_after_the_tone_is_not_opened() {
    let mut hub = setup();
    let mut out = Vec::new();
    hub.start_probe(id(0), 1_000, &mut out);
    member_mut(&mut hub, id(1)).want_mic_for_test(false);
    let mut end = Vec::new();
    hub.end_probe(10_000, &mut end);
    assert!(end.is_empty());
}

#[test]
fn a_link_that_wants_audio_but_was_not_held_is_not_opened_by_the_end_of_the_tone() {
    let mut hub = setup();
    let mut out = Vec::new();
    hub.start_probe(id(0), 1_000, &mut out);
    member_mut(&mut hub, id(2)).want_mic_for_test(true);
    let mut end = Vec::new();
    hub.end_probe(10_000, &mut end);
    assert_eq!(end, vec![set_mic(1, true)]);
}
