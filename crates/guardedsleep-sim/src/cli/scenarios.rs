//! Running, checking and exporting scenarios.

use std::path::{Path, PathBuf};

use guardedsleep_sim::lint::lint_trace;
use guardedsleep_sim::scenario::Scenario;
use guardedsleep_sim::trace::TraceOrigin;
use guardedsleep_sim::{
    RunResult, Verdict, load_scenarios, run_scenario, run_scenario_with_canary, scenarios_dir,
    traces_dir,
};

use super::Args;
use crate::USAGE;

pub fn list() -> Result<bool, String> {
    for sc in load_scenarios()? {
        let xf = if sc.expected_fail.is_some() {
            "  [expected_fail]"
        } else {
            ""
        };
        println!("{:<44} {}{xf}", sc.id, sc.description);
    }
    Ok(true)
}

fn find(name: &str) -> Result<Scenario, String> {
    let path = if Path::new(name).exists() {
        PathBuf::from(name)
    } else {
        scenarios_dir().join(format!("{name}.json"))
    };
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    Scenario::parse(&text)
}

fn is_success(verdict: Verdict) -> bool {
    matches!(verdict, Verdict::Pass | Verdict::ExpectedFail)
}

fn print_events(res: &RunResult) {
    for a in &res.world.actors {
        for e in &a.events {
            println!(
                "  [{:>7}] {:<8} {} (contact+{})",
                e.t, a.name, e.ev, e.since_contact
            );
        }
    }
}

/// Writes one trace file per recorded `Link` instance of the run.
fn write_traces(res: &RunResult, sc: &Scenario, seed: u64, dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for rec in &res.world.recs {
        let id = format!("sim-{}-{}-{}-seed{seed}", sc.id, rec.actor, rec.instance);
        let path = dir.join(format!("{id}.json"));
        let origin = TraceOrigin {
            id: &id,
            seed,
            scenario: &sc.id,
        };
        std::fs::write(&path, rec.to_json(&origin)).map_err(|e| e.to_string())?;
        println!("wrote {}", path.display());
    }
    Ok(())
}

pub fn run(args: &Args) -> Result<bool, String> {
    let name = args.first().ok_or(USAGE)?;
    let sc = find(name)?;
    let seed = args
        .opt("--seed")
        .map(|s| s.parse::<u64>().map_err(|e| e.to_string()))
        .transpose()?
        .unwrap_or(sc.seed);
    let out = args.opt("--trace-out").map(PathBuf::from);
    let res = run_scenario(&sc, seed, out.is_some())?;
    println!("{} (seed {seed}, {} ms simulated)", sc.id, res.world.end);
    print!("{}", res.report());
    if args.has("--events") {
        print_events(&res);
    }
    if let Some(dir) = out {
        write_traces(&res, &sc, seed, &dir)?;
    }
    let verdict = res.verdict(&sc);
    println!("=> {verdict:?}");
    Ok(is_success(verdict))
}

/// The seeds of the scenario that do not end in `Pass` or `ExpectedFail`, from 1 up to `seeds`
/// (or the scenario's own `max_seeds`, if lower).
fn failing_seeds(sc: &Scenario, seeds: u64) -> Result<Vec<u64>, String> {
    let mut bad = Vec::new();
    for seed in 1..=sc.max_seeds.map_or(seeds, |m| m.min(seeds)) {
        let res = run_scenario_with_canary(sc, seed)?;
        if !is_success(res.verdict(sc)) {
            bad.push(seed);
        }
    }
    Ok(bad)
}

pub fn check(args: &Args) -> Result<bool, String> {
    let seeds: u64 = args
        .opt("--seeds")
        .map(|s| {
            s.parse()
                .map_err(|e: std::num::ParseIntError| e.to_string())
        })
        .transpose()?
        .unwrap_or(20);
    let mut ok = true;
    for sc in load_scenarios()? {
        let bad = failing_seeds(&sc, seeds)?;
        let tag = if sc.expected_fail.is_some() {
            " (expected_fail)"
        } else {
            ""
        };
        if bad.is_empty() {
            println!("ok    {}{tag}", sc.id);
        } else {
            ok = false;
            println!("FAIL  {}{tag}: seeds {bad:?}", sc.id);
        }
    }
    Ok(ok)
}

/// Exports the traces one scenario names; returns how many it wrote.
fn bless_scenario(sc: &Scenario, dir: &Path) -> Result<usize, String> {
    let res = run_scenario(sc, sc.seed, true)?;
    if !res.clean() {
        return Err(format!(
            "scenario {} does not pass; refusing to export\n{}",
            sc.id,
            res.report()
        ));
    }
    for ex in &sc.export_traces {
        let rec = res
            .world
            .recs
            .iter()
            .find(|r| r.actor == ex.peer && r.instance == ex.instance)
            .ok_or(format!(
                "{}: no trace for {} #{}",
                sc.id, ex.peer, ex.instance
            ))?;
        let origin = TraceOrigin {
            id: &ex.id,
            seed: sc.seed,
            scenario: &sc.id,
        };
        let text = rec.to_json(&origin);
        let errs = lint_trace(&text);
        if !errs.is_empty() {
            return Err(format!("{}: lint failed: {errs:?}", ex.id));
        }
        std::fs::write(dir.join(format!("{}.json", ex.id)), text).map_err(|e| e.to_string())?;
        println!("wrote {}.json ({} steps)", ex.id, rec.steps.len());
    }
    Ok(sc.export_traces.len())
}

pub fn bless(args: &Args) -> Result<bool, String> {
    let dir = args
        .opt("--out")
        .map(PathBuf::from)
        .unwrap_or_else(traces_dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut n = 0;
    for sc in load_scenarios()?
        .iter()
        .filter(|sc| !sc.export_traces.is_empty())
    {
        n += bless_scenario(sc, &dir)?;
    }
    println!("blessed {n} traces into {}", dir.display());
    Ok(true)
}
