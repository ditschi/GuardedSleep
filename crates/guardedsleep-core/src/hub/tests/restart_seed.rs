//! A link started again in a run gets a seed of its own, so two restarts never draw the same
//! attempt ids.

use super::super::test_support::*;

const STEP: u64 = 0xD1B5_4A32_D192_ED03;

#[test]
fn every_restart_draws_the_next_seed_of_the_run() {
    let mut hub = started_hub(1);
    let entropy = hub.entropy;
    assert_eq!(hub.next_restart_seed(), entropy ^ STEP);
    assert_eq!(hub.next_restart_seed(), entropy ^ 2u64.wrapping_mul(STEP));
    assert_eq!(hub.next_restart_seed(), entropy ^ 3u64.wrapping_mul(STEP));
}
