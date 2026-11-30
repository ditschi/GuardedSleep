use super::*;

fn mk(en: &[(&str, &str)], other: &[(&str, &str)]) -> Catalogue {
    let f = |v: &[(&str, &str)]| {
        v.iter()
            .map(|(k, m)| (k.to_string(), m.to_string()))
            .collect::<Vec<_>>()
    };
    Catalogue::new(vec![
        ("en".into(), f(en)),
        ("de".into(), f(other)),
        ("fr".into(), f(other)),
        ("es".into(), f(other)),
    ])
}

/// The `strings.xml` of one locale among the rendered files.
fn file_text<'a>(files: &'a [(String, String)], locale: Locale) -> &'a str {
    let path = format!("{}/strings.xml", locale.values_dir());
    &files.iter().find(|(p, _)| *p == path).unwrap().1
}

/// The master `strings.xml` of a catalogue holding only `en` messages, and the problems found.
fn xml(en: &[(&str, &str)]) -> (String, Issues) {
    let mut issues = Issues::default();
    let files = render_android(&mk(en, en), &mut issues);
    (file_text(&files, Locale::MASTER).to_string(), issues)
}

#[test]
fn resource_name_mapping() {
    assert_eq!(
        MessageKey("native.alertNoiseTitle").android_name(),
        "native_alert_noise_title"
    );
    assert_eq!(
        MessageKey("shared.a2B.cD").android_name(),
        "shared_a2_b_c_d"
    );
}

#[test]
fn values_dir_uses_bcp47_for_scripts() {
    assert_eq!(Locale("en").values_dir(), "values");
    assert_eq!(Locale("de").values_dir(), "values-de");
    assert_eq!(Locale("zh-Hans").values_dir(), "values-b+zh+Hans");
}

#[test]
fn missing_non_critical_keys_fall_back_to_the_default_resources() {
    let files = render_android(
        &mk(
            &[("native.a", "A"), ("native.b", "B")],
            &[("native.a", "Ah")],
        ),
        &mut Issues::default(),
    );
    let de = file_text(&files, Locale("de"));
    assert!(de.contains("native_a") && !de.contains("native_b"), "{de}");
    assert!(de.contains("tools:ignore=\"MissingTranslation\""), "{de}");
    let en = file_text(&files, Locale::MASTER);
    assert!(!en.contains("tools:ignore") && en.contains("native_b"));
}

#[test]
fn escaping() {
    assert_eq!(
        escape_text("it's \"q\" & <b>\nx\\", false),
        "it\\'s \\\"q\\\" &amp; &lt;b&gt;\\nx\\\\"
    );
    assert_eq!(escape_text("50%", true), "50%%");
    assert_eq!(escape_text("50%", false), "50%");
}

#[test]
fn named_arguments_become_positional_in_en_order() {
    let (x, issues) = xml(&[("native.t", "{b} then {a} then {b}")]);
    assert!(issues.is_empty());
    assert!(
        x.contains("<string name=\"native_t\">%1$s then %2$s then %1$s</string>"),
        "{x}"
    );
}

#[test]
fn other_locales_reuse_en_positions_when_reordered() {
    let files = render_android(
        &mk(&[("native.t", "{a} {b}")], &[("native.t", "{b} {a}")]),
        &mut Issues::default(),
    );
    let de = file_text(&files, Locale("de"));
    assert!(de.contains(">%2$s %1$s<"), "{de}");
}

#[test]
fn plurals_expand_with_prefix_suffix_and_d_for_count() {
    let msg = "Got {count, plural, one {# packet} other {# packets}} from {who}.";
    let (x, issues) = xml(&[("native.p", msg)]);
    assert!(issues.is_empty(), "{issues:?}");
    assert!(x.contains("<plurals name=\"native_p\">"));
    assert!(
        x.contains("<item quantity=\"one\">Got %1$d packet from %2$s.</item>"),
        "{x}"
    );
    assert!(x.contains("<item quantity=\"other\">Got %1$d packets from %2$s.</item>"));
}

#[test]
fn select_exact_match_are_errors_and_web_group_is_skipped() {
    let (_, issues) = xml(&[
        ("native.s", "{k, select, a {A} other {B}}"),
        ("native.e", "{n, plural, =0 {none} other {# x}}"),
        ("web.s", "{k, select, a {A} other {B}}"),
    ]);
    assert!(
        issues
            .iter()
            .any(|i| i.contains("\"native.s\": select is not supported"))
    );
    assert!(
        issues
            .iter()
            .any(|i| i.contains("\"native.e\"") && i.contains("=0"))
    );
    assert!(!issues.iter().any(|i| i.contains("web.s")));
}

#[test]
fn leading_at_question_and_surrounding_whitespace_are_protected() {
    let (x, _) = xml(&[
        ("native.a", "@home"),
        ("native.q", "?!"),
        ("native.w", " pad "),
    ]);
    assert!(
        x.contains(">\\@home<") && x.contains(">\\?!<") && x.contains(">\" pad \"<"),
        "{x}"
    );
}

#[test]
fn literal_percent_without_arguments_is_not_a_format() {
    let (x, _) = xml(&[("native.pc", "100% sure")]);
    assert!(
        x.contains("<string name=\"native_pc\" formatted=\"false\">100% sure</string>"),
        "{x}"
    );
}

#[test]
fn resource_name_collisions_are_reported() {
    let (_, issues) = xml(&[("native.aB.c", "x"), ("native.a.bC", "y")]);
    assert!(
        issues
            .iter()
            .any(|i| i.contains("native_a_b_c") && i.contains("both")),
        "{issues:?}"
    );
}
