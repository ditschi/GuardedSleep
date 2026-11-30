//! The files below the repository root that the lint reads.

use std::path::{Path, PathBuf};

use super::{Allowlist, SourceFile, scan_text};

/// Directories scanned below the repository root: the clients, the server defaults, the images and
/// the scripts. Documentation and OpenSpec text are covered by `scripts/lib/no-google-stun.sh`.
const ROOTS: &[&str] = &["apps", "crates", "docker", "scripts", ".github"];

/// Directory names never entered (build output, dependencies, generated files).
const SKIP_DIRS: &[&str] = &[
    "node_modules",
    "target",
    "build",
    "dist",
    "dist-e2e",
    "generated",
    ".gradle",
    ".git",
    "pkg",
    "pkg-node",
    "test-results",
    "playwright-report",
];

/// This crate holds the self-test sample.
const SKIP_PATHS: &[&str] = &["crates/public-lists/"];

const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;

fn walk(dir: &Path, root: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if kind.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str())
                && !SKIP_PATHS.iter().any(|p| format!("{rel}/").starts_with(p))
            {
                walk(&path, root, files);
            }
        } else if kind.is_file() {
            files.push(path);
        }
    }
}

/// Scans the client, server, image and script trees below `root`.
pub fn scan_tree(root: &Path, allowed: &Allowlist) -> Vec<String> {
    let mut files = Vec::new();
    for r in ROOTS {
        walk(&root.join(r), root, &mut files);
    }
    files.sort();
    let mut findings = Vec::new();
    for file in files {
        if std::fs::metadata(&file).is_ok_and(|m| m.len() > MAX_FILE_BYTES) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue; // binary
        };
        let rel = file.strip_prefix(root).unwrap_or(&file).to_string_lossy();
        let source = SourceFile {
            path: &rel,
            text: &text,
        };
        findings.extend(scan_text(&source, allowed));
    }
    findings
}
