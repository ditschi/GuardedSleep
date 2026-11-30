//! Refused configurations, hostile input and what never reaches a log.

use super::common::*;
use crate::protocol::Role;
use crate::session::{ConfigError, Input, Session};

fn refused(edit: impl FnOnce(&mut crate::session::SessionConfig)) -> Option<ConfigError> {
    let mut c = cfg(Role::Baby, &PskFill::filled(1));
    edit(&mut c);
    Session::new(c).err()
}

#[test]
fn an_empty_room_id_is_refused() {
    assert_eq!(
        refused(|c| c.room_id = String::new()),
        Some(ConfigError::InvalidRoomId)
    );
}

#[test]
fn a_malformed_psk_is_refused() {
    assert_eq!(
        refused(|c| c.psk_b64url = Some("%%%".into())),
        Some(ConfigError::InvalidPsk)
    );
}

#[test]
fn a_zero_timing_is_refused() {
    assert_eq!(
        refused(|c| c.heartbeat_stale_ms = 0),
        Some(ConfigError::InvalidTiming)
    );
    assert_eq!(
        refused(|c| c.pairing_timeout_ms = 0),
        Some(ConfigError::InvalidTiming)
    );
    assert_eq!(
        refused(|c| c.heartbeat_interval_ms = 0),
        Some(ConfigError::InvalidTiming)
    );
}

#[test]
fn fuzzed_inputs_never_panic() {
    use proptest::prelude::*;
    proptest!(|(texts in proptest::collection::vec(".{0,200}", 0..20))| {
        let mut s = Session::new(cfg(Role::Parent, &PskFill::filled(1))).unwrap();
        for (i, t) in texts.into_iter().enumerate() {
            s.handle(i as u64, Input::SignalingMessage { text: t.clone() });
            s.handle(i as u64, data_message(t));
        }
    });
}

#[test]
fn debug_of_the_config_never_shows_the_psk() {
    let c = cfg(Role::Baby, &PskFill::filled(7));
    let psk = c.psk_b64url.clone().unwrap();
    let shown = format!("{c:?}");
    assert!(shown.contains("<redacted>"));
    assert!(!shown.contains(&psk), "{shown}");
}
