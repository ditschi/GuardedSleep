//! CLDR plural categories per locale.

/// CLDR plural categories required per locale (CLDR 42+). Unknown locales fail loudly.
pub fn plural_categories(locale: &str) -> Result<&'static [&'static str], String> {
    match locale {
        "en" | "de" | "nl" | "sv" | "da" | "tr" | "hi" => Ok(&["one", "other"]),
        "fr" | "es" | "it" | "pt" => Ok(&["one", "many", "other"]),
        "ro" => Ok(&["one", "few", "other"]),
        "pl" | "cs" | "uk" => Ok(&["one", "few", "many", "other"]),
        "ar" => Ok(&["zero", "one", "two", "few", "many", "other"]),
        "zh-Hans" | "ja" | "ko" | "id" => Ok(&["other"]),
        _ => Err(format!(
            "no CLDR plural table for locale \"{locale}\"; add it to plural_categories()"
        )),
    }
}
