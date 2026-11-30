use super::pseudo::{PDF, RLM, RLO, pseudo_message, pseudo_rtl_message};
use super::*;
use crate::icu::{collect_args, parse};

#[test]
fn pseudo_keeps_icu_structure_and_wraps() {
    let src = "Hello {name}: {n, plural, one {# apple} other {# apples}} l'été";
    let out = pseudo_message(src).unwrap();
    assert!(out.starts_with('⟦') && out.ends_with('⟧'));
    assert_eq!(
        collect_args(&parse(&out).unwrap()),
        collect_args(&parse(src).unwrap())
    );
    assert!(out.contains("{name}") && out.contains("plural"));
    assert!(!out.contains("Hello"));
}

#[test]
fn pseudo_is_about_forty_percent_longer() {
    let src = "A reasonably long sentence for measuring";
    let ratio = pseudo_message(src).unwrap().chars().count() as f64 / src.chars().count() as f64;
    assert!((1.4..1.6).contains(&ratio), "{ratio}");
}

#[test]
fn nest_rebuilds_shape_and_web_output_lists_all_files() {
    let flat: Flat = vec![
        ("a.b".into(), "x".into()),
        ("a.c".into(), "y".into()),
        ("d".into(), "z".into()),
    ];
    let v = nest(&flat, &|s| Ok(s.to_string())).unwrap();
    assert_eq!(v, serde_json::json!({"a": {"b": "x", "c": "y"}, "d": "z"}));
    let one: Flat = vec![("a.b".into(), "x {n}".into())];
    let cat = Catalogue::new(
        ["en", "de", "fr", "es"]
            .iter()
            .map(|l| (l.to_string(), one.clone()))
            .collect(),
    );
    let names: Vec<String> = render_web(&cat)
        .unwrap()
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert_eq!(
        names,
        [
            "en.json",
            "de.json",
            "fr.json",
            "es.json",
            "pseudo.json",
            "pseudo-rtl.json"
        ]
    );
}

#[test]
fn rtl_pseudo_overrides_text_keeps_arguments_and_is_marked() {
    let src = "Hello {name}: {n, plural, one {# apple} other {# apples}}";
    let out = pseudo_rtl_message(src).unwrap();
    assert!(out.starts_with(RLM) && out.ends_with(RLM));
    assert!(out.contains(&format!("{RLO}Hello {PDF}")));
    assert_eq!(
        collect_args(&parse(&out).unwrap()),
        collect_args(&parse(src).unwrap())
    );
    // Letters stay readable once the override flips them back, so reviewers can read it.
    assert!(out.contains("apples"));
}

#[test]
fn missing_keys_fall_back_to_the_master_text() {
    let en: Flat = vec![("a.b".into(), "Bee".into()), ("a.c".into(), "Sea".into())];
    let de: Flat = vec![("a.b".into(), "Biene".into())];
    let cat = Catalogue::new(vec![("en".into(), en), ("de".into(), de)]);
    let files = render_web(&cat).unwrap();
    let de_json = &files.iter().find(|(n, _)| n == "de.json").unwrap().1;
    let v: serde_json::Value = serde_json::from_str(de_json).unwrap();
    assert_eq!(v, serde_json::json!({"a": {"b": "Biene", "c": "Sea"}}));
}
