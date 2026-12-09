//! `baby-hub-five-parents`, slice "joining at the start, then on request": each `joining-*`
//! scenario runs as its own test (so a red one names itself).

use guardedsleep_sim::rng::Seed;
use guardedsleep_sim::scenario::Scenario;
use guardedsleep_sim::{Verdict, load_scenarios, run_scenario};

fn run(id: &str) {
    let sc: Scenario = load_scenarios()
        .expect("scenarios load")
        .into_iter()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("scenario {id} exists"));
    for n in 1..=3 {
        let res = run_scenario(&sc, Seed(n), false)
            .unwrap_or_else(|e| panic!("{id}: the hub builds: {e}"));
        assert!(
            matches!(res.verdict(&sc), Verdict::Pass),
            "{id} seed {n}:\n{}",
            res.report()
        );
    }
}

macro_rules! scenario_test {
    ($(#[$m:meta])* $name:ident, $id:literal) => {
        $(#[$m])*
        #[test]
        fn $name() {
            run($id);
        }
    };
}

// spec: link-supervision/never-trusted-link-stays-closed
// spec: link-supervision/grandma-after-the-window
// spec: link-supervision/no-search-for-parents-who-never-joined-failure
scenario_test!(
    never_trusted_stays_closed,
    "joining-never-trusted-stays-closed"
);
// spec: link-supervision/join-from-the-baby-device
scenario_test!(rejoin_from_the_baby_ui, "joining-rejoin-from-the-baby-ui");
// spec: link-supervision/mum-lets-grandma-join
scenario_test!(rejoin_from_mum, "joining-rejoin-from-mum");
// spec: link-supervision/parent-returns-by-itself
scenario_test!(released_dad_probes, "joining-released-dad-probes");
// spec: link-supervision/last-parent-drops
scenario_test!(
    total_outage_only_tonights_links,
    "joining-total-outage-only-tonights-links"
);
// spec: link-supervision/baby-device-wi-fi-blip
scenario_test!(baby_wifi_blip, "joining-baby-wifi-blip");
// spec: link-supervision/baby-app-killed-at-03-00-failure-guard
scenario_test!(resume_at_03_00, "joining-resume-at-03-00");
// spec: link-supervision/baby-app-killed-at-03-00-failure-guard
scenario_test!(
    resume_seeded_trusted_in_session,
    "joining-resume-seeded-trusted-in-session"
);
// spec: link-supervision/request-during-an-open-window
scenario_test!(
    request_during_an_open_window,
    "joining-request-during-an-open-window"
);
// spec: link-supervision/rejoin-all-night-attack
scenario_test!(rejoin_all_night, "joining-rejoin-all-night");
scenario_test!(
    stop_clears_trusted_in_session,
    "joining-stop-clears-trusted-in-session"
);
