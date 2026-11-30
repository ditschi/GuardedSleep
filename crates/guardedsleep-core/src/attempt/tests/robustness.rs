//! Hostile input and what never reaches a log.

use super::common::*;
use crate::attempt::Attempt;
use crate::protocol::Role;

#[test]
fn fuzzed_data_never_panics() {
    use proptest::prelude::*;
    proptest!(|(texts in proptest::collection::vec(".{0,200}", 0..20))| {
        let mut a = Attempt::new(cfg(Role::Parent), at(0));
        for (i, t) in texts.into_iter().enumerate() {
            a.on_data_message(at(i as u64), &t);
            a.on_remote_description(at(i as u64), peer(&t, SdpType::Offer, &Sdp(t.clone())));
            a.tick(at(i as u64 * 1000));
        }
    });
}

#[test]
fn debug_of_the_config_and_the_attempt_never_shows_the_psk() {
    let c = cfg(Role::Baby);
    let shown = format!("{c:?} {:?}", Attempt::new(c.clone(), at(0)));
    assert!(shown.contains("<redacted>"));
    // The PSK bytes (nine, repeated) in the decimal list form of a derived Debug.
    assert!(!shown.contains("9, 9"), "{shown}");
}
