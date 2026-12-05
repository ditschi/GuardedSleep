//! `sound-lab policy run`: sweeps every policy over the cached periods. Parameters are chosen on
//! the validation periods (recall of onset and pure-child periods >= 99.5 %, else the best
//! achievable, then the fewest alerts on non-child periods); the test periods are scored once at
//! those parameters. Output: `policy.json` and `policy.md` in the results folder.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};

use crate::policy::{DEADLINE, Draft, Outcome, Params, Series, VARIANTS, Variant, Via, run};
use crate::policy_prep::{ONSETS, SLOTS, SNRS, threads};
use crate::policy_report::report;

pub const TARGET: f64 = 0.995;
/// Largest share of non-child periods that may alert at the "real hold-back" operating point.
const HOLD_ALERT_MAX: f64 = 0.5;
pub const KINDS: [&str; 5] = ["adult_speech", "music_tv", "door_knock", "other", "mix"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Onset,
    Child,
    NonChild,
}

pub struct Period {
    pub kind: Kind,
    pub bg: String,
    pub clip: String,
    pub snr: i32,
    pub onset: f64,
    pub frames: Vec<[f32; SLOTS]>,
    pub secs: f64,
}

pub fn load_split(root: &Path, split: &str) -> Result<Vec<Period>, String> {
    let dir = root.join("policy");
    let meta = std::fs::read_to_string(dir.join(format!("{split}.meta.tsv")))
        .map_err(|e| format!("{e} (run `sound-lab policy prep`)"))?;
    let raw = std::fs::read(dir.join(format!("{split}.bin"))).map_err(|e| e.to_string())?;
    let mut vals = raw
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c));
    let mut out = Vec::new();
    for l in meta.lines().skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        let num = |i: usize| f.get(i).and_then(|v| v.parse::<f64>().ok());
        let frames = num(5).ok_or("bad meta")? as usize;
        let kind = match f.first().copied() {
            Some("onset") => Kind::Onset,
            Some("child") => Kind::Child,
            _ => Kind::NonChild,
        };
        let data: Vec<[f32; SLOTS]> = (0..frames)
            .map(|_| {
                let mut v = [0.0f32; SLOTS];
                v.iter_mut().for_each(|x| *x = vals.next().unwrap_or(0.0));
                v
            })
            .collect();
        out.push(Period {
            kind,
            bg: f.get(1).unwrap_or(&"").to_string(),
            clip: f.get(2).unwrap_or(&"").to_string(),
            snr: num(3).unwrap_or(0.0) as i32,
            onset: num(4).unwrap_or(0.0),
            secs: if kind == Kind::Child { 10.0 } else { 40.0 },
            frames: data,
        });
    }
    Ok(out)
}

/// The periods of a split with their series for one child-class variant.
pub struct Set<'a> {
    pub periods: &'a [Period],
    pub series: Vec<Series>,
}

impl<'a> Set<'a> {
    pub fn new(periods: &'a [Period], v: Variant) -> Self {
        Self {
            periods,
            series: periods
                .iter()
                .map(|p| Series::new(&p.frames, v, p.secs))
                .collect(),
        }
    }

    fn outcomes(&self, p: Params) -> impl Iterator<Item = (&Period, Outcome)> + '_ {
        self.periods
            .iter()
            .zip(&self.series)
            .map(move |(per, s)| (per, run(p, s)))
    }
}

/// An onset period that already alerted before the child began cannot show whether the policy
/// finds a late child: the background alone raised the alarm. Such periods are left out of the
/// recall (and counted separately as "alert before onset").
fn testable(per: &Period, o: &Outcome) -> bool {
    !(per.kind == Kind::Onset && o.alert.is_some_and(|a| a.0 < per.onset))
}

/// Counts of one parameter point.
#[derive(Clone, Default)]
pub struct Agg {
    child_n: usize,
    child_hit: usize,
    nc_n: [usize; 5],
    nc_alert: [usize; 5],
}

impl Agg {
    pub fn recall(&self) -> f64 {
        self.child_hit as f64 / self.child_n.max(1) as f64
    }

    /// Share of non-child periods that alert, averaged over the five background kinds.
    pub fn alert_share(&self) -> f64 {
        let s: Vec<f64> = (0..5)
            .filter(|&k| self.nc_n[k] > 0)
            .map(|k| self.nc_alert[k] as f64 / self.nc_n[k] as f64)
            .collect();
        s.iter().sum::<f64>() / s.len().max(1) as f64
    }
}

pub fn aggregate(p: Params, set: &Set) -> Agg {
    let mut a = Agg::default();
    for (per, o) in set.outcomes(p) {
        let alerted = o.alert.is_some();
        if per.kind == Kind::NonChild {
            let k = KINDS.iter().position(|k| *k == per.bg).unwrap_or(4);
            a.nc_n[k] += 1;
            a.nc_alert[k] += usize::from(alerted);
        } else if testable(per, &o) {
            a.child_n += 1;
            a.child_hit += usize::from(alerted);
        }
    }
    a
}

/// `aggregate` for every parameter point, on up to four threads.
pub fn sweep(grid: &[Params], set: &Set) -> Vec<Agg> {
    let n = threads();
    let chunk = grid.len().div_ceil(n).max(1);
    std::thread::scope(|s| {
        let hs: Vec<_> = grid
            .chunks(chunk)
            .map(|g| s.spawn(move || g.iter().map(|&p| aggregate(p, set)).collect::<Vec<_>>()))
            .collect();
        hs.into_iter()
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    })
}

/// The point that meets the recall target with the fewest alerts on non-child periods; without
/// one, the point with the best recall.
pub fn choose(aggs: &[Agg]) -> usize {
    let key = |a: &Agg| {
        let met = a.recall() >= TARGET;
        (
            !met,
            if met { 0.0 } else { -a.recall() },
            a.alert_share(),
            -a.recall(),
        )
    };
    (0..aggs.len())
        .min_by(|&i, &j| {
            let (a, b) = (key(&aggs[i]), key(&aggs[j]));
            a.0.cmp(&b.0)
                .then(a.1.total_cmp(&b.1))
                .then(a.2.total_cmp(&b.2))
                .then(a.3.total_cmp(&b.3))
        })
        .unwrap_or(0)
}

/// The point with the best recall among those alerting on at most half of the non-child periods
/// (a hold-back that really happens); without one, the point with the fewest alerts.
pub fn choose_hold(aggs: &[Agg]) -> usize {
    let key = |a: &Agg| {
        let over = a.alert_share() > HOLD_ALERT_MAX;
        (over, if over { a.alert_share() } else { -a.recall() })
    };
    (0..aggs.len())
        .min_by(|&i, &j| {
            let (a, b) = (key(&aggs[i]), key(&aggs[j]));
            a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
        })
        .unwrap_or(0)
}

/// 10^(-4 + i/8) for i in 0..32: 1e-4 up to 0.75.
fn thresholds() -> Vec<f32> {
    (0..32).map(|i| 10f32.powf(-4.0 + i as f32 / 8.0)).collect()
}

pub struct Policy {
    pub name: &'static str,
    pub grid: Vec<Params>,
}

fn drafts(t: &[f32]) -> Vec<Draft> {
    let mut out = Vec::new();
    for (i, &hi) in t.iter().enumerate() {
        for &lo in &t[..=i] {
            for p in [0.1, 0.2] {
                for k in [3, 5, 8] {
                    out.push(Draft {
                        hi,
                        lo,
                        p,
                        k,
                        non: None,
                    });
                }
            }
        }
    }
    out
}

fn leaky_grid(t: &[f32]) -> Vec<Params> {
    let mut out = Vec::new();
    for &tref in t {
        for leak in [0.8, 0.9, 0.95] {
            for e in [1.0, 2.0, 4.0, 8.0] {
                out.push(Params::Leaky { tref, leak, e });
            }
        }
    }
    out
}

/// P4 (`dbs` empty) and P5 (one point per loudness step).
fn window_grid(t: &[f32], dbs: &[f32]) -> Vec<Params> {
    let mut out = Vec::new();
    for k in [1, 2, 3, 5] {
        for w in [5.0, 10.0, 20.0] {
            for &x in t {
                if dbs.is_empty() {
                    out.push(Params::TopK { t: x, k, w });
                }
                out.extend(dbs.iter().map(|&d| Params::Reset { t: x, k, w, d }));
            }
        }
    }
    out
}

pub fn policies() -> Vec<Policy> {
    let t = thresholds();
    let p2 = drafts(&t);
    let with_non: Vec<Draft> = p2
        .iter()
        .flat_map(|d| [0.1, 0.3].map(|n| Draft { non: Some(n), ..*d }))
        .collect();
    let single = |f: fn(f32) -> Params| t.iter().map(|&x| f(x)).collect();
    vec![
        Policy {
            name: "P0 mean, end of period",
            grid: single(|t| Params::MeanEnd { t }),
        },
        Policy {
            name: "P0r mean so far",
            grid: single(|t| Params::MeanRun { t }),
        },
        Policy {
            name: "P1 max latch",
            grid: single(|t| Params::Max { t }),
        },
        Policy {
            name: "P2 draft",
            grid: p2.into_iter().map(Params::Draft).collect(),
        },
        Policy {
            name: "P2n draft + non-child score",
            grid: with_non.into_iter().map(Params::Draft).collect(),
        },
        Policy {
            name: "P3 leaky accumulator",
            grid: leaky_grid(&t),
        },
        Policy {
            name: "P4 top-k window",
            grid: window_grid(&t, &[]),
        },
        Policy {
            name: "P5 top-k + loudness rise",
            grid: window_grid(&t, &[3.0, 6.0, 10.0]),
        },
    ]
}

pub fn describe(p: Params) -> String {
    match p {
        Params::MeanEnd { t } | Params::MeanRun { t } | Params::Max { t } => format!("T={t:.2e}"),
        Params::Draft(d) => format!(
            "T_hi={:.2e} T_lo={:.2e} p={} K={}{}",
            d.hi,
            d.lo,
            d.p,
            d.k,
            d.non.map_or(String::new(), |n| format!(" T_non={n}"))
        ),
        Params::Leaky { tref, leak, e } => format!("T_ref={tref:.2e} leak={leak} E={e}"),
        Params::TopK { t, k, w } => format!("T={t:.2e} k={k} W={w}s"),
        Params::Reset { t, k, w, d } => format!("T={t:.2e} k={k} W={w}s D={d}dB"),
    }
}

/// Clopper-Pearson lower bound (95 %, one sided 2.5 %) of a rate with `hits` of `n`.
pub fn cp_lower(hits: usize, n: usize) -> f64 {
    if n == 0 || hits == 0 {
        return 0.0;
    }
    let ln_fact: Vec<f64> = std::iter::once(0.0)
        .chain((1..=n).scan(0.0, |s, i| {
            *s += (i as f64).ln();
            Some(*s)
        }))
        .collect();
    let tail = |p: f64| -> f64 {
        (hits..=n)
            .map(|i| {
                (ln_fact[n] - ln_fact[i] - ln_fact[n - i]
                    + i as f64 * p.ln()
                    + (n - i) as f64 * (1.0 - p).ln())
                .exp()
            })
            .sum()
    };
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..60 {
        let mid = (lo + hi) / 2.0;
        if tail(mid.clamp(1e-12, 1.0 - 1e-12)) < 0.025 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

fn pct(sorted: &[f64], q: f64) -> Value {
    if sorted.is_empty() {
        return Value::Null;
    }
    let i = ((sorted.len() - 1) as f64 * q).round() as usize;
    json!(sorted[i])
}

fn rate(hits: usize, n: usize) -> Value {
    json!({"n": n, "hits": hits, "recall": hits as f64 / n.max(1) as f64, "cp_lower": cp_lower(hits, n)})
}

fn latency(mut v: Vec<f64>) -> Value {
    v.sort_by(f64::total_cmp);
    json!({"n": v.len(), "p50": pct(&v, 0.5), "p95": pct(&v, 0.95), "max": pct(&v, 1.0)})
}

/// The full metrics of one parameter point on one set.
pub fn detail(p: Params, set: &Set) -> Value {
    let outs: Vec<(&Period, Outcome)> = set.outcomes(p).collect();
    let child: Vec<&(&Period, Outcome)> = outs
        .iter()
        .filter(|(p, o)| p.kind != Kind::NonChild && testable(p, o))
        .collect();
    let hit = |o: &Outcome| o.alert.is_some();
    let count = |f: &dyn Fn(&Period) -> bool| {
        let sel: Vec<_> = child.iter().filter(|(p, _)| f(p)).collect();
        rate(sel.iter().filter(|(_, o)| hit(o)).count(), sel.len())
    };
    let clips: BTreeSet<&str> = child.iter().map(|(p, _)| p.clip.as_str()).collect();
    let missed: BTreeSet<&str> = child
        .iter()
        .filter(|(_, o)| !hit(o))
        .map(|(p, _)| p.clip.as_str())
        .collect();
    let onset_lat: Vec<f64> = child
        .iter()
        .filter(|(p, _)| p.kind == Kind::Onset)
        .filter_map(|(p, o)| o.alert.map(|a| a.0 - p.onset))
        .filter(|l| *l >= 0.0)
        .collect();
    let pre = outs.iter().filter(|(p, o)| !testable(p, o)).count();
    let child_lat: Vec<f64> = child
        .iter()
        .filter(|(p, _)| p.kind == Kind::Child)
        .filter_map(|(_, o)| o.alert.map(|a| a.0))
        .collect();
    let deadline_only = child
        .iter()
        .filter(|(_, o)| o.alert.is_some_and(|a| a.1 == Via::Deadline))
        .count();
    let nonchild: Vec<Value> = KINDS
        .iter()
        .map(|k| {
            let ps: Vec<&Outcome> = outs
                .iter()
                .filter(|(p, _)| p.kind == Kind::NonChild && p.bg == *k)
                .map(|(_, o)| o)
                .collect();
            let n = ps.len().max(1) as f64;
            let early = ps.iter().filter(|o| o.alert.is_some_and(|a| a.0 <= DEADLINE)).count();
            let late = ps.iter().filter(|o| o.alert.is_some_and(|a| a.0 > DEADLINE)).count();
            let held: Vec<f64> = ps
                .iter()
                .filter_map(|o| o.hold.map(|h| (o.alert.map_or(40.0, |a| a.0) - h).max(0.0)))
                .collect();
            let first_hold: Vec<f64> = ps.iter().filter_map(|o| o.hold).collect();
            json!({
                "kind": k, "n": ps.len(),
                "alerted_by_deadline": early as f64 / n,
                "alerted_later": late as f64 / n,
                "held_back": (ps.len() - early - late) as f64 / n,
                "mean_hold_s": held.iter().sum::<f64>() / n,
                "mean_first_hold_s": first_hold.iter().sum::<f64>() / first_hold.len().max(1) as f64,
            })
        })
        .collect();
    let onset = |f: &dyn Fn(&Period) -> bool| count(&|p| p.kind == Kind::Onset && f(p));
    let by_snr: Vec<Value> = SNRS
        .iter()
        .map(|&s| json!({"snr": s, "r": onset(&|p| p.snr == s)}))
        .collect();
    let by_onset: Vec<Value> = ONSETS
        .iter()
        .map(|&o| json!({"onset": o, "r": onset(&|p| p.onset == o)}))
        .collect();
    let by_bg: Vec<Value> = ["tv", "mix"]
        .iter()
        .map(|b| json!({"bg": b, "r": onset(&|p| p.bg == *b)}))
        .collect();
    // Latency after onset per SNR and onset, and the worst case (-10 dB under a TV background),
    // over the testable onset periods; `pre` is how many periods of the cell were not testable.
    let cell = |f: &dyn Fn(&Period) -> bool| {
        let lat: Vec<f64> = child
            .iter()
            .filter(|(p, _)| p.kind == Kind::Onset && f(p))
            .filter_map(|(p, o)| o.alert.map(|a| a.0 - p.onset))
            .collect();
        let pre = outs
            .iter()
            .filter(|(p, o)| p.kind == Kind::Onset && f(p) && !testable(p, o))
            .count();
        let mut v = latency(lat);
        v["pre"] = json!(pre);
        v
    };
    let mut cells = Vec::new();
    for s in SNRS {
        for o in ONSETS {
            let mut c = cell(&|p| p.snr == s && p.onset == o);
            c["snr"] = json!(s);
            c["onset"] = json!(o);
            cells.push(c);
        }
    }
    let mut worst = cell(&|p| p.snr == -10 && p.bg == "tv");
    worst["recall"] = onset(&|p| p.snr == -10 && p.bg == "tv");
    json!({
        "latency_cells": cells,
        "worst_case_tv_m10": worst,
        "child_periods": rate(child.iter().filter(|(_, o)| hit(o)).count(), child.len()),
        "child_clips": rate(clips.len() - missed.len(), clips.len()),
        "pure_child": count(&|p| p.kind == Kind::Child),
        "onset_all": count(&|p| p.kind == Kind::Onset),
        "by_snr": by_snr,
        "by_onset": by_onset,
        "by_bg": by_bg,
        "latency_after_onset": latency(onset_lat),
        "alert_before_onset": pre,
        "latency_pure_child": latency(child_lat),
        "deadline_only_share": deadline_only as f64 / child.len().max(1) as f64,
        "nonchild": nonchild,
    })
}

/// Test points not beaten by another one in both recall and alert share, as `[held back, recall]`.
fn frontier(aggs: &[Agg]) -> Vec<[f64; 2]> {
    let mut pts: Vec<[f64; 2]> = aggs
        .iter()
        .map(|a| [1.0 - a.alert_share(), a.recall()])
        .collect();
    pts.sort_by(|a, b| b[0].total_cmp(&a[0]).then(b[1].total_cmp(&a[1])));
    let mut best = -1.0;
    pts.retain(|p| {
        let keep = p[1] > best;
        best = best.max(p[1]);
        keep
    });
    pts
}

pub fn run_all(root: &Path, out: &Path) -> Result<(), String> {
    let (val, test) = (load_split(root, "val")?, load_split(root, "test")?);
    let mut rows = Vec::new();
    for pol in policies() {
        for v in VARIANTS {
            let (vs, ts) = (Set::new(&val, v), Set::new(&test, v));
            let va = sweep(&pol.grid, &vs);
            let ta = sweep(&pol.grid, &ts);
            let i = choose(&va);
            let p = pol.grid[i];
            let h = choose_hold(&va);
            eprintln!("{} / {}: {}", pol.name, v.name(), describe(p));
            rows.push(json!({
                "policy": pol.name, "variant": v.name(), "params": describe(p),
                "val": {"recall": va[i].recall(), "alert_share": va[i].alert_share(), "meets_target": va[i].recall() >= TARGET},
                "test_point": {"recall": ta[i].recall(), "alert_share": ta[i].alert_share()},
                "test": detail(p, &ts),
                "hold50": {
                    "params": describe(pol.grid[h]),
                    "val": {"recall": va[h].recall(), "alert_share": va[h].alert_share()},
                    "test": detail(pol.grid[h], &ts),
                },
                "frontier_test": frontier(&ta),
            }));
        }
    }
    let n = |p: &[Period], k: Kind| p.iter().filter(|x| x.kind == k).count();
    let doc = json!({
        "target_val_recall": TARGET, "deadline_s": DEADLINE,
        "counts": {
            "val": {"onset": n(&val, Kind::Onset), "child": n(&val, Kind::Child), "nonchild": n(&val, Kind::NonChild)},
            "test": {"onset": n(&test, Kind::Onset), "child": n(&test, Kind::Child), "nonchild": n(&test, Kind::NonChild)},
        },
        "results": rows,
    });
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    std::fs::write(
        out.join("policy.json"),
        serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let findings = std::fs::read_to_string(out.join("policy-findings.md")).ok();
    std::fs::write(out.join("policy.md"), report(&doc, findings.as_deref()))
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cp_lower_matches_known_values() {
        // 0 of n misses: lower bound of the hit rate is 0.025^(1/n) (rule of three: ~1 - 3.7/n).
        assert!((cp_lower(600, 600) - 0.025f64.powf(1.0 / 600.0)).abs() < 1e-6);
        // 8 of 10: the exact interval is [0.4439, 0.9748].
        assert!((cp_lower(8, 10) - 0.4439).abs() < 1e-3);
    }

    #[test]
    fn choose_prefers_the_target_then_fewer_alerts() {
        let a = |hit, alert| Agg {
            child_n: 1000,
            child_hit: hit,
            nc_n: [10, 0, 0, 0, 0],
            nc_alert: [alert, 0, 0, 0, 0],
        };
        // index 0 misses the target, 1 meets it with 5 alerts, 2 meets it with 2.
        assert_eq!(choose(&[a(990, 0), a(996, 5), a(999, 2)]), 2);
        // none meets it: best recall wins.
        assert_eq!(choose(&[a(900, 0), a(950, 9)]), 1);
    }

    #[test]
    fn the_grids_have_the_expected_size() {
        let sizes: Vec<usize> = policies().iter().map(|p| p.grid.len()).collect();
        assert_eq!(sizes[2], 32);
        assert_eq!(sizes[3] * 2, sizes[4]);
        assert_eq!(sizes[6], 12 * 32);
        assert_eq!(sizes[7], 36 * 32);
    }
}
