//! Resource names and directories.

use crate::catalogue::{ANDROID_GROUPS, MASTER};

pub fn android_name(key: &str) -> String {
    key.split('.')
        .map(|seg| {
            let mut out = String::new();
            let mut prev: Option<char> = None;
            for c in seg.chars() {
                if c.is_ascii_uppercase()
                    && prev.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit())
                {
                    out.push('_');
                }
                out.push(c.to_ascii_lowercase());
                prev = Some(c);
            }
            out
        })
        .collect::<Vec<_>>()
        .join("_")
}

/// Resource directory of a locale tag: `values-de`, `values-b+zh+Hans` (BCP 47 for tags with a
/// script or region).
pub fn values_dir(locale: &str) -> String {
    if locale == MASTER {
        "values".to_string()
    } else if locale.contains('-') {
        format!("values-b+{}", locale.replace('-', "+"))
    } else {
        format!("values-{locale}")
    }
}

pub fn is_android_key(key: &str) -> bool {
    ANDROID_GROUPS.contains(&key.split('.').next().unwrap_or(""))
}
