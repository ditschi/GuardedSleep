//! `baby-hub-five-parents` slice 6.1: forgetting a parent that is not connected while the baby
//! device monitors. Each `forget-*` scenario runs as its own test (so a red one names itself);
//! the log canary runs over every one of them and over the forget that really happened.

use guardedsleep_sim::rng::Seed;
use guardedsleep_sim::scenario::Scenario;
use guardedsleep_sim::{Verdict, load_scenarios, run_scenario, run_scenario_with_canary};

fn committed(id: &str) -> Scenario {
    load_scenarios()
        .expect("scenarios load")
        .into_iter()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("scenario {id} exists"))
}

fn run(id: &str) {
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

// spec: link-supervision/forget-b-while-a-keeps-listening
#[test]
fn a_waiting_link_is_forgotten_while_a_keeps_listening() {
    run("forget-b-waiting-while-a-listens");
}

// spec: link-supervision/forget-b-while-a-keeps-listening
#[test]
fn a_released_link_is_forgotten_while_a_keeps_listening() {
    run("forget-b-released-while-a-listens");
}

// spec: link-supervision/forget-b-while-a-keeps-listening
#[test]
fn a_recovering_link_is_forgotten_while_a_keeps_listening() {
    run("forget-b-recovering-while-a-listens");
}

// spec: link-supervision/connected-parent-is-not-dropped
#[test]
fn a_connected_parent_is_not_forgotten() {
    run("forget-connected-parent-is-refused");
}

// spec: link-supervision/forgotten-parent-can-no-longer-connect-failure
#[test]
fn a_forgotten_parent_that_keeps_trying_is_never_admitted() {
    run("forgotten-parent-keeps-trying");
}

fn count(w: &guardedsleep_sim::world::World, peer: &str, ty: &str) -> usize {
    w.actor_ix(peer).map_or(0, |a| {
        w.actors[a]
            .events
            .iter()
            .filter(|e| e.ev["type"] == ty)
            .count()
    })
}

// spec: link-supervision/forgotten-parent-can-no-longer-connect-failure
#[test]
fn the_log_canary_stays_silent_over_a_forget_and_a_refused_forget() {
    for (id, ty) in [
        ("forget-b-waiting-while-a-listens", "hub_link_forgotten"),
        ("forget-b-released-while-a-listens", "hub_link_forgotten"),
        ("forget-b-recovering-while-a-listens", "hub_link_forgotten"),
        ("forgotten-parent-keeps-trying", "hub_link_forgotten"),
        ("forget-connected-parent-is-refused", "hub_forget_refused"),
    ] {
        let sc = committed(id);
        for n in 1..=3 {
            let res = run_scenario_with_canary(&sc, Seed(n)).expect("scenario builds");
            assert!(
                res.world.violations.is_empty(),
                "{id}: {:?}",
                res.world.violations
            );
            assert!(
                count(&res.world, "baby-a", ty) >= 1,
                "{id}: the canary ran over a {ty} that happened"
            );
        }
    }
}
