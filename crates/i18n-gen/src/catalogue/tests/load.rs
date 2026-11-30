use super::*;
use crate::issues::Issues;
use serde_json::Value;

use crate::catalogue::load::flatten;

#[test]
fn flatten_rejects_empty_non_string_and_bad_keys() {
    let v: Value =
        serde_json::from_str(r#"{"ok":"x","empty":" ","n":1,"bad-key":"y","nested":{"fine":"z"}}"#)
            .unwrap();
    let mut issues = Issues::default();
    let out = flatten(&v, &mut issues.of_locale("en"));
    assert_eq!(issues.len(), 3, "{issues:?}");
    assert_eq!(out.len(), 3);
}

#[test]
fn load_reads_meta_and_critical_and_orders_en_first() {
    let dir = std::env::temp_dir().join(format!("i18n-gen-load-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let w = |n: &str, c: &str| std::fs::write(dir.join(n), c).unwrap();
    w("en.json", r#"{"a":{"b":"B"}}"#);
    w(
        "de.json",
        r#"{"$meta":{"default":"machineTranslated","reviewed":["a.b"]},"a":{"b":"Bee"}}"#,
    );
    w(
        "critical.json",
        r#"{"patterns":[{"pattern":"a.*","budget":9}]}"#,
    );
    let mut issues = Issues::default();
    let c = load(&dir, &mut issues);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(issues.is_empty(), "{issues:?}");
    assert_eq!(c.tags(), [Locale("en"), Locale("de")]);
    assert_eq!(
        c.get(Locale("de")),
        &vec![("a.b".to_string(), "Bee".to_string())]
    );
    assert_eq!(c.meta[1].1.as_ref().unwrap().reviewed, ["a.b"]);
    assert!(c.meta[0].1.is_none());
    assert!(c.critical.is_critical("a.b"));
    assert!(validate(&c).is_ok());
}
