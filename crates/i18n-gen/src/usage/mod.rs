//! Unused-key check: a catalogue key must be referenced by a client or be a core message key.
//!
//! Usage rules (openspec `expand-locales`, spec "No unused keys"):
//! - Android: a `R.string.<name>` / `R.plurals.<name>` / `@string/<name>` / `@plurals/<name>`
//!   reference in `apps/android` source (build output excluded) uses the key whose generated
//!   resource name is `<name>`. Only keys of the Android groups can be used this way.
//! - Web: a quoted literal equal to the dot path in `apps/web/src` (test files and the generated
//!   bundles excluded) uses the key. This covers `t("a.b")` and the typed key constants and maps
//!   (`AMBIENT_KEY`, `LANGUAGE_LABELS`, ...), because `MessageKey` forces every key to be written
//!   out as a literal. A key assembled from parts is invisible to the scan, so the clients must not
//!   build keys by concatenation; the one rule-based mapping is `core.*` below.
//! - Core: every key of the `core` group is used. The core derives it from `message_keys()`
//!   (`core.<camelCase>`, a core integration test fails when one is missing), and the clients look
//!   it up by that rule, so no literal exists to find.

use crate::android::{android_name, is_android_key};
use std::collections::HashSet;
use std::path::Path;

mod literals;
mod sources;

/// Group whose keys are looked up by rule from the core's message keys.
pub const CORE_GROUP: &str = "core";

/// Where each client references keys.
pub struct Usage {
    pub android: HashSet<String>,
    pub web: HashSet<String>,
}

impl Usage {
    pub fn scan(android_dir: &Path, web_src: &Path) -> Self {
        Usage {
            android: sources::android_refs(android_dir),
            web: sources::web_literals(web_src),
        }
    }

    pub fn is_used(&self, key: &str) -> bool {
        key.split('.').next() == Some(CORE_GROUP)
            || self.web.contains(key)
            || (is_android_key(key) && self.android.contains(&android_name(key)))
    }
}

/// Problems for every master key that nothing references.
pub fn unused_keys<'a>(keys: impl Iterator<Item = &'a str>, usage: &Usage) -> Vec<String> {
    keys.filter(|k| !usage.is_used(k))
        .map(|k| {
            format!(
                "unused key \"{k}\" (no Android resource, web literal or core message key uses it; delete it)"
            )
        })
        .collect()
}

#[cfg(test)]
mod tests;
