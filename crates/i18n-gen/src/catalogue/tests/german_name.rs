use super::*;
use crate::issues::Issues;
use std::path::Path;

fn german(key: &str) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
    let mut issues = Issues::default();
    let cat = load(&dir, &mut issues);
    assert!(issues.is_empty(), "{:?}", &*issues);
    cat.get(Locale("de"))
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.clone())
        .unwrap_or_else(|| panic!("no German message {key}"))
}

// spec: i18n/german-connection-name
#[test]
fn german_reconnecting_label_is_state_dot_name_never_an_inflected_sentence() {
    let state = german("native.ui.status.reconnecting");
    let pattern = german("native.ui.status.withName");
    assert_eq!(pattern, "{state} · {name}");
    let label = pattern
        .replace("{state}", &state)
        .replace("{name}", "Kinderzimmer");
    // The state text has no argument, so the name is never spliced into inflected text.
    assert!(!state.contains('{'), "{state}");
    assert_eq!(label, "Verbindung wird wiederhergestellt · Kinderzimmer");
}
