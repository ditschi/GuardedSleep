use super::*;

#[test]
fn consistent_catalogue_is_valid() {
    assert_eq!(validate(&cat(&[])), Report::default());
}

#[test]
fn french_plural_without_many_is_rejected() {
    let rep = validate(&cat(&[(
        "fr",
        &[
            ("a.hello", "Bonjour {name}"),
            (
                "a.items",
                "{count, plural, one {# object} other {# objects}}",
            ),
        ],
    )]));
    let issues = rep.all();
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert!(issues[0].contains("fr: \"a.items\"") && issues[0].contains("\"many\""));
}

#[test]
fn missing_non_critical_key_is_allowed_and_extra_key_fails() {
    let rep = validate(&cat(&[(
        "de",
        &[("a.hello", "Hallo {name}"), ("a.extra", "x")],
    )]));
    // a.items is missing but not critical: the locale still ships.
    assert!(rep.unshipped.is_empty(), "{rep:?}");
    assert!(
        rep.errors
            .iter()
            .any(|i| i.starts_with("de: extra key \"a.extra\""))
    );
    assert!(!rep.errors.iter().any(|i| i.contains("a.items")));
}

#[test]
fn missing_critical_key_leaves_the_locale_unshipped_and_names_it() {
    let c = with_critical(
        cat(&[("de", &[("a.items", "{count} Dinge")])]),
        &[("a.hello", 40)],
    );
    // a.items in de has no plural but is not critical; only a.hello is.
    let rep = validate(&c);
    assert_eq!(
        rep.unshipped,
        [(
            "de".to_string(),
            "missing critical key \"a.hello\"".to_string()
        )]
    );
    assert_eq!(rep.unshipped_locales(), ["de"]);
    assert!(
        rep.all()
            .iter()
            .any(|i| i.contains("de: not shipped") && i.contains("a.hello"))
    );
    // The locale is dropped from generation; the others stay.
    let shipped = c.without(&rep.unshipped_locales());
    assert_eq!(shipped.tags(), [Locale("en"), Locale("fr"), Locale("es")]);
}

#[test]
fn critical_key_with_wrong_placeholder_or_plural_category_is_unshipped() {
    let items = "{count, plural, one {# Ding} other {# Dinge}}";
    let renamed = validate(&with_critical(
        cat(&[("de", &[("a.hello", "Hallo {nombre}"), ("a.items", items)])]),
        &[("a.hello", 40)],
    ));
    assert!(renamed.errors.is_empty());
    assert!(renamed.unshipped[0].1.contains("arguments differ"));
    let plural = validate(&with_critical(
        cat(&[(
            "fr",
            &[
                ("a.hello", "Bonjour {name}"),
                ("a.items", "{count, plural, one {# o} other {# os}}"),
            ],
        )]),
        &[("a.items", 40)],
    ));
    assert!(plural.errors.is_empty());
    assert_eq!(plural.unshipped_locales(), ["fr"]);
    assert!(plural.unshipped[0].1.contains("\"many\""));
}

#[test]
fn missing_non_critical_key_does_not_unship() {
    let c = with_critical(
        cat(&[("de", &[("a.hello", "Hallo {name}")])]),
        &[("a.hello", 40)],
    );
    assert_eq!(validate(&c), Report::default());
}

#[test]
fn stale_critical_pattern_is_named() {
    let rep = validate(&with_critical(
        cat(&[]),
        &[("a.hello", 40), ("a.renamed", 40)],
    ));
    assert_eq!(rep.errors.len(), 1, "{rep:?}");
    assert!(rep.errors[0].contains("pattern \"a.renamed\" matches no key"));
}

#[test]
fn over_budget_value_fails_generation_per_locale() {
    let c = with_critical(
        cat(&[(
            "de",
            &[
                ("a.hello", "Hallo {name} xxxxxxxxxxxxxxxxxxxxxxxxx"),
                ("a.items", "{count, plural, one {# Ding} other {# Dinge}}"),
            ],
        )]),
        &[("a.hello", 20)],
    );
    let rep = validate(&c);
    assert_eq!(rep.errors.len(), 1, "{rep:?}");
    assert!(
        rep.errors[0].starts_with("de: \"a.hello\": ") && rep.errors[0].contains("budget of 20")
    );
}

#[test]
fn meta_is_validated() {
    let mut c = cat(&[]);
    c.meta[1].1 = None;
    c.meta[2].1 = Some(Meta {
        default: Some("guessed".into()),
        reviewed: vec!["a.hello".into(), "a.gone".into()],
    });
    c.meta[0].1 = Some(Meta {
        default: None,
        reviewed: vec![],
    });
    let errors = validate(&c).errors;
    assert!(
        errors
            .iter()
            .any(|e| e.contains("en: \"$meta\" is reserved")),
        "{errors:?}"
    );
    assert!(errors.iter().any(|e| e.contains("de: missing \"$meta\"")));
    assert!(
        errors
            .iter()
            .any(|e| e.contains("fr: \"$meta.default\" is \"guessed\""))
    );
    assert!(errors.iter().any(|e| e.contains("unknown key \"a.gone\"")));
    assert!(!errors.iter().any(|e| e.contains("\"a.hello\"")));
}

#[test]
fn argument_name_and_kind_mismatches() {
    let items = "{count, plural, one {# Ding} other {# Dinge}}";
    let renamed = validate(&cat(&[(
        "de",
        &[("a.hello", "Hallo {nombre}"), ("a.items", items)],
    )]))
    .all();
    assert!(
        renamed
            .iter()
            .any(|i| i.contains("de: \"a.hello\": arguments differ"))
    );
    let kind = validate(&cat(&[(
        "de",
        &[("a.hello", "Hallo {name}"), ("a.items", "{count} Dinge")],
    )]))
    .all();
    assert!(
        kind.iter()
            .any(|i| i.contains("de: \"a.items\": arguments differ"))
    );
}

#[test]
fn parse_errors_name_locale_and_key() {
    let issues = validate(&cat(&[(
        "de",
        &[
            ("a.hello", "Hallo {name"),
            ("a.items", "{count, plural, one {x} other {y}}"),
        ],
    )]))
    .all();
    assert!(
        issues
            .iter()
            .any(|i| i.contains("de: \"a.hello\": parse error"))
    );
}
