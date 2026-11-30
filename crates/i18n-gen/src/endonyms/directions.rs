//! Text direction of a locale.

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

/// "rtl" or "ltr" for a locale tag (`zh-Hans` looks up `zh`).
pub fn direction_of(tag: &str) -> Option<&'static str> {
    let base = tag.split('-').next().unwrap_or(tag);
    DIRECTIONS.iter().find(|(l, _)| *l == base).map(|(_, d)| *d)
}
