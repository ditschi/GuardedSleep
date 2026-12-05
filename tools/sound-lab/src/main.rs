//! Host tool of `spike-sound-classification`.
//!
//!   sound-lab manifest-list     FSD50K picks from the metadata under <data>/meta -> fsd-rows.tsv, fsd-fetch.txt
//!   sound-lab manifest-build    drops rows whose clip is missing, adds the folder sources, writes
//!                               manifest.tsv and CREDITS.md, checks the licences
//!   sound-lab train             trains one linear head per model on the train rows
//!   sound-lab eval              zero-shot and head per model: threshold on val, metrics on test
//!   sound-lab policy prep       synthetic loud periods (child onset inside non-child noise, pure child,
//!                               pure non-child) scored per YAMNet frame into <root>/policy/; resumable per
//!                               split (`--force` rebuilds, `--limit N` is a smoke test with N child clips)
//!   sound-lab policy run        sweeps the alert policies over that cache: parameters from the val periods,
//!                               test reported once -> policy.json and policy.md in --out
//! Root: `GS_SOUND_CACHE` or `~/.cache/guardedsleep/sound-lab`; data in `<root>/data`.
//! Results: `--out <dir>` (default `openspec/changes/spike-sound-classification/results`).

mod audio;
mod eval;
mod features;
mod head;
mod manifest;
mod policy;
mod policy_prep;
mod policy_report;
mod policy_run;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    std::env::var_os("GS_SOUND_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join(".cache/guardedsleep/sound-lab")
        })
}

fn read(p: &Path) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}

type Info = BTreeMap<String, serde_json::Value>;

fn license_map(data: &Path) -> Result<(Info, BTreeMap<String, String>), String> {
    let mut info = BTreeMap::new();
    for f in ["dev_clips_info_FSD50K.json", "eval_clips_info_FSD50K.json"] {
        let v: BTreeMap<String, serde_json::Value> =
            serde_json::from_str(&read(&data.join("meta").join(f))?).map_err(|e| e.to_string())?;
        info.extend(v);
    }
    let lic = info
        .iter()
        .map(|(k, v)| (k.clone(), v["license"].as_str().unwrap_or("").to_string()))
        .collect();
    Ok((info, lic))
}

fn manifest_list(data: &Path) -> Result<(), String> {
    let (_, lic) = license_map(data)?;
    let dev = manifest::parse_fsd_csv(&read(&data.join("meta/dev.csv"))?, "train");
    let eval = manifest::parse_fsd_csv(&read(&data.join("meta/eval.csv"))?, "test");
    let rows = manifest::fsd_rows(&dev, &eval, &lic);
    manifest::check(&rows)?;
    std::fs::write(data.join("fsd-rows.tsv"), manifest::to_tsv(&rows))
        .map_err(|e| e.to_string())?;
    let fetch: String = rows
        .iter()
        .map(|r| {
            format!(
                "{}\n",
                r.path.trim_start_matches("fsd/").trim_end_matches(".wav")
            )
        })
        .collect();
    std::fs::write(data.join("fsd-fetch.txt"), fetch).map_err(|e| e.to_string())?;
    std::fs::write(
        data.join("fsd-range-bytes"),
        manifest::RANGE_BYTES.to_string(),
    )
    .map_err(|e| e.to_string())?;
    println!("{} FSD50K clips to fetch", rows.len());
    Ok(())
}

fn manifest_build(data: &Path) -> Result<(), String> {
    let (info, _) = license_map(data)?;
    let mut rows: Vec<manifest::Row> = manifest::from_tsv(&read(&data.join("fsd-rows.tsv"))?)
        .into_iter()
        .filter(|r| data.join(&r.path).is_file())
        .collect();
    rows.extend(manifest::scan_folders(data));
    manifest::check(&rows)?;
    std::fs::write(data.join("manifest.tsv"), manifest::to_tsv(&rows))
        .map_err(|e| e.to_string())?;
    std::fs::write(data.join("CREDITS.md"), manifest::credits(&rows, &info))
        .map_err(|e| e.to_string())?;
    println!("{}", eval::counts(&rows));
    Ok(())
}

fn policy(args: &[String], root: &Path, data: &Path, out: &Path) -> Result<(), String> {
    let limit = args
        .iter()
        .position(|a| a == "--limit")
        .and_then(|i| args.get(i + 1))
        .and_then(|n| n.parse().ok());
    match args.get(1).map(String::as_str) {
        Some("prep") => {
            let rows = eval::load_rows(data)?;
            policy_prep::prep(
                root,
                data,
                &rows,
                args.iter().any(|a| a == "--force"),
                limit,
            )
        }
        Some("run") => policy_run::run_all(root, out),
        _ => Err("usage: sound-lab policy prep [--force] [--limit N] | run [--out DIR]".into()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = root();
    let data = root.join("data");
    let out = args
        .iter()
        .position(|a| a == "--out")
        .and_then(|i| args.get(i + 1))
        .map_or_else(
            || PathBuf::from("openspec/changes/spike-sound-classification/results"),
            PathBuf::from,
        );
    let result = match args.first().map(String::as_str) {
        Some("manifest-list") => manifest_list(&data),
        Some("manifest-build") => manifest_build(&data),
        Some("train") => eval::train_all(&root, &data, &out),
        Some("eval") => eval::eval_all(&root, &data, &out),
        Some("policy") => policy(&args, &root, &data, &out),
        _ => Err(
            "usage: sound-lab manifest-list|manifest-build|train|eval|policy prep|run [--out DIR]"
                .into(),
        ),
    };
    if let Err(e) = result {
        eprintln!("sound-lab: {e}");
        std::process::exit(1);
    }
}
