//! Text direction of a locale.

use crate::catalogue::Locale;

/// Text direction per base language, for the shipped locales and the plausible next ones. An
/// explicit table (no "rtl list, ltr otherwise") so a new locale with an unlisted language fails
/// `check` until someone decides its direction.
/// Doc: https://www.w3.org/International/questions/qa-html-dir
const DIRECTIONS: &[(&str, &str)] = &[
    ("ar", "rtl"),
    ("fa", "rtl"),
    ("he", "rtl"),
    ("ur", "rtl"),
    ("cs", "ltr"),
    ("da", "ltr"),
    ("de", "ltr"),
    ("en", "ltr"),
    ("es", "ltr"),
    ("fr", "ltr"),
    ("hi", "ltr"),
    ("id", "ltr"),
    ("it", "ltr"),
    ("ja", "ltr"),
    ("ko", "ltr"),
    ("nl", "ltr"),
    ("pl", "ltr"),
    ("pt", "ltr"),
    ("ro", "ltr"),
    ("sv", "ltr"),
    ("tr", "ltr"),
    ("uk", "ltr"),
    ("zh", "ltr"),
];

impl Locale<'_> {
    /// "rtl" or "ltr" for a locale tag (`zh-Hans` looks up `zh`).
    pub fn direction(&self) -> Option<&'static str> {
        let base = self.0.split('-').next().unwrap_or(self.0);
        DIRECTIONS.iter().find(|(l, _)| *l == base).map(|(_, d)| *d)
    }
}
