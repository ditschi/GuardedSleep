//! The markdown of `policy.md`, rendered from the `policy.json` document.

use std::fmt::Write as _;

use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn pct(x: f64) -> String {
    format!("{:.1} %", x * 100.0)
}

fn secs(v: &Value) -> String {
    v.as_f64().map_or("-".into(), |x| format!("{x:.1}"))
}

/// `recall % (n)` with the lower confidence bound.
fn rate(r: &Value) -> String {
    format!(
        "{} (>= {}, n={})",
        pct(f(&r["recall"])),
        pct(f(&r["cp_lower"])),
        r["n"]
    )
}

fn lat(l: &Value) -> String {
    format!(
        "{} / {} / {}",
        secs(&l["p50"]),
        secs(&l["p95"]),
        secs(&l["max"])
    )
}

fn held_macro(r: &Value) -> f64 {
    let k = r["test"]["nonchild"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    k.iter().map(|x| f(&x["held_back"])).sum::<f64>() / k.len().max(1) as f64
}

/// Per policy the child-class variant that did best on validation.
fn headline(rows: &[Value]) -> Vec<&Value> {
    let mut names: Vec<&str> = rows.iter().filter_map(|r| r["policy"].as_str()).collect();
    names.dedup();
    names
        .iter()
        .filter_map(|n| {
            rows.iter().filter(|r| r["policy"] == *n).min_by(|a, b| {
                let key = |r: &Value| {
                    (
                        !r["val"]["meets_target"].as_bool().unwrap_or(false),
                        f(&r["val"]["alert_share"]),
                    )
                };
                let (x, y) = (key(a), key(b));
                x.0.cmp(&y.0).then(x.1.total_cmp(&y.1))
            })
        })
        .collect()
}

fn table(out: &mut String, head: &[&str], rows: Vec<Vec<String>>) {
    let _ = writeln!(out, "| {} |", head.join(" | "));
    let _ = writeln!(out, "|{}|", vec![" --- "; head.len()].join("|"));
    for r in rows {
        let _ = writeln!(out, "| {} |", r.join(" | "));
    }
    out.push('\n');
}

fn headline_tables(out: &mut String, top: &[&Value]) {
    out.push_str("## Headline (test periods, parameters chosen on validation)\n\n");
    out.push_str("Recall is over onset and pure-child periods; `>=` is the Clopper-Pearson 95 % lower bound over independent child clips (a clip counts as missed if any of its periods is). Latency is seconds after the child onset (p50 / p95 / max). Held back is the share of pure non-child periods (40 s) that never alerted.\n\n");
    let head = [
        "policy",
        "child classes",
        "chosen on val",
        "val recall",
        "test recall (clips)",
        "latency after onset",
        "held back (macro)",
        "adult",
        "music/TV",
        "door",
        "other",
        "mixed",
    ];
    let rows = top
        .iter()
        .map(|r| {
            let nc = r["test"]["nonchild"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let mut row = vec![
                r["policy"].as_str().unwrap_or("").to_string(),
                r["variant"].as_str().unwrap_or("").to_string(),
                format!("`{}`", r["params"].as_str().unwrap_or("")),
                pct(f(&r["val"]["recall"])),
                rate(&r["test"]["child_clips"]),
                lat(&r["test"]["latency_after_onset"]),
                pct(held_macro(r)),
            ];
            row.extend(nc.iter().map(|k| pct(f(&k["held_back"]))));
            row
        })
        .collect();
    table(out, &head, rows);
}

fn recall_tables(out: &mut String, top: &[&Value]) {
    out.push_str("## Recall by SNR, onset time and background (headline rows)\n\n");
    out.push_str("Onset periods only (one random onset per clip and SNR). `n` is the number of periods in the cell, not of independent clips.\n\n");
    for (key, label, name) in [
        ("by_snr", "SNR dB", "snr"),
        ("by_onset", "onset s", "onset"),
        ("by_bg", "background", "bg"),
    ] {
        let cells: Vec<Value> = top[0]["test"][key].as_array().cloned().unwrap_or_default();
        let mut head = vec!["policy".to_string()];
        head.extend(
            cells
                .iter()
                .map(|c| format!("{label} {}", c[name].to_string().trim_matches('"'))),
        );
        let rows = top
            .iter()
            .map(|r| {
                let mut row = vec![format!(
                    "{} ({})",
                    r["policy"].as_str().unwrap_or(""),
                    r["variant"].as_str().unwrap_or("")
                )];
                row.extend(
                    r["test"][key]
                        .as_array()
                        .cloned()
                        .unwrap_or_default()
                        .iter()
                        .map(|c| rate(&c["r"])),
                );
                row
            })
            .collect();
        table(
            out,
            &head.iter().map(String::as_str).collect::<Vec<_>>(),
            rows,
        );
    }
}

fn cells_table(out: &mut String, top: &[&Value]) {
    out.push_str("## Latency after a late onset (headline rows)\n\n");
    out.push_str("Median latency in seconds after the child onset (testable onset periods only, see Method), cell `p50 (n)`; the last two columns are the worst case, SNR -10 dB under a TV background (recall with n, and the median latency).\n\n");
    let mut head = vec!["policy / onset s".to_string()];
    head.extend(SNR_COLS.iter().map(|s| format!("SNR {s}")));
    head.push("-10 dB TV recall".to_string());
    head.push("-10 dB TV p50".to_string());
    let mut rows = Vec::new();
    for r in top {
        for o in [3.0, 15.0, 28.0] {
            let cells = r["test"]["latency_cells"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let mut row = vec![format!(
                "{} ({}) / {o}",
                r["policy"].as_str().unwrap_or(""),
                r["variant"].as_str().unwrap_or("")
            )];
            for s in SNR_COLS {
                let c = cells
                    .iter()
                    .find(|c| c["snr"].as_i64() == Some(s) && c["onset"].as_f64() == Some(o));
                row.push(c.map_or(String::new(), |c| {
                    format!(
                        "{} ({})",
                        c["p50"].as_f64().map_or("-".into(), |v| format!("{v:.1}")),
                        c["n"]
                    )
                }));
            }
            let w = &r["test"]["worst_case_tv_m10"];
            row.push(rate(&w["recall"]));
            row.push(w["p50"].as_f64().map_or("-".into(), |v| format!("{v:.1}")));
            rows.push(row);
        }
    }
    table(
        out,
        &head.iter().map(String::as_str).collect::<Vec<_>>(),
        rows,
    );
}

/// The operating point that really holds back (<= 50 % of non-child periods alert on validation).
fn hold_table(out: &mut String, top: &[&Value]) {
    out.push_str("## Operating point with a real hold-back (test)\n\n");
    out.push_str("The headline points sit at thresholds so low that almost every background alerts. This table picks on validation, per policy, the point with the best recall among those alerting on at most half of the non-child periods, and scores it once on test. `late child` is the 28 s onset (a child starting inside held-back noise); `-10 dB TV` the worst case. Recall is over testable onset periods (n in brackets), pure child periods and the clips.\n\n");
    let head = [
        "policy (child classes)",
        "chosen on val",
        "recall clips",
        "pure child",
        "onset",
        "late child (28 s)",
        "-10 dB TV",
        "latency after onset p50 / p95 / max",
        "alert before onset",
        "held back adult / music-TV / door / other / mixed",
    ];
    let mut rows = Vec::new();
    for r in top {
        let h = &r["hold50"];
        let t = &h["test"];
        let late = t["by_onset"]
            .as_array()
            .and_then(|a| a.iter().find(|c| c["onset"].as_f64() == Some(28.0)))
            .map_or(String::new(), |c| rate(&c["r"]));
        let held = t["nonchild"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|k| pct(f(&k["held_back"])))
            .collect::<Vec<_>>()
            .join(" / ");
        rows.push(vec![
            format!(
                "{} ({})",
                r["policy"].as_str().unwrap_or(""),
                r["variant"].as_str().unwrap_or("")
            ),
            format!("`{}`", h["params"].as_str().unwrap_or("")),
            rate(&t["child_clips"]),
            rate(&t["pure_child"]),
            rate(&t["onset_all"]),
            late,
            rate(&t["worst_case_tv_m10"]["recall"]),
            lat(&t["latency_after_onset"]),
            t["alert_before_onset"].to_string(),
            held,
        ]);
    }
    table(out, &head, rows);
}

fn timing_table(out: &mut String, top: &[&Value]) {
    out.push_str("## Timing and non-child detail (headline rows)\n\n");
    out.push_str("Pure child periods are 10 s. `alerted <= 5 s` counts alerts up to the decision deadline, `later` those after it (a held-back period that alerted on re-check). `first hold` is the mean time of the hold-back verdict (trigger-only policies: the deadline itself). `mean hold` is the time between that verdict and the alert or the period end (40 s), averaged over all periods of the kind.\n\n");
    let head = [
        "policy",
        "pure child latency p50 / p95 / max",
        "alert before onset",
        "alerts only via deadline",
        "kind",
        "alerted <= 5 s",
        "later",
        "held back",
        "first hold s",
        "mean hold s",
    ];
    let mut rows = Vec::new();
    for r in top {
        for k in r["test"]["nonchild"]
            .as_array()
            .cloned()
            .unwrap_or_default()
        {
            rows.push(vec![
                format!(
                    "{} ({})",
                    r["policy"].as_str().unwrap_or(""),
                    r["variant"].as_str().unwrap_or("")
                ),
                lat(&r["test"]["latency_pure_child"]),
                r["test"]["alert_before_onset"].to_string(),
                pct(f(&r["test"]["deadline_only_share"])),
                k["kind"].as_str().unwrap_or("").to_string(),
                pct(f(&k["alerted_by_deadline"])),
                pct(f(&k["alerted_later"])),
                pct(f(&k["held_back"])),
                format!("{:.1}", f(&k["mean_first_hold_s"])),
                format!("{:.1}", f(&k["mean_hold_s"])),
            ]);
        }
    }
    table(out, &head, rows);
}

fn all_variants(out: &mut String, rows: &[Value]) {
    out.push_str("## All policies and child-class variants (test)\n\n");
    let head = [
        "policy",
        "child classes",
        "chosen on val",
        "val recall",
        "test recall (clips)",
        "onset recall",
        "held back (macro)",
    ];
    let body = rows
        .iter()
        .map(|r| {
            vec![
                r["policy"].as_str().unwrap_or("").to_string(),
                r["variant"].as_str().unwrap_or("").to_string(),
                format!("`{}`", r["params"].as_str().unwrap_or("")),
                format!(
                    "{}{}",
                    pct(f(&r["val"]["recall"])),
                    if r["val"]["meets_target"].as_bool().unwrap_or(false) {
                        ""
                    } else {
                        " (target missed)"
                    }
                ),
                rate(&r["test"]["child_clips"]),
                rate(&r["test"]["onset_all"]),
                pct(held_macro(r)),
            ]
        })
        .collect();
    table(out, &head, body);
}

/// `findings` is the hand-written summary (`policy-findings.md` in the results folder), if any.
pub fn report(doc: &Value, findings: Option<&str>) -> String {
    let rows: Vec<Value> = doc["results"].as_array().cloned().unwrap_or_default();
    let top = headline(&rows);
    let c = &doc["counts"];
    let mut out = String::from("# Classifier policy measurements (YAMNet zero-shot)\n\n");
    if let Some(t) = findings {
        out.push_str(t);
        out.push('\n');
    }
    let _ = writeln!(
        out,
        "Generated by `sound-lab policy prep` and `sound-lab policy run`; the numbers come from `policy.json`. Periods on validation: {} onset, {} pure child, {} pure non-child; on test: {} onset, {} pure child, {} pure non-child. Decision deadline {} s (the gate hold). Parameters are chosen on validation (period recall >= {} on onset and pure-child periods, then the fewest alerts on non-child periods) and scored once on test.\n",
        c["val"]["onset"],
        c["val"]["child"],
        c["val"]["nonchild"],
        c["test"]["onset"],
        c["test"]["child"],
        c["test"]["nonchild"],
        doc["deadline_s"],
        pct(f(&doc["target_val_recall"])),
    );
    headline_tables(&mut out, &top);
    recall_tables(&mut out, &top);
    hold_table(&mut out, &top);
    cells_table(&mut out, &top);
    timing_table(&mut out, &top);
    all_variants(&mut out, &rows);
    out.push_str(METHOD);
    out
}

const SNR_COLS: [i64; 5] = [-10, -5, 0, 5, 10];
const METHOD: &str = include_str!("policy_method.md");
