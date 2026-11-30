use super::*;
use crate::catalogue::Flat;

fn cat(tags: &[Locale]) -> Catalogue {
    let one: Flat = vec![("a.b".into(), "x".into())];
    Catalogue::new(tags.iter().map(|t| (t.to_string(), one.clone())).collect())
}

const NAMES: &str = r#"{"en":"English","de":"Deutsch","zh-Hans":"中文（简体）"}"#;

#[test]
fn parse_rejects_non_strings_and_empty_names() {
    assert!(Endonyms::parse(r#"{"en":1}"#).is_err());
    assert!(Endonyms::parse(r#"{"en":" "}"#).is_err());
    assert!(Endonyms::parse("[]").is_err());
    assert!(Endonyms::parse(NAMES).is_ok());
}

#[test]
fn validate_names_missing_and_stale_entries() {
    let e = Endonyms::parse(r#"{"en":"English","fr":"Français"}"#).unwrap();
    let mut issues = Issues::default();
    e.validate(&cat(&[Locale("en"), Locale("de")]), &mut issues);
    assert_eq!(issues.len(), 2, "{issues:?}");
    assert!(issues.iter().any(|i| i.contains("locale \"de\"")));
    assert!(issues.iter().any(|i| i.contains("\"fr\" is not a locale")));
}

#[test]
fn web_module_lists_locales_in_catalogue_order_with_endonyms() {
    let e = Endonyms::parse(NAMES).unwrap();
    let (name, ts) = render_web_module(&cat(&[Locale("en"), Locale("de"), Locale("zh-Hans")]), &e);
    assert_eq!(name, "locales.ts");
    assert!(ts.contains(r#"export const LOCALES = ["en", "de", "zh-Hans"] as const;"#));
    assert!(ts.contains(r#""zh-Hans": "中文（简体）","#));
    assert!(ts.contains(r#"import b_zh_Hans from "./zh-Hans.json";"#));
    assert!(ts.contains(r#""de": b_de,"#));
}

#[test]
fn directions_cover_shipped_locales_and_reach_the_web_module() {
    assert_eq!(Locale("ar").direction(), Some("rtl"));
    assert_eq!(Locale("he").direction(), Some("rtl"));
    assert_eq!(Locale("zh-Hans").direction(), Some("ltr"));
    assert_eq!(Locale("xx").direction(), None);
    let e = Endonyms::parse(r#"{"en":"English","ar":"العربية","xx":"X"}"#).unwrap();
    let mut issues = Issues::default();
    e.validate(
        &cat(&[Locale("en"), Locale("ar"), Locale("xx")]),
        &mut issues,
    );
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert!(issues[0].contains("no text direction for locale \"xx\""));
    let (_, ts) = render_web_module(&cat(&[Locale("en"), Locale("ar")]), &e);
    assert!(ts.contains(r#""ar": "rtl","#) && ts.contains(r#""en": "ltr","#));
}

#[test]
fn android_choices_are_parallel_arrays_in_catalogue_order() {
    let e = Endonyms::parse(NAMES).unwrap();
    let (name, xml) =
        render_android_choices(&cat(&[Locale("en"), Locale("de"), Locale("zh-Hans")]), &e);
    assert_eq!(name, "values/language_choices.xml");
    let tags = xml.split("language_endonyms").next().unwrap();
    assert!(tags.contains("<item>en</item>") && tags.contains("<item>zh-Hans</item>"));
    assert!(xml.contains("<item>Deutsch</item>"));
    assert!(xml.find("Deutsch").unwrap() < xml.find("中文（简体）").unwrap());
    assert!(xml.contains("translatable=\"false\""));
}
