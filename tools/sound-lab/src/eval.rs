//! Zero-shot and head evaluation. Threshold from the validation rows (child recall >= 0.98), metrics
//! on the test rows, which are never used for any choice.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use guardedsleep_sound::groups::group_max;

use crate::features::{MODELS, ModelSpec, Scored, scored};
use crate::head::{self, Trained};
use crate::manifest::{GROUPS, Row, from_tsv};

const TARGET_RECALL: f64 = 0.98;
const MIN_CHILD_TEST: usize = 100;
const CHILD: usize = 0;
const MUSIC_TV: usize = 2;

pub fn counts(rows: &[Row]) -> String {
    let mut m: BTreeMap<(String, String), usize> = BTreeMap::new();
    for r in rows {
        *m.entry((r.split.clone(), GROUPS[r.group].to_string()))
            .or_default() += 1;
    }
    m.iter()
        .map(|((s, g), n)| format!("{s:>5} {g:<13} {n}"))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn load_rows(data: &Path) -> Result<Vec<Row>, String> {
    let rows = from_tsv(
        &std::fs::read_to_string(data.join("manifest.tsv"))
            .map_err(|e| format!("manifest.tsv: {e} (run prep.sh)"))?,
    );
    if rows.is_empty() {
        return Err("empty manifest".into());
    }
    Ok(rows)
}

fn threads() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get().min(4))
}

fn idx(rows: &[Row], split: &str) -> Vec<usize> {
    (0..rows.len())
        .filter(|&i| rows[i].split == split)
        .collect()
}

pub fn train_all(root: &Path, data: &Path, out: &Path) -> Result<(), String> {
    let rows = load_rows(data)?;
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    for spec in &MODELS {
        let Some(sc) = try_scored(root, data, spec, &rows) else {
            continue;
        };
        let (tr, va) = (idx(&rows, "train"), idx(&rows, "val"));
        let pick = |ix: &[usize]| -> (Vec<&[f32]>, Vec<usize>) {
            (
                ix.iter().map(|&i| sc.x[i].as_slice()).collect(),
                ix.iter().map(|&i| rows[i].group).collect(),
            )
        };
        let ((tx, tg), (vx, vg)) = (pick(&tr), pick(&va));
        let t = head::train(&tx, &tg, &vx, &vg);
        println!(
            "{}: head trained on {} clips, lambda {}",
            spec.id,
            tr.len(),
            t.lambda
        );
        std::fs::write(
            out.join(format!("head-{}.json", spec.id)),
            head::to_json(&t),
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn try_scored(root: &Path, data: &Path, spec: &ModelSpec, rows: &[Row]) -> Option<Scored> {
    match scored(root, data, spec, rows, threads()) {
        Ok(s) => Some(s),
        Err(e) => {
            eprintln!("skipping {}: {e}", spec.id);
            None
        }
    }
}

struct Variant {
    name: String,
    /// Per row: the five group scores.
    g: Vec<[f64; 5]>,
}

fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z).exp())
}

fn head_variant(sc: &Scored, h: &Trained) -> Variant {
    let g =
        sc.x.iter()
            .map(|x| {
                let mut o = [0.0; 5];
                for (k, slot) in o.iter_mut().enumerate() {
                    let z: f64 = h.weights[k]
                        .iter()
                        .zip(x)
                        .map(|(a, b)| f64::from(*a) * f64::from(*b))
                        .sum::<f64>()
                        + f64::from(h.bias[k]);
                    *slot = sigmoid(z);
                }
                o
            })
            .collect();
    Variant {
        name: "head".into(),
        g,
    }
}

fn zero_shot(sc: &Scored) -> Variant {
    let g =
        sc.x.iter()
            .map(|x| group_max(&sc.labels, x).map(f64::from))
            .collect();
    Variant {
        name: "zero-shot".into(),
        g,
    }
}

fn read_head(path: &Path) -> Option<Trained> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    let rows = v["weights"]
        .as_array()?
        .iter()
        .map(|r| {
            r.as_array().map(|a| {
                a.iter()
                    .filter_map(|x| x.as_f64().map(|f| f as f32))
                    .collect()
            })
        })
        .collect::<Option<Vec<Vec<f32>>>>()?;
    let bias = v["bias"]
        .as_array()?
        .iter()
        .filter_map(|x| x.as_f64().map(|f| f as f32))
        .collect();
    Some(Trained {
        weights: rows,
        bias,
        lambda: 0.0,
    })
}

/// Highest threshold keeping at least `TARGET_RECALL` of the positives at or above it.
fn threshold(mut pos: Vec<f64>) -> f64 {
    pos.sort_by(f64::total_cmp);
    let k = (pos.len() as f64 * (1.0 - TARGET_RECALL)).floor() as usize;
    pos.get(k).copied().unwrap_or(0.0)
}

fn argmax(g: &[f64; 5]) -> usize {
    (0..5).fold(0, |b, i| if g[i] > g[b] { i } else { b })
}

fn share(n: usize, d: usize) -> f64 {
    if d == 0 {
        f64::NAN
    } else {
        n as f64 / d as f64
    }
}

/// Mean over the non-child groups of the share of test clips whose child score is below `cutoff`.
fn mean_held_back_at(v: &Variant, rows: &[Row], test: &[usize], cutoff: f64) -> f64 {
    let shares: Vec<f64> = (1..5)
        .filter_map(|g| {
            let ix: Vec<usize> = test
                .iter()
                .copied()
                .filter(|&i| rows[i].group == g)
                .collect();
            let below = ix.iter().filter(|&&i| v.g[i][CHILD] < cutoff).count();
            Some(share(below, ix.len())).filter(|x| x.is_finite())
        })
        .collect();
    shares.iter().sum::<f64>() / shares.len().max(1) as f64
}

struct Metrics {
    /// Diagnostic only: the cutoff that gives child recall 0.98 on test itself, and what it holds back.
    oracle_cutoff: f64,
    oracle_mean_held_back: f64,
    model: String,
    variant: String,
    threshold: f64,
    val_child: usize,
    test_child: usize,
    child_recall: f64,
    recall_by_source: Vec<(String, usize, f64)>,
    held_back: Vec<(String, usize, f64)>,
    macro_held_back: f64,
    child_to_music_tv: f64,
    median_ms: f64,
    indicative: bool,
}

fn metrics(model: &str, v: &Variant, rows: &[Row], median_ms: f64) -> Metrics {
    let child_scores = |ix: &[usize]| {
        ix.iter()
            .filter(|&&i| rows[i].group == CHILD)
            .map(|&i| v.g[i][CHILD])
            .collect::<Vec<_>>()
    };
    let val = idx(rows, "val");
    let test = idx(rows, "test");
    let val_pos = child_scores(&val);
    let cutoff = threshold(val_pos.clone());
    let child_test: Vec<usize> = test
        .iter()
        .copied()
        .filter(|&i| rows[i].group == CHILD)
        .collect();
    let hit = |i: usize| v.g[i][CHILD] >= cutoff;
    let mut sources: Vec<String> = child_test.iter().map(|&i| rows[i].source.clone()).collect();
    sources.sort();
    sources.dedup();
    let recall_by_source = sources
        .iter()
        .map(|s| {
            let ix: Vec<usize> = child_test
                .iter()
                .copied()
                .filter(|&i| &rows[i].source == s)
                .collect();
            (
                s.clone(),
                ix.len(),
                share(ix.iter().filter(|&&i| hit(i)).count(), ix.len()),
            )
        })
        .collect();
    let held_back: Vec<(String, usize, f64)> = (1..5)
        .map(|g| {
            let ix: Vec<usize> = test
                .iter()
                .copied()
                .filter(|&i| rows[i].group == g)
                .collect();
            (
                GROUPS[g].to_string(),
                ix.len(),
                share(ix.iter().filter(|&&i| !hit(i)).count(), ix.len()),
            )
        })
        .collect();
    let valid: Vec<f64> = held_back
        .iter()
        .map(|h| h.2)
        .filter(|x| x.is_finite())
        .collect();
    let oracle_cutoff = threshold(
        child_test
            .iter()
            .map(|&i| v.g[i][CHILD])
            .collect::<Vec<_>>(),
    );
    Metrics {
        oracle_cutoff,
        oracle_mean_held_back: mean_held_back_at(v, rows, &test, oracle_cutoff),
        model: model.into(),
        variant: v.name.clone(),
        threshold: cutoff,
        val_child: val_pos.len(),
        test_child: child_test.len(),
        child_recall: share(
            child_test.iter().filter(|&&i| hit(i)).count(),
            child_test.len(),
        ),
        recall_by_source,
        macro_held_back: valid.iter().sum::<f64>() / valid.len().max(1) as f64,
        held_back,
        child_to_music_tv: share(
            child_test
                .iter()
                .filter(|&&i| argmax(&v.g[i]) == MUSIC_TV)
                .count(),
            child_test.len(),
        ),
        median_ms,
        indicative: child_test.len() < MIN_CHILD_TEST,
    }
}

fn pct(x: f64) -> String {
    if x.is_finite() {
        format!("{:.1} %", x * 100.0)
    } else {
        "n/a".into()
    }
}

fn report(ms: &[Metrics], winner: &str, note: &str) -> String {
    let mut s = String::from(
        "# Sound model comparison (host)\n\nThreshold: highest value keeping child recall >= 0.98 on validation. Held back = share of non-child test clips below the threshold (higher is better). Oracle columns are a diagnostic, not used for selection: the cutoff that gives child recall 0.98 on test itself, and the mean held back at that cutoff.\n\n",
    );
    s.push_str("| model | variant | val cutoff | child recall (test) | held back: adult speech | music/TV | door/knock | other | mean held back | oracle cutoff | oracle mean held back | child->music/TV | ms/clip |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for m in ms {
        let hb = |i: usize| pct(m.held_back[i].2);
        let _ = writeln!(
            s,
            "| {} | {} | {:.2e} | {} (n={}) | {} | {} | {} | {} | {} | {:.2e} | {} | {} | {:.0} |",
            m.model,
            m.variant,
            m.threshold,
            pct(m.child_recall),
            m.test_child,
            hb(0),
            hb(1),
            hb(2),
            hb(3),
            pct(m.macro_held_back),
            m.oracle_cutoff,
            pct(m.oracle_mean_held_back),
            pct(m.child_to_music_tv),
            m.median_ms
        );
    }
    let _ = writeln!(s, "\nChild recall by test source:\n");
    for m in ms {
        let parts: Vec<String> = m
            .recall_by_source
            .iter()
            .map(|(n, c, r)| format!("{n} {} (n={c})", pct(*r)))
            .collect();
        let _ = writeln!(s, "- {} {}: {}", m.model, m.variant, parts.join(", "));
    }
    if ms.iter().any(|m| m.indicative) {
        let _ = writeln!(
            s,
            "\nIndicative only: fewer than {MIN_CHILD_TEST} child test clips."
        );
    }
    let _ = writeln!(s, "\n**Winner: {winner}.** {note}");
    s
}

fn json(ms: &[Metrics], winner: &str, note: &str) -> String {
    let arr: Vec<serde_json::Value> = ms
        .iter()
        .map(|m| {
            let f = |x: f64| if x.is_finite() { serde_json::json!(x) } else { serde_json::Value::Null };
            serde_json::json!({
                "model": m.model, "variant": m.variant, "threshold": m.threshold,
                "val_child": m.val_child, "test_child": m.test_child, "indicative": m.indicative,
                "child_recall": f(m.child_recall),
                "child_recall_by_source": m.recall_by_source.iter().map(|(n, c, r)| serde_json::json!({"source": n, "n": c, "recall": f(*r)})).collect::<Vec<_>>(),
                "held_back": m.held_back.iter().map(|(n, c, r)| serde_json::json!({"group": n, "n": c, "share": f(*r)})).collect::<Vec<_>>(),
                "mean_held_back": f(m.macro_held_back),
                "oracle_cutoff": m.oracle_cutoff,
                "oracle_mean_held_back": f(m.oracle_mean_held_back),
                "child_to_music_tv": f(m.child_to_music_tv),
                "median_ms_per_clip": m.median_ms,
            })
        })
        .collect();
    serde_json::to_string_pretty(
        &serde_json::json!({"results": arr, "winner": winner, "note": note}),
    )
    .unwrap_or_default()
        + "\n"
}

/// Winner per design section 4: best mean held-back share among entries with child recall >= 0.98
/// (a head only when it beats its own zero-shot); ties go to lower latency. Without such an entry
/// the highest child recall wins (D14).
fn pick(ms: &[Metrics]) -> (String, String) {
    let ok = |m: &&&Metrics| m.child_recall >= TARGET_RECALL;
    let candidates: Vec<&Metrics> = ms
        .iter()
        .filter(|m| {
            m.variant == "zero-shot"
                || ms
                    .iter()
                    .find(|z| z.model == m.model && z.variant == "zero-shot")
                    .is_some_and(|z| {
                        m.macro_held_back > z.macro_held_back && m.child_recall >= TARGET_RECALL
                    })
        })
        .collect();
    let best = candidates.iter().filter(ok).max_by(|a, b| {
        a.macro_held_back
            .total_cmp(&b.macro_held_back)
            .then(b.median_ms.total_cmp(&a.median_ms))
    });
    match best {
        Some(m) => (
            format!("{} {}", m.model, m.variant),
            "Best mean held-back share with child recall >= 0.98 on test.".into(),
        ),
        None => {
            let m = candidates
                .iter()
                .max_by(|a, b| a.child_recall.total_cmp(&b.child_recall));
            (
                m.map_or("none".into(), |m| format!("{} {}", m.model, m.variant)),
                "No entry reaches child recall >= 0.98 on test: highest child recall wins (D14)."
                    .into(),
            )
        }
    }
}

pub fn eval_all(root: &Path, data: &Path, out: &Path) -> Result<(), String> {
    let rows = load_rows(data)?;
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let mut ms = Vec::new();
    for spec in &MODELS {
        let Some(sc) = try_scored(root, data, spec, &rows) else {
            continue;
        };
        ms.push(metrics(spec.id, &zero_shot(&sc), &rows, sc.median_ms));
        if let Some(h) = read_head(&out.join(format!("head-{}.json", spec.id))) {
            ms.push(metrics(
                spec.id,
                &head_variant(&sc, &h),
                &rows,
                sc.median_ms,
            ));
        }
    }
    let (winner, note) = pick(&ms);
    std::fs::write(out.join("results.md"), report(&ms, &winner, &note))
        .map_err(|e| e.to_string())?;
    std::fs::write(out.join("results.json"), json(&ms, &winner, &note))
        .map_err(|e| e.to_string())?;
    println!("{}", report(&ms, &winner, &note));
    Ok(())
}
