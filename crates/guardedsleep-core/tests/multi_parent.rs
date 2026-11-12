//! The parent and baby `Link` sides of `multi-parent-pairings` that need no hub: the shared noise
//! acknowledgment (`parent-alerts`), the other-parent line (`connection-status`) and what a plain
//! baby `Link` does with the hub-only messages. The hub itself runs in the simulation
//! (`guardedsleep-sim`, scenarios `multi-parent-*`), which has the relay and the rooms it needs.

mod common;

use common::{BABY, PARENT, PSK_A, World};
use guardedsleep_core::link::{LinkEvent, LinkInput};
use guardedsleep_core::protocol::OtherParent;
use serde_json::json;

fn alert(event: Option<u64>) -> String {
    let mut m = json!({"type":"noise_alert","v":3,"rms":0.6,"t":1});
    if let Some(e) = event {
        m["event"] = json!(e);
    }
    m.to_string()
}

fn acked_elsewhere(event: u64) -> String {
    json!({"type":"noise_acked_elsewhere","v":3,"event":event}).to_string()
}

fn status(other_parent: Option<&str>) -> String {
    let mut m = json!({"type":"device_status","v":3});
    if let Some(o) = other_parent {
        m["other_parent"] = json!(o);
    }
    m.to_string()
}

fn connected_parent() -> (World, usize) {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.connect_pair();
    w.advance(3_000);
    let m = w.mark(PARENT);
    (w, m)
}

fn sent_types(w: &World) -> Vec<(String, Option<u64>)> {
    w.nodes[PARENT]
        .data_sent
        .iter()
        .filter(|(_, v)| {
            v["type"] == "noise_ack" || v["type"] == "listen" || v["type"] == "reopen_join"
        })
        .map(|(_, v)| {
            (
                v["type"].as_str().unwrap_or_default().to_owned(),
                v["event"].as_u64(),
            )
        })
        .collect()
}

#[test]
fn only_stop_sound_sends_noise_ack_with_the_event_id() {
    let (mut w, _) = connected_parent();
    // Without an event there is nothing to acknowledge to the baby.
    w.inject_data(PARENT, &alert(None));
    w.input(PARENT, LinkInput::AcknowledgeNoise);
    assert!(sent_types(&w).iter().all(|(t, _)| t != "noise_ack"));
    // With an event id the acknowledgment names it.
    w.advance(200_000);
    w.inject_data(PARENT, &alert(Some(7)));
    w.input(PARENT, LinkInput::AcknowledgeNoise);
    assert_eq!(
        sent_types(&w)
            .into_iter()
            .filter(|(t, _)| t == "noise_ack")
            .collect::<Vec<_>>(),
        vec![("noise_ack".to_owned(), Some(7))]
    );
}

#[test]
fn stopping_a_test_alert_never_sends_a_noise_ack() {
    let (mut w, _) = connected_parent();
    // A real event is current, then a test alert arrives: "stop sound" now stops the test tone,
    // and must not name the earlier event (that would silence the other parent's ringing).
    w.inject_data(PARENT, &alert(Some(7)));
    w.inject_data(
        PARENT,
        &json!({"type":"noise_alert","v":3,"rms":0.6,"t":2,"probe":true}).to_string(),
    );
    w.input(PARENT, LinkInput::AcknowledgeNoise);
    assert!(
        sent_types(&w).iter().all(|(t, _)| t != "noise_ack"),
        "{:?}",
        sent_types(&w)
    );
    // The next real event is shareable again.
    w.advance(200_000);
    w.inject_data(PARENT, &alert(Some(8)));
    w.input(PARENT, LinkInput::AcknowledgeNoise);
    assert_eq!(
        sent_types(&w)
            .into_iter()
            .filter(|(t, _)| t == "noise_ack")
            .collect::<Vec<_>>(),
        vec![("noise_ack".to_owned(), Some(8))]
    );
}

#[test]
fn listening_and_snoozing_are_never_shared() {
    let (mut w, _) = connected_parent();
    w.inject_data(PARENT, &alert(Some(3)));
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    w.input(
        PARENT,
        LinkInput::SetSnooze {
            until_ms: Some(w.now + 60_000),
        },
    );
    w.input(PARENT, LinkInput::SetListen { enabled: false });
    assert!(
        sent_types(&w).iter().all(|(t, _)| t != "noise_ack"),
        "{:?}",
        sent_types(&w)
    );
}

#[test]
fn the_other_parents_stop_stops_the_ringing_but_is_not_this_parents_acknowledgment() {
    let (mut w, m) = connected_parent();
    w.input(
        PARENT,
        LinkInput::SetNoiseEscalation {
            after_ms: Some(20_000),
        },
    );
    w.inject_data(PARENT, &alert(Some(5)));
    // An id that is not the current event changes nothing.
    w.inject_data(PARENT, &acked_elsewhere(4));
    assert_eq!(
        w.count_events(PARENT, m, |e| matches!(
            e,
            LinkEvent::NoiseAckedElsewhere { .. }
        )),
        0
    );
    // The current event's id stops the ringing ...
    w.inject_data(PARENT, &acked_elsewhere(5));
    assert_eq!(
        w.count_events(PARENT, m, |e| matches!(
            e,
            LinkEvent::NoiseAckedElsewhere { event: 5 }
        )),
        1
    );
    // ... and the noise that goes on still reaches this parent's escalation timer. The baby's
    // heartbeats carry no level here, so keep the event alive with further alerts.
    for _ in 0..4 {
        w.advance(6_000);
        w.inject_data(PARENT, &alert(Some(5)));
    }
    assert_eq!(
        w.count_events(PARENT, m, |e| matches!(e, LinkEvent::NoiseEscalated { .. })),
        1,
        "the escalation still fires after an acknowledgment elsewhere"
    );
    // The parent did not acknowledge by itself, so nothing was sent to the baby for it.
    assert!(sent_types(&w).iter().all(|(t, _)| t != "noise_ack"));
}

#[test]
fn the_other_parent_line_follows_the_status_and_hides_while_the_own_link_is_down() {
    let (mut w, m) = connected_parent();
    let shown = |w: &World, m: usize| -> Vec<OtherParent> {
        w.events_since(PARENT, m)
            .iter()
            .filter_map(|e| match e {
                LinkEvent::OtherParent { state } => Some(*state),
                _ => None,
            })
            .collect()
    };
    // No second pairing, no line.
    w.inject_data(PARENT, &status(None));
    assert!(shown(&w, m).is_empty());
    w.inject_data(PARENT, &status(Some("connected")));
    assert_eq!(shown(&w, m), vec![OtherParent::Connected]);
    w.inject_data(PARENT, &status(Some("absent")));
    assert_eq!(
        shown(&w, m),
        vec![OtherParent::Connected, OtherParent::Absent]
    );
    // The own link is lost: the line is hidden (`none`), whatever the baby said last.
    w.set_net(BABY, false);
    w.advance(90_000);
    assert_eq!(shown(&w, m).last(), Some(&OtherParent::None));
    // Back again: a status of the earlier attempt is stale, so the line stays hidden until the
    // baby sends one on the new attempt.
    let m2 = w.mark(PARENT);
    w.set_net(BABY, true);
    w.advance(30_000);
    assert!(
        !shown(&w, m2).iter().any(|s| *s != OtherParent::None),
        "{:?}",
        shown(&w, m2)
    );
}

#[test]
fn a_plain_baby_link_ignores_the_hub_messages_and_sends_no_event_ids() {
    let (mut w, _) = connected_parent();
    let before = w.nodes[BABY].events.len();
    w.inject_data(BABY, r#"{"type":"noise_ack","v":3,"event":1}"#);
    w.inject_data(BABY, r#"{"type":"reopen_join","v":3}"#);
    w.advance(2_000);
    // Nothing changed on the baby: no event, nothing sent back.
    assert_eq!(w.nodes[BABY].events.len(), before);
    assert!(
        w.nodes[BABY]
            .data_sent
            .iter()
            .all(|(_, v)| { v["type"] != "noise_acked_elsewhere" })
    );
    // A noise alert of a plain baby carries no event id.
    w.input(BABY, LinkInput::AudioLevel { rms: 0.9 });
    w.advance(500);
    for i in 0..30 {
        w.advance_by(100, 100);
        w.input(
            BABY,
            LinkInput::AudioLevel {
                rms: if i < 29 { 0.9 } else { 0.0 },
            },
        );
    }
    assert!(
        w.nodes[BABY]
            .data_sent
            .iter()
            .any(|(_, v)| v["type"] == "noise_alert" && v.get("event").is_none()),
        "{:?}",
        w.nodes[BABY].data_sent
    );
}

#[test]
fn request_rejoin_sends_reopen_join_and_a_baby_without_hub_does_nothing() {
    let (mut w, _) = connected_parent();
    w.input(PARENT, LinkInput::RequestRejoin);
    assert_eq!(
        sent_types(&w)
            .into_iter()
            .filter(|(t, _)| t == "reopen_join")
            .count(),
        1
    );
    w.advance(2_000);
    assert_eq!(w.state(BABY), guardedsleep_core::link::LinkState::Connected);
}
