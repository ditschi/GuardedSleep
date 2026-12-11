//! `parent-manager-role` slice 1: a baby hub saves up to ten parent pairings and opens their links
//! in waves of five in the join window, so one address never exceeds the signaling limits.

use super::super::test_support::{link_config, tick};
use super::super::*;

const SAVED: u8 = 10;
const WAVE: usize = 5;
const WAVE_PAUSE_MS: u64 = 20_000;

fn ten_links() -> Result<BabyHub, ConfigError> {
    BabyHub::new(HubConfig {
        links: (0..SAVED).map(link_config).collect(),
    })
}

/// The links that opened a mailbox in `actions`: the ones whose join has started.
fn opened(actions: &[HubAction]) -> Vec<u8> {
    let mut ids: Vec<u8> = actions
        .iter()
        .filter_map(|a| match a {
            HubAction::Link {
                link,
                action: LinkAction::OpenMailbox { .. },
            } => Some(link.0),
            _ => None,
        })
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

// spec: pairing/several-parents-on-one-baby-unit
#[test]
fn a_hub_stores_ten_parent_pairings() {
    assert_eq!(MAX_SAVED_PARENT_LINKS, 10);
    assert!(ten_links().is_ok(), "ten baby links make a valid hub");
}

// spec: pairing/new-pairing-never-replaces-a-saved-one-failure
#[test]
fn an_eleventh_pairing_is_refused_and_keeps_the_ten() {
    let eleven = (0..=SAVED).map(link_config).collect();
    assert!(matches!(
        BabyHub::new(HubConfig { links: eleven }),
        Err(ConfigError::InvalidHub)
    ));
}

// spec: link-supervision/ten-saved-one-mailbox
#[test]
fn ten_saved_open_five_first_and_the_next_five_within_twenty_seconds() {
    let mut hub = ten_links().expect("ten links make a valid hub");
    let first = opened(&hub.handle(0, HubInput::Start { entropy: 1 }));
    assert_eq!(first, vec![0, 1, 2, 3, 4], "the first wave");
    let second = opened(&tick(&mut hub, WAVE_PAUSE_MS));
    assert_eq!(second, vec![5, 6, 7, 8, 9], "the second wave");
}

// spec: link-supervision/nobody-answers
#[test]
fn the_second_wave_waits_the_full_twenty_seconds_when_nobody_answers() {
    let mut hub = ten_links().expect("ten links make a valid hub");
    let first = opened(&hub.handle(0, HubInput::Start { entropy: 1 }));
    assert_eq!(first.len(), WAVE);
    assert!(opened(&tick(&mut hub, WAVE_PAUSE_MS - 1)).is_empty());
    assert_eq!(opened(&tick(&mut hub, WAVE_PAUSE_MS)).len(), WAVE);
}

// spec: link-supervision/ten-saved-one-mailbox
#[test]
fn an_answer_opens_the_next_saved_pairing_at_once_and_the_pause_opens_the_rest() {
    use super::super::test_support::{id, trust};
    let mut hub = ten_links().expect("ten links make a valid hub");
    hub.handle(0, HubInput::Start { entropy: 1 });
    trust(&mut hub, id(0));
    assert_eq!(
        opened(&tick(&mut hub, 1_000)),
        vec![5],
        "one answer, one slot"
    );
    assert!(opened(&tick(&mut hub, WAVE_PAUSE_MS - 1)).is_empty());
    assert_eq!(opened(&tick(&mut hub, WAVE_PAUSE_MS)), vec![6, 7, 8, 9]);
}
