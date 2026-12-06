use super::*;
use crate::critical::Pattern;

mod german_name;
mod load;
mod validate;

pub fn cat(over: &[(&str, &[(&str, &str)])]) -> Catalogue {
    let base: [(&str, Vec<(&str, &str)>); 4] = [
        (
            "en",
            vec![
                ("a.hello", "Hello {name}"),
                ("a.items", "{count, plural, one {# item} other {# items}}"),
            ],
        ),
        (
            "de",
            vec![
                ("a.hello", "Hallo {name}"),
                ("a.items", "{count, plural, one {# Ding} other {# Dinge}}"),
            ],
        ),
        (
            "fr",
            vec![
                ("a.hello", "Bonjour {name}"),
                (
                    "a.items",
                    "{count, plural, one {# object} many {# d'objects} other {# objects}}",
                ),
            ],
        ),
        (
            "es",
            vec![
                ("a.hello", "Hola {name}"),
                (
                    "a.items",
                    "{count, plural, one {# cosa} many {# de cosas} other {# cosas}}",
                ),
            ],
        ),
    ];
    let locales = base
        .iter()
        .map(|(l, m)| {
            let m = over
                .iter()
                .find(|(o, _)| o == l)
                .map(|(_, m)| m.to_vec())
                .unwrap_or_else(|| m.clone());
            (
                l.to_string(),
                m.iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
            )
        })
        .collect();
    Catalogue::new(locales)
}

pub fn with_critical(mut c: Catalogue, p: &[(&str, usize)]) -> Catalogue {
    c.critical.patterns = p
        .iter()
        .map(|(pattern, budget)| Pattern {
            pattern: pattern.to_string(),
            budget: *budget,
        })
        .collect();
    c
}

#[test]
fn cldr_categories_per_locale_and_unknown_locale_fails() {
    assert_eq!(plural_categories("en").unwrap(), ["one", "other"]);
    assert_eq!(plural_categories("de").unwrap(), ["one", "other"]);
    assert_eq!(plural_categories("fr").unwrap(), ["one", "many", "other"]);
    assert_eq!(plural_categories("es").unwrap(), ["one", "many", "other"]);
    assert_eq!(plural_categories("pl").unwrap().len(), 4);
    assert_eq!(plural_categories("ar").unwrap().len(), 6);
    assert_eq!(plural_categories("ja").unwrap(), ["other"]);
    assert!(plural_categories("ru").is_err());
}
