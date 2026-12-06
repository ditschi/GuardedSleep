//! English copy rule: the person is "the child"; "baby" appears only in the role name
//! "baby device(s)". Checked on the master catalogue only (other locales use their own words).

use super::Flat;

/// One problem per English value that uses "baby", "babies" or "baby's" outside "baby device(s)".
pub fn baby_outside_role(master: &Flat) -> Vec<String> {
    master
        .iter()
        .filter_map(|(key, value)| {
            offending_word(value).map(|w| {
                format!(
                    "{}: \"{key}\" uses \"{w}\"; say \"the child\" (\"baby\" is only for \"baby device\")",
                    super::Locale::MASTER
                )
            })
        })
        .collect()
}

/// Words are letter runs with inner apostrophes, so `baby's` is one word and `{name}` is none.
fn words(text: &str) -> Vec<&str> {
    text.split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '\u{2019}'))
        .map(|w| w.trim_matches(|c| c == '\'' || c == '\u{2019}'))
        .filter(|w| !w.is_empty())
        .collect()
}

/// `device` or `devices`, also with a possessive (`device's`).
fn is_device(word: &str) -> bool {
    let w = word.to_lowercase();
    let stem = w
        .strip_suffix("'s")
        .or_else(|| w.strip_suffix("\u{2019}s"))
        .unwrap_or(&w);
    matches!(stem, "device" | "devices")
}

fn offending_word(value: &str) -> Option<String> {
    let ws = words(value);
    ws.iter().enumerate().find_map(|(i, w)| {
        let lower = w.to_lowercase();
        let is_baby = matches!(lower.as_str(), "baby" | "babies")
            || lower
                .strip_suffix("'s")
                .or_else(|| lower.strip_suffix("\u{2019}s"))
                == Some("baby");
        let role = lower == "baby" && ws.get(i + 1).is_some_and(|n| is_device(n));
        (is_baby && !role).then(|| w.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::issues::Issues;
    use std::path::Path;

    fn flat(key: &str, value: &str) -> Flat {
        vec![(key.to_string(), value.to_string())]
    }

    // spec: i18n/baby-outside-the-role-name-fails-failure
    #[test]
    fn baby_outside_the_role_name_names_key_and_word() {
        let problems = baby_outside_role(&flat("a.hint", "Your baby is making sounds"));
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("\"a.hint\"") && problems[0].contains("\"baby\""));
    }

    // spec: i18n/device-keeps-its-role-name
    #[test]
    fn baby_device_keeps_its_role_name() {
        for ok in [
            "Connected to the baby device",
            "Baby device stopped monitoring",
            "Check the baby device's volume.",
            "Forget these baby devices?",
        ] {
            assert!(baby_outside_role(&flat("a.k", ok)).is_empty(), "{ok}");
        }
    }

    #[test]
    fn plural_and_possessive_forms_fail() {
        for bad in [
            "Many babies",
            "The baby's room",
            "BABY monitor",
            "Baby devices and baby",
        ] {
            assert_eq!(baby_outside_role(&flat("a.k", bad)).len(), 1, "{bad}");
        }
    }

    // spec: i18n/child-named-as-child
    #[test]
    fn real_english_catalogue_calls_the_person_a_child() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
        let mut issues = Issues::default();
        let cat = crate::catalogue::load(&dir, &mut issues);
        assert!(issues.is_empty(), "{:?}", &*issues);
        let master = cat.master();
        assert_eq!(baby_outside_role(master), Vec::<String>::new());
        let hint = master
            .iter()
            .find(|(k, _)| k == "native.ui.setup.parentSinglePointOfFailure")
            .map(|(_, v)| v.as_str());
        assert_eq!(
            hint,
            Some(
                "Alerts for this child arrive only on this device. Keep it charged, nearby and with the sound on."
            )
        );
    }
}
