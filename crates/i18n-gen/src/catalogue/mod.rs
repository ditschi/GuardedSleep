//! The message catalogue: every `locales/<tag>.json` flattened to dot paths, plus `$meta` and the
//! critical-key list. [`load`] reads it, [`validate`] checks it.

use crate::critical::Critical;

mod ids;
mod load;
mod parsed;
mod plural;
mod terminology;
mod validate;

pub use ids::{Locale, MessageKey};
pub use load::load;
pub use parsed::{Parsed, parse_all};
pub use plural::plural_categories;
pub use validate::{Report, validate};

pub const MASTER: &str = "en";
/// Top-level groups emitted to Android; every other group is web-only.
pub const ANDROID_GROUPS: [&str; 3] = ["core", "native", "shared"];
/// Reserved top-level key of non-English catalogues: review markers, never output.
pub const META_KEY: &str = "$meta";
/// File in `locales/` that is not a catalogue.
pub const CRITICAL_FILE: &str = "critical.json";
pub const MARKERS: [&str; 2] = ["machineTranslated", "reviewed"];

/// Messages as (dot path, ICU string) in file order.
pub type Flat = Vec<(String, String)>;

/// `$meta` of a non-English catalogue: every value is `default` unless its key is `reviewed`.
#[derive(Debug, Clone, PartialEq)]
pub struct Meta {
    pub default: Option<String>,
    pub reviewed: Vec<String>,
}

pub struct Catalogue {
    pub locales: Vec<(String, Flat)>,
    /// Same order as `locales`; `None` when the file has no `$meta`.
    pub meta: Vec<(String, Option<Meta>)>,
    pub critical: Critical,
}

impl Catalogue {
    /// A catalogue without critical keys; non-English locales get a valid default marker.
    #[cfg(test)]
    pub fn new(locales: Vec<(String, Flat)>) -> Self {
        let meta = locales
            .iter()
            .map(|(l, _)| {
                let m = (!Locale(l).is_master()).then(|| Meta {
                    default: Some(MARKERS[0].to_string()),
                    reviewed: Vec::new(),
                });
                (l.clone(), m)
            })
            .collect();
        Catalogue {
            locales,
            meta,
            critical: Critical::default(),
        }
    }

    pub fn get(&self, locale: Locale) -> &Flat {
        &self
            .locales
            .iter()
            .find(|(l, _)| Locale(l) == locale)
            .expect("known locale")
            .1
    }

    /// The messages of the master locale.
    pub fn master(&self) -> &Flat {
        self.get(Locale::MASTER)
    }

    pub fn tags(&self) -> Vec<Locale<'_>> {
        self.locales.iter().map(|(l, _)| Locale(l)).collect()
    }

    /// The catalogue without the given locales (those that are not shipped).
    pub fn without(&self, drop: &[String]) -> Catalogue {
        let keep = |l: &String| !drop.contains(l);
        Catalogue {
            locales: self
                .locales
                .iter()
                .filter(|(l, _)| keep(l))
                .cloned()
                .collect(),
            meta: self.meta.iter().filter(|(l, _)| keep(l)).cloned().collect(),
            critical: self.critical.clone(),
        }
    }

    /// Whether a key is critical for this locale. The master is the reference, never unshipped.
    fn is_critical_in(&self, locale: Locale, key: &str) -> bool {
        !locale.is_master() && self.critical.is_critical(key)
    }
}

pub fn lookup<'a>(flat: &'a Flat, key: &str) -> Option<&'a str> {
    flat.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

#[cfg(test)]
mod tests;
