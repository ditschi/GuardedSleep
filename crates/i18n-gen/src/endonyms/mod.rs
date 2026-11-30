//! `locales/endonyms.json`: each shipped language written in its own name ("Deutsch").
//!
//! Endonyms are data, not translations: the language choice shows the same name in every UI
//! language, so a person who cannot read the current language can still find theirs. Both clients
//! get the list generated from the shipped locale set (web: `generated/locales.ts`, Android:
//! `values/language_choices.xml`), so no client keeps a list of its own.
//!
//! Order of the generated list: `en` first, then the remaining locale tags alphabetically (the
//! order of `Catalogue::tags`). The clients put their translated "match system" entry before it.

use crate::catalogue::Catalogue;
use crate::issues::Issues;
use serde_json::Value;
use std::path::Path;

/// File in `locales/` that is not a catalogue.
pub const ENDONYMS_FILE: &str = "endonyms.json";

mod directions;
mod render;

pub use directions::direction_of;
pub use render::{render_android_choices, render_web_module};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Endonyms(Vec<(String, String)>);

impl Endonyms {
    pub fn parse(json: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let obj = v.as_object().ok_or("must be an object of tag: name")?;
        let mut out = Vec::new();
        for (tag, name) in obj {
            match name.as_str() {
                Some(n) if !n.trim().is_empty() => out.push((tag.clone(), n.to_string())),
                _ => return Err(format!("\"{tag}\" must be a non-empty string")),
            }
        }
        Ok(Endonyms(out))
    }

    pub fn get(&self, tag: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(t, _)| t == tag)
            .map(|(_, n)| n.as_str())
    }

    /// Every locale of the catalogue needs a name and a text direction, and no name may belong to
    /// an unknown locale (a stale entry after a locale was removed).
    pub fn validate(&self, cat: &Catalogue, issues: &mut Issues) {
        issues.extend(self.missing_names(cat));
        issues.extend(missing_directions(cat));
        issues.extend(self.stale_names(cat));
    }

    fn missing_names(&self, cat: &Catalogue) -> Vec<String> {
        cat.tags()
            .iter()
            .filter(|t| self.get(t).is_none())
            .map(|t| format!("{ENDONYMS_FILE}: no endonym for locale \"{t}\""))
            .collect()
    }

    fn stale_names(&self, cat: &Catalogue) -> Vec<String> {
        let tags = cat.tags();
        self.0
            .iter()
            .filter(|(t, _)| !tags.contains(&t.as_str()))
            .map(|(t, _)| {
                format!("{ENDONYMS_FILE}: \"{t}\" is not a locale in locales/ (stale entry?)")
            })
            .collect()
    }

    /// (tag, endonym) of the given locales, in the given order.
    pub fn of<'a>(&'a self, tags: &[&'a str]) -> Vec<(&'a str, &'a str)> {
        tags.iter()
            .filter_map(|t| self.get(t).map(|n| (*t, n)))
            .collect()
    }
}

fn missing_directions(cat: &Catalogue) -> Vec<String> {
    cat.tags()
        .iter()
        .filter(|t| direction_of(t).is_none())
        .map(|t| {
            format!(
                "endonyms.rs: no text direction for locale \"{t}\" (add its language to DIRECTIONS)"
            )
        })
        .collect()
}

pub fn load(dir: &Path, issues: &mut Issues) -> Endonyms {
    let file = dir.join(ENDONYMS_FILE);
    match std::fs::read_to_string(&file)
        .map_err(|e| e.to_string())
        .and_then(|s| Endonyms::parse(&s))
    {
        Ok(e) => e,
        Err(e) => {
            issues.push(format!("cannot read {}: {e}", file.display()));
            Endonyms::default()
        }
    }
}

#[cfg(test)]
mod tests;
