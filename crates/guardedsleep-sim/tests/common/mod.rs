//! Helpers shared by the hub scenario tests (`forget`, `places_full`, `joining`).
// Each test file is its own crate and uses only some of these.
#![allow(dead_code)]

use guardedsleep_sim::rng::Seed;
use guardedsleep_sim::scenario::Scenario;
use guardedsleep_sim::world::World;
use guardedsleep_sim::{Verdict, load_scenarios, run_scenario, run_scenario_with_canary};

pub fn committed(id: &str) -> Scenario {
    load_scenarios()
        .expect("scenarios load")
        .into_iter()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("scenario {id} exists"))
}

/// Runs the committed scenario `id` on seeds 1..=3 and expects a pass each time.
pub fn run(id: &str) {
    let sc = committed(id);
    for n in 1..=3 {
        let res = run_scenario(&sc, Seed(n), false).unwrap_or_else(|e| panic!("{id}: builds: {e}"));
        assert!(
            matches!(res.verdict(&sc), Verdict::Pass),
            "{id} seed {n}:\n{}",
            res.report()
        );
    }
}

/// How many events of type `ty` the actor `peer` recorded.
pub fn count(w: &World, peer: &str, ty: &str) -> usize {
    w.actor_ix(peer).map_or(0, |a| {
        w.actors[a]
            .events
            .iter()
            .filter(|e| e.ev["type"] == ty)
            .count()
    })
}

/// Runs scenario `id` under the log canary on seeds 1..=3: no violation, and `peer` saw at
/// least one `ty` event (so the canary really ran over the behaviour under test).
pub fn assert_canary_silent(id: &str, peer: &str, ty: &str) {
    let sc = committed(id);
    for n in 1..=3 {
        let res = run_scenario_with_canary(&sc, Seed(n)).expect("scenario builds");
        assert!(
            res.world.violations.is_empty(),
            "{id}: {:?}",
            res.world.violations
        );
        assert!(
            count(&res.world, peer, ty) >= 1,
            "{id}: the canary ran over a {ty} that happened"
        );
    }
}
