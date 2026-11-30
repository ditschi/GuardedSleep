//! The source files of the clients and the references found in them.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::literals::SourceText;

/// Directories that hold build output, dependencies or generated bundles, not source.
const SKIPPED_DIRS: [&str; 4] = ["build", "node_modules", "generated", ".gradle"];

/// Files below `dir` whose name satisfies `keep`, skipping build output and generated bundles.
fn files(dir: &Path, keep: &dyn Fn(&str) -> bool, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let path = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !SKIPPED_DIRS.contains(&name.as_str()) {
                files(&path, keep, out);
            }
        } else if keep(&name) {
            out.push(path);
        }
    }
}

/// Collects what `scan` finds in every readable file below `dir` that satisfies `keep`.
fn collect(
    dir: &Path,
    keep: &dyn Fn(&str) -> bool,
    scan: fn(&SourceText) -> HashSet<String>,
) -> HashSet<String> {
    let mut paths = Vec::new();
    files(dir, keep, &mut paths);
    let mut out = HashSet::new();
    for p in paths {
        if let Ok(src) = fs::read_to_string(&p) {
            out.extend(scan(&SourceText(&src)));
        }
    }
    out
}

/// Resource names referenced anywhere in the Android project sources.
pub fn android_refs(android_dir: &Path) -> HashSet<String> {
    let keep = |n: &str| n.ends_with(".kt") || n.ends_with(".java") || n.ends_with(".xml");
    collect(android_dir, &keep, |text| text.android_refs())
}

/// Dotted string literals in the web client sources (tests and generated bundles excluded).
pub fn web_literals(web_src: &Path) -> HashSet<String> {
    let keep = |n: &str| {
        (n.ends_with(".ts") || n.ends_with(".svelte"))
            && !n.ends_with(".test.ts")
            && !n.ends_with(".spec.ts")
            && !n.ends_with(".d.ts")
    };
    collect(web_src, &keep, |text| text.web_literals())
}
