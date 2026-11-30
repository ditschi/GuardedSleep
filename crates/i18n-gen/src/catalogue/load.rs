//! Reads `locales/` from disk into a [`Catalogue`]; every problem goes to the issue list.

use std::path::Path;

use serde_json::Value;

use super::{CRITICAL_FILE, Catalogue, Flat, MASTER, META_KEY, Meta};
use crate::critical::Critical;
use crate::endonyms::ENDONYMS_FILE;
use crate::issues::{Issues, LocaleIssues};

fn valid_segment(k: &str) -> bool {
    let mut it = k.chars();
    matches!(it.next(), Some(c) if c.is_ascii_alphabetic()) && it.all(|c| c.is_ascii_alphanumeric())
}

/// A message path such as `native.alertNoiseTitle`; the root is the empty path.
#[derive(Default)]
struct KeyPath(String);

impl KeyPath {
    fn child(&self, segment: &str) -> KeyPath {
        if self.0.is_empty() {
            KeyPath(segment.to_string())
        } else {
            KeyPath(format!("{}.{segment}", self.0))
        }
    }

    fn shown(&self) -> &str {
        if self.0.is_empty() { "<root>" } else { &self.0 }
    }
}

/// Walks one catalogue file into dot-path messages.
struct Flattener<'a, 'b> {
    issues: &'a mut LocaleIssues<'b>,
    out: Flat,
}

impl Flattener<'_, '_> {
    fn walk(&mut self, v: &Value, prefix: &KeyPath) {
        let Some(obj) = v.as_object() else {
            self.issues
                .push(format!("\"{}\" must be an object", prefix.shown()));
            return;
        };
        for (k, v) in obj {
            self.member(prefix, k, v);
        }
    }

    fn member(&mut self, prefix: &KeyPath, k: &str, v: &Value) {
        let path = prefix.child(k);
        if !valid_segment(k) {
            self.issues.push(format!(
                "invalid key segment \"{k}\" in \"{}\" (use camelCase letters/digits)",
                path.0
            ));
        }
        self.entry(v, path);
    }

    fn entry(&mut self, v: &Value, path: KeyPath) {
        match v {
            Value::String(s) if s.trim().is_empty() => {
                self.issues.push(format!("empty message \"{}\"", path.0))
            }
            Value::String(s) => self.out.push((path.0, s.clone())),
            Value::Object(_) => self.walk(v, &path),
            _ => self
                .issues
                .push(format!("\"{}\" must be a string or an object", path.0)),
        }
    }
}

/// The messages of one parsed catalogue file as dot paths.
pub(super) fn flatten(v: &Value, issues: &mut LocaleIssues) -> Flat {
    let mut flattener = Flattener {
        issues,
        out: Flat::new(),
    };
    flattener.walk(v, &KeyPath::default());
    flattener.out
}

fn parse_meta(v: &Value, issues: &mut LocaleIssues) -> Meta {
    let mut meta = Meta {
        default: None,
        reviewed: Vec::new(),
    };
    let Some(obj) = v.as_object() else {
        issues.push(format!("\"{META_KEY}\" must be an object"));
        return meta;
    };
    for (k, v) in obj {
        match (k.as_str(), v) {
            ("default", Value::String(s)) => meta.default = Some(s.clone()),
            ("reviewed", Value::Array(items)) => {
                meta.reviewed.extend(reviewed_keys(items, issues));
            }
            _ => issues.push(format!(
                "unexpected \"{META_KEY}.{k}\" (allowed: default, reviewed)"
            )),
        }
    }
    meta
}

fn reviewed_keys(items: &[Value], issues: &mut LocaleIssues) -> Vec<String> {
    let mut keys = Vec::new();
    for item in items {
        match item.as_str() {
            Some(key) => keys.push(key.to_string()),
            None => issues.push(format!("\"{META_KEY}.reviewed\" must list key strings")),
        }
    }
    keys
}

/// Locale tags of the catalogue files in `dir`: `en` first, then by tag.
fn locale_tags(dir: &Path, issues: &mut Issues) -> Vec<String> {
    let mut tags: Vec<String> = match std::fs::read_dir(dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| n.ends_with(".json") && n != CRITICAL_FILE && n != ENDONYMS_FILE)
            .map(|n| n.trim_end_matches(".json").to_string())
            .collect(),
        Err(e) => {
            issues.push(format!("cannot read {}: {e}", dir.display()));
            Vec::new()
        }
    };
    tags.sort_by(|a, b| (a != MASTER, a).cmp(&(b != MASTER, b)));
    if !tags.iter().any(|t| t == MASTER) {
        issues.push(format!(
            "{MASTER}: master catalogue not found in {}",
            dir.display()
        ));
    }
    tags
}

fn read_json(file: &Path) -> Result<Value, String> {
    std::fs::read_to_string(file)
        .map_err(|e| e.to_string())
        .and_then(|s| serde_json::from_str::<Value>(&s).map_err(|e| e.to_string()))
}

/// One catalogue file: its messages and its `$meta`.
fn read_locale(dir: &Path, tag: &str, issues: &mut Issues) -> (Flat, Option<Meta>) {
    let file = dir.join(format!("{tag}.json"));
    let mut issues = issues.of_locale(tag);
    let mut v = match read_json(&file) {
        Ok(v) => v,
        Err(e) => {
            issues.push(format!("cannot read {}: {e}", file.display()));
            return (Flat::new(), None);
        }
    };
    let meta = v
        .as_object_mut()
        .and_then(|o| o.shift_remove(META_KEY))
        .map(|raw| parse_meta(&raw, &mut issues));
    (flatten(&v, &mut issues), meta)
}

fn read_critical(dir: &Path, issues: &mut Issues) -> Critical {
    let file = dir.join(CRITICAL_FILE);
    let parsed = std::fs::read_to_string(&file)
        .map_err(|e| e.to_string())
        .and_then(|s| Critical::parse(&s));
    parsed.unwrap_or_else(|e| {
        issues.push(format!("cannot read {}: {e}", file.display()));
        Critical::default()
    })
}

/// Reads every `*.json` catalogue in `dir` (`en` first, then by tag) and `critical.json`.
pub fn load(dir: &Path, issues: &mut Issues) -> Catalogue {
    let mut locales = Vec::new();
    let mut meta = Vec::new();
    for tag in locale_tags(dir, issues) {
        let (flat, m) = read_locale(dir, &tag, issues);
        meta.push((tag.clone(), m));
        locales.push((tag, flat));
    }
    Catalogue {
        locales,
        meta,
        critical: read_critical(dir, issues),
    }
}
