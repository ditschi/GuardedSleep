//! The baby device's name at the first verification (`pairing`, "Baby device name"): the parent
//! core reports it as the peer name, like the baby reports the parent's.

use crate::common::*;
use guardedsleep_core::link::LinkEvent;
use guardedsleep_core::protocol::Role;

fn baby_names(w: &World, mark: usize) -> Vec<String> {
    w.events_since(PARENT, mark)
        .iter()
        .filter_map(|e| match e {
            LinkEvent::BabyConnected { name } => Some(name.as_str().to_owned()),
            _ => None,
        })
        .collect()
}

fn pair_with_baby_named(name: &str) -> World {
    let mut w = World::empty();
    let mut baby = cfg(Role::Baby, &PSK_A);
    baby.device_name = name.to_owned();
    w.add_node(baby);
    w.add_node(cfg(Role::Parent, &PSK_A));
    w
}

// spec: pairing/baby-device-with-a-name
#[test]
fn the_parent_reports_the_name_the_baby_sent_at_the_first_verification() {
    let mut w = pair_with_baby_named("Nursery");
    w.connect_pair();
    assert_eq!(baby_names(&w, 0), vec!["Nursery".to_owned()]);
}

// spec: pairing/baby-device-without-a-name
#[test]
fn a_baby_without_a_name_pairs_and_the_parent_reports_an_empty_name() {
    let mut w = pair_with_baby_named("");
    w.connect_pair();
    w.assert_both_connected();
    assert_eq!(baby_names(&w, 0), vec![String::new()]);
}

// spec: pairing/baby-device-with-a-name
#[test]
fn later_verifications_report_no_baby_name_again() {
    let mut w = pair_with_baby_named("Nursery");
    w.connect_pair();
    let m = w.mark(PARENT);
    w.restart(BABY, 11);
    w.restart(PARENT, 12);
    w.advance(60_000);
    w.assert_both_connected();
    assert!(baby_names(&w, m).is_empty());
}
