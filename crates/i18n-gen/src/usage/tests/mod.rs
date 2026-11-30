use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::*;

/// A file of the fixture tree: its path below the root and its text.
struct TestFile<'a> {
    rel: &'a str,
    body: &'a str,
}

impl TestFile<'_> {
    fn write_to(&self, root: &Path) {
        let p = root.join(self.rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, self.body).unwrap();
    }
}

fn fixture() -> (tempdir::Dir, Usage) {
    let d = tempdir::Dir::new();
    let files = [
        TestFile {
            rel: "android/app/src/main/kotlin/A.kt",
            body: "Text(stringResource(R.string.native_ui_title))\n\
             pluralStringResource(R.plurals.native_ui_missed, n, n)\n",
        },
        TestFile {
            rel: "android/app/src/main/res/xml/c.xml",
            body: "<x android:label=\"@string/native_ui_label\"/>",
        },
        // Build output is not source: its references do not count.
        TestFile {
            rel: "android/app/build/gen/B.kt",
            body: "R.string.native_ui_only_in_build",
        },
        TestFile {
            rel: "web/src/Screen.svelte",
            body: "<p>{$t(\"web.a.title\")}</p>\n<script>const MAP = { x: 'web.a.mapped', y: `web.a.tpl` };</script>",
        },
        TestFile {
            rel: "web/src/a.test.ts",
            body: "t(\"web.a.only_in_test\")",
        },
        TestFile {
            rel: "web/src/generated/en.ts",
            body: "\"web.a.generated\"",
        },
    ];
    for file in &files {
        file.write_to(d.path());
    }
    let u = Usage::scan(&d.path().join("android"), &d.path().join("web/src"));
    (d, u)
}

#[test]
fn android_plural_and_xml_references_count() {
    let (_d, u) = fixture();
    assert!(u.is_used(MessageKey("native.ui.title")));
    assert!(u.is_used(MessageKey("native.ui.missed")));
    assert!(u.is_used(MessageKey("native.ui.label")));
    assert!(!u.is_used(MessageKey("native.ui.onlyInBuild")));
}

#[test]
fn web_literals_in_calls_maps_and_templates_count() {
    let (_d, u) = fixture();
    assert!(
        u.is_used(MessageKey("web.a.title"))
            && u.is_used(MessageKey("web.a.mapped"))
            && u.is_used(MessageKey("web.a.tpl"))
    );
}

#[test]
fn tests_and_generated_bundles_do_not_count() {
    let (_d, u) = fixture();
    assert!(!u.is_used(MessageKey("web.a.only_in_test")));
    assert!(!u.is_used(MessageKey("web.a.generated")));
}

#[test]
fn android_names_do_not_use_web_only_groups() {
    // `web.*` keys are not Android resources, even if a same-named resource is referenced.
    let u = Usage {
        android: HashSet::from(["web_a_title".to_string()]),
        web: HashSet::new(),
    };
    assert!(!u.is_used(MessageKey("web.a.title")));
}

#[test]
fn core_group_is_used_by_rule() {
    let (_d, u) = fixture();
    assert!(u.is_used(MessageKey("core.serverUnreachable")));
    assert!(!u.is_used(MessageKey("corex.serverUnreachable")));
}

#[test]
fn unused_keys_are_named() {
    let (_d, u) = fixture();
    let keys = [
        "native.ui.title",
        "native.ui.dead",
        "core.peerAbsent",
        "web.a.dead",
    ];
    let problems = unused_keys(keys.iter().copied(), &u);
    assert_eq!(problems.len(), 2);
    assert!(problems[0].contains("native.ui.dead") && problems[1].contains("web.a.dead"));
}

/// Minimal temp dir (no extra dependency): removed on drop.
mod tempdir {
    use std::path::{Path, PathBuf};
    pub struct Dir(PathBuf);
    impl Dir {
        pub fn new() -> Self {
            use std::sync::atomic::{AtomicU32, Ordering};
            static N: AtomicU32 = AtomicU32::new(0);
            let p = std::env::temp_dir().join(format!(
                "i18n-gen-usage-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&p).unwrap();
            Dir(p)
        }
        pub fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}
