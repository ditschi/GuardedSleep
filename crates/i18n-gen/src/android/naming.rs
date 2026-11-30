//! Resource names and directories.

use crate::catalogue::{ANDROID_GROUPS, Locale, MessageKey};

impl MessageKey<'_> {
    /// Whether the key is emitted to Android (the other groups are web-only).
    pub fn is_android(&self) -> bool {
        ANDROID_GROUPS.contains(&self.group())
    }

    /// The resource name: dot path in snake case (`native.alertNoiseTitle` becomes
    /// `native_alert_noise_title`).
    pub fn android_name(&self) -> String {
        self.0
            .split('.')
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
}

impl Locale<'_> {
    /// Resource directory of a locale tag: `values-de`, `values-b+zh+Hans` (BCP 47 for tags with
    /// a script or region).
    pub fn values_dir(&self) -> String {
        if self.is_master() {
            "values".to_string()
        } else if self.0.contains('-') {
            format!("values-b+{}", self.0.replace('-', "+"))
        } else {
            format!("values-{}", self.0)
        }
    }
}
