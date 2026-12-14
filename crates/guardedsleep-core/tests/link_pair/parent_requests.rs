//! What a parent's requests put on the DataChannel towards the baby.

use crate::common::*;
use guardedsleep_core::link::LinkInput;

fn sent_types(w: &World) -> Vec<String> {
    w.nodes[PARENT]
        .data_sent
        .iter()
        .filter_map(|(_, m)| m["type"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn a_rejoin_request_goes_to_the_baby() {
    let mut w = World::connected();
    w.input(PARENT, LinkInput::RequestRejoin);
    assert!(sent_types(&w).contains(&"reopen_join".to_owned()));
}

#[test]
fn a_gate_request_in_range_goes_to_the_baby_and_one_out_of_range_does_not() {
    let mut w = World::connected();
    w.input(
        PARENT,
        LinkInput::RequestNoiseGate {
            threshold: Some(0.0001),
            hold_ms: None,
            window_ms: None,
        },
    );
    assert!(!sent_types(&w).contains(&"set_noise_gate".to_owned()));
    w.input(
        PARENT,
        LinkInput::RequestNoiseGate {
            threshold: Some(0.0316),
            hold_ms: Some(3_000),
            window_ms: None,
        },
    );
    let sent: Vec<_> = w.nodes[PARENT]
        .data_sent
        .iter()
        .filter(|(_, m)| m["type"] == "set_noise_gate")
        .collect();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1["hold_ms"], 3_000);
}
