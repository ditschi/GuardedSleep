//! Start, stop, the terminal state, the CSPRNG and the clocks across a link lifecycle.

use super::common::*;
use crate::link::rng::SplitMix64;
use crate::link::state::Mode;
use crate::link::*;
use crate::pairing::ParentSecret;
use crate::pairing::derive_room_id;
use crate::protocol::Role;
use serde_json::json;

#[test]
fn the_csprng_survives_a_restart_and_a_failed_start() {
    use chacha20::rand_core::Rng;
    let mut l = Link::new(cfg(Role::Baby)).unwrap();
    l.csprng.as_mut().unwrap().next_u64();
    let pos = l.csprng.as_ref().unwrap().get_word_pos();
    let seed = l.csprng.as_ref().unwrap().get_seed();
    assert_ne!(seed, [0; SEED_LEN]);
    // A start with a config that no longer validates leaves the generator where it was.
    l.cfg.heartbeat_interval_ms = 1;
    l.handle(0, LinkInput::Start { entropy: 1 });
    assert_eq!(l.csprng.as_ref().unwrap().get_word_pos(), pos);
    assert_eq!(l.csprng.as_ref().unwrap().get_seed(), seed);
    // A normal start, stop and start keeps the same stream.
    l.cfg.heartbeat_interval_ms = 10_000;
    l.handle(1, LinkInput::Start { entropy: 1 });
    l.handle(2, LinkInput::Stop);
    l.handle(3, LinkInput::Start { entropy: 2 });
    assert_eq!(l.csprng.as_ref().unwrap().get_seed(), seed);
    assert!(l.csprng.as_ref().unwrap().get_word_pos() >= pos);
}

#[test]
fn the_wall_clock_is_stored_and_changes_no_behaviour() {
    let mut a = Link::new(cfg(Role::Baby)).unwrap();
    let mut b = Link::new(cfg(Role::Baby)).unwrap();
    a.handle(0, LinkInput::Start { entropy: 1 });
    b.handle(0, LinkInput::Start { entropy: 1 });
    assert_eq!(a.wall_clock_unix_s(), None);
    assert!(
        a.handle(
            10,
            LinkInput::WallClock {
                unix_s: 1_800_000_000
            }
        )
        .is_empty()
    );
    assert_eq!(a.wall_clock_unix_s(), Some(1_800_000_000));
    // A jump of a day moves no timer: the same ticks give the same actions.
    a.handle(
        20,
        LinkInput::WallClock {
            unix_s: 1_800_086_400,
        },
    );
    for t in [1_000, 30_000, 70_000] {
        assert_eq!(a.handle(t, LinkInput::Tick), b.handle(t, LinkInput::Tick));
    }
}

#[test]
fn room_id_is_derived_from_the_psk() {
    let l = Link::new(cfg(Role::Baby)).unwrap();
    assert_eq!(l.room_id(), derive_room_id(&[3u8; 32]));
}

#[test]
fn backoff_schedule_and_long_outage_cap() {
    let mut l = Link::new(cfg(Role::Baby)).unwrap();
    l.outage.last_success_at = 0;
    let table: Vec<u64> = (0..8)
        .map(|i| clocked(&mut l, at(1_000)).delay(i))
        .collect();
    assert_eq!(
        table,
        vec![0, 1_000, 2_000, 4_000, 8_000, 15_000, 15_000, 15_000]
    );
    assert_eq!(clocked(&mut l, at(599_999)).delay(9), 15_000);
    assert_eq!(clocked(&mut l, at(600_000)).delay(9), 30_000);
    assert_eq!(
        clocked(&mut l, at(600_000)).delay(2),
        2_000,
        "the cap only applies to the tail"
    );
}

#[test]
fn inputs_before_start_and_after_stop_are_ignored() {
    let mut l = Link::new(cfg(Role::Baby)).unwrap();
    assert!(l.handle(0, LinkInput::Tick).is_empty());
    assert!(l.handle(0, LinkInput::MailboxOpened { id: 0 }).is_empty());
    assert!(l.status().is_none());
    let a = l.handle(1, LinkInput::Start { entropy: 1 });
    assert!(matches!(a[0], LinkAction::OpenMailbox { id: 0, .. }));
    l.handle(2, LinkInput::Stop);
    assert_eq!(l.status().unwrap().state, LinkState::Stopped);
    assert!(l.handle(3, LinkInput::Tick).is_empty());
    let a = l.handle(4, LinkInput::Start { entropy: 1 });
    assert!(
        matches!(a[0], LinkAction::OpenMailbox { id: 0, .. }),
        "start again after stop"
    );
}

#[test]
fn status_events_are_emitted_only_on_change() {
    let (mut l, a) = started(Role::Parent);
    assert_eq!(
        a.iter()
            .filter(|x| matches!(
                x,
                LinkAction::Emit {
                    event: LinkEvent::Status { .. }
                }
            ))
            .count(),
        1
    );
    for t in [100u64, 200, 300] {
        let a = l.handle(t, LinkInput::Tick);
        assert!(
            a.iter().all(|x| !matches!(x, LinkAction::Emit { .. })),
            "{a:?}"
        );
    }
}

#[test]
fn terminal_state_only_accepts_stop() {
    let (mut l, _) = started(Role::Baby);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    l.handle(
        2,
        LinkInput::MailboxFrame {
            id: 0,
            bytes: json!({"type":"error","code":"UNSUPPORTED_PROTOCOL","message":"x",
            })
            .to_string(),
        },
    );
    assert_eq!(l.status().unwrap().state, LinkState::FailedNeedsUser);
    assert!(l.handle(3, LinkInput::Tick).is_empty());
    assert!(l.handle(4, LinkInput::NetworkAvailable).is_empty());
    assert!(l.handle(5, LinkInput::Start { entropy: 1 }).is_empty());
    l.handle(6, LinkInput::Stop);
    assert_eq!(l.status().unwrap().state, LinkState::Stopped);
}

#[test]
fn terminal_is_refused_once_the_key_was_verified() {
    let mut cfg = cfg(Role::Baby);
    cfg.paired_before = true;
    let mut l = Link::new(cfg).unwrap();
    l.handle(0, LinkInput::Start { entropy: 1 });
    let mut out = Vec::new();
    l.terminal("pairing_key_mismatch", &mut out);
    l.terminal("update_required", &mut out);
    assert!(out.is_empty());
    assert_eq!(l.mode, Mode::Running);
    let (mut fresh, _) = started(Role::Baby);
    fresh.terminal("update_required", &mut out);
    assert_eq!(fresh.mode, Mode::Failed("update_required".into()));
}

#[test]
fn fresh_attempt_ids_are_deterministic_128_bit_hex() {
    let mut a = Link::new(cfg(Role::Baby)).unwrap();
    let mut b = Link::new(cfg(Role::Baby)).unwrap();
    a.rng = SplitMix64(7);
    b.rng = SplitMix64(7);
    let (x, y) = (a.fresh_aid(), b.fresh_aid());
    assert_eq!(x, y);
    assert_eq!(x.len(), 32);
    assert!(crate::protocol::valid_aid(&x));
    assert_ne!(x, a.fresh_aid());
}

#[test]
fn splitmix_matches_the_reference_sequence() {
    let mut r = SplitMix64(1_234_567);
    assert_eq!(r.next(), 6_457_827_717_110_365_317);
    assert_eq!(r.next(), 3_203_168_211_198_807_973);
}

#[test]
fn a_pin_survives_stop_and_start_of_the_same_link() {
    let mut c = cfg(Role::Baby);
    c.pinned_parent = Some(ParentSecret { bytes: vec![5; 32] });
    let mut l = Link::new(c).unwrap();
    l.handle(0, LinkInput::Start { entropy: 1 });
    l.handle(1, LinkInput::Stop);
    l.handle(2, LinkInput::Start { entropy: 2 });
    assert!(l.trust.pin.is_some() && l.env.sess.has_parent_pin());
}
