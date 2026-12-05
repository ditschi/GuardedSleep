//! The data manifest: which clips train, validate and test, and their licences. FSD50K clips come
//! from the labels and per-clip metadata of the HF mirror; ESC-50, Donate-a-Cry and LibriSpeech are
//! scanned from folders `prep.sh` fills. Only CC0 and CC-BY FSD50K clips are ever listed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

pub const GROUPS: [&str; 5] = [
    "baby_child",
    "adult_speech",
    "music_tv",
    "door_knock",
    "other",
];

/// FSD50K class names per group, in cap order (a clip counts against the first class it has).
const CLASSES: &[(&str, usize)] = &[
    ("Crying_and_sobbing", 0),
    ("Child_speech_and_kid_speaking", 0),
    ("Giggle", 0),
    ("Screaming", 0),
    ("Male_speech_and_man_speaking", 1),
    ("Female_speech_and_woman_speaking", 1),
    ("Music", 2),
    ("Singing", 2),
    ("Door", 3),
    ("Knock", 3),
    ("Slam", 3),
    ("Doorbell", 3),
    ("Thump_and_thud", 3),
    ("Walk_and_footsteps", 3),
    ("Bark", 4),
    ("Meow", 4),
    ("Cough", 4),
    ("Sneeze", 4),
    ("Breathing", 4),
    ("Water_tap_and_faucet", 4),
    ("Rain", 4),
    ("Wind", 4),
    ("Engine", 4),
    ("Typing", 4),
];

pub const DEV_CAP: usize = 300;
pub const EVAL_CAP: usize = 150;
/// Bytes fetched per clip: 4 s of 44.1 kHz 16-bit mono plus a header.
pub const RANGE_BYTES: usize = 352_844;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub path: String,
    pub source: String,
    pub split: String,
    pub group: usize,
    pub class: String,
    pub license: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum License {
    Cc0,
    CcBy,
    Other,
}

pub fn license_of(url: &str) -> License {
    if url.contains("/publicdomain/zero/") {
        License::Cc0
    } else if url.contains("/licenses/by/") {
        License::CcBy
    } else {
        License::Other
    }
}

fn fnv(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Splits one csv line into fields, honouring double quotes.
pub fn csv_fields(line: &str) -> Vec<String> {
    let (mut out, mut cur, mut quoted) = (Vec::new(), String::new(), false);
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out
}

/// One FSD50K csv row: file id, labels, and the dev split (`train`/`val`) when it has one.
pub struct FsdClip {
    pub id: String,
    pub labels: Vec<String>,
    pub split: String,
}

pub fn parse_fsd_csv(csv: &str, default_split: &str) -> Vec<FsdClip> {
    csv.lines()
        .skip(1)
        .filter_map(|l| {
            let f = csv_fields(l);
            Some(FsdClip {
                id: f.first()?.clone(),
                labels: f.get(1)?.split(',').map(str::to_string).collect(),
                split: f
                    .get(3)
                    .cloned()
                    .unwrap_or_else(|| default_split.to_string()),
            })
        })
        .collect()
}

/// The (group, cap class) of a clip, or `None` when it hits no class or classes of two groups.
fn classify(labels: &[String]) -> Option<(usize, &'static str)> {
    let hits: Vec<(usize, &'static str)> = CLASSES
        .iter()
        .filter(|(c, _)| labels.iter().any(|l| l == c))
        .map(|&(c, g)| (g, c))
        .collect();
    let first = *hits.first()?;
    hits.iter().all(|h| h.0 == first.0).then_some(first)
}

/// FSD50K rows: CC0/CC-BY only, at most the cap per class and split, in a fixed order.
/// `licenses` maps a clip id to its licence url.
type PickKey<'a> = (String, &'a str);
type Pick<'a> = (u64, &'a FsdClip, usize);

pub fn fsd_rows(
    dev: &[FsdClip],
    eval: &[FsdClip],
    licenses: &BTreeMap<String, String>,
) -> Vec<Row> {
    let mut picked: BTreeMap<PickKey<'_>, Vec<Pick<'_>>> = BTreeMap::new();
    for (clips, dir) in [(dev, "dev"), (eval, "eval")] {
        for c in clips {
            let lic = licenses.get(&c.id).map_or("", String::as_str);
            if license_of(lic) == License::Other {
                continue;
            }
            if let Some((g, class)) = classify(&c.labels) {
                let split = if dir == "eval" {
                    "test"
                } else {
                    c.split.as_str()
                };
                let key = (format!("{dir}/{split}"), class);
                picked.entry(key).or_default().push((fnv(&c.id), c, g));
            }
        }
    }
    let mut rows = Vec::new();
    for ((dirsplit, class), mut v) in picked {
        v.sort_by_key(|x| x.0);
        let (dir, split) = dirsplit.split_once('/').unwrap_or(("dev", "train"));
        let cap = if dir == "eval" { EVAL_CAP } else { DEV_CAP };
        // Validation only fixes the threshold, so half the cap is enough.
        let cap = if dir == "dev" && split == "val" {
            cap / 2
        } else {
            cap
        };
        for (_, c, g) in v.into_iter().take(cap) {
            let lic = licenses.get(&c.id).cloned().unwrap_or_default();
            rows.push(Row {
                path: format!("fsd/{dir}/{}.wav", c.id),
                source: format!("fsd50k-{dir}"),
                split: split.to_string(),
                group: g,
                class: class.to_string(),
                license: if license_of(&lic) == License::Cc0 {
                    "cc0"
                } else {
                    "cc-by"
                }
                .into(),
            });
        }
    }
    rows
}

/// Test-only and LibriSpeech rows from the folders prep.sh fills:
/// `esc50/<group>/*.wav`, `donate-a-cry/*.wav`, `libri/{A,B,C}/*.wav`.
pub fn scan_folders(data: &Path) -> Vec<Row> {
    let wavs = |dir: &Path| -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .filter(|n| n.ends_with(".wav"))
            .collect();
        v.sort();
        v
    };
    let mut rows = Vec::new();
    let mut add = |rel: String, source: &str, split: &str, group: usize, license: &str| {
        rows.push(Row {
            class: rel.rsplit('/').nth(1).unwrap_or("").to_string(),
            path: rel,
            source: source.into(),
            split: split.into(),
            group,
            license: license.into(),
        });
    };
    for (gi, g) in GROUPS.iter().enumerate() {
        for n in wavs(&data.join("esc50").join(g)) {
            add(
                format!("esc50/{g}/{n}"),
                "esc50",
                "test",
                gi,
                "cc-by-nc (test only)",
            );
        }
    }
    for n in wavs(&data.join("donate-a-cry")) {
        add(
            format!("donate-a-cry/{n}"),
            "donate-a-cry",
            "test",
            0,
            "unclear (test only)",
        );
    }
    for (dir, split) in [("A", "train"), ("B", "val"), ("C", "test")] {
        for n in wavs(&data.join("libri").join(dir)) {
            add(format!("libri/{dir}/{n}"), "librispeech", split, 1, "cc-by");
        }
    }
    rows
}

/// Fails when an FSD50K or LibriSpeech row has a licence other than CC0 or CC-BY, or when a clip of a
/// non-commercial or unclear source is used outside the test split.
pub fn check(rows: &[Row]) -> Result<(), String> {
    for r in rows {
        let free = r.license == "cc0" || r.license == "cc-by";
        if !free && r.split != "test" {
            return Err(format!(
                "{}: licence {:?} outside the test split",
                r.path, r.license
            ));
        }
        if r.source.starts_with("fsd50k") && !free {
            return Err(format!(
                "{}: licence {:?} in an FSD50K row",
                r.path, r.license
            ));
        }
    }
    Ok(())
}

pub fn to_tsv(rows: &[Row]) -> String {
    let mut s = String::from("path\tsource\tsplit\tgroup\tclass\tlicense\n");
    for r in rows {
        let _ = writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}",
            r.path, r.source, r.split, GROUPS[r.group], r.class, r.license
        );
    }
    s
}

pub fn from_tsv(tsv: &str) -> Vec<Row> {
    tsv.lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Some(Row {
                path: (*f.first()?).into(),
                source: (*f.get(1)?).into(),
                split: (*f.get(2)?).into(),
                group: GROUPS.iter().position(|g| Some(*g) == f.get(3).copied())?,
                class: (*f.get(4)?).into(),
                license: (*f.get(5)?).into(),
            })
        })
        .collect()
}

/// `CREDITS.md` for the CC-BY clips: title, uploader and licence per FSD50K clip.
pub fn credits(rows: &[Row], info: &BTreeMap<String, serde_json::Value>) -> String {
    let mut seen = BTreeSet::new();
    let mut s = String::from(
        "# Credits\n\nCC-BY clips from FSD50K (Freesound). CC0 clips need no credit.\n\n",
    );
    for r in rows {
        let id = r
            .path
            .rsplit('/')
            .next()
            .and_then(|f| f.strip_suffix(".wav"))
            .unwrap_or("");
        if !r.source.starts_with("fsd50k") || r.license != "cc-by" || !seen.insert(id.to_string()) {
            continue;
        }
        if let Some(i) = info.get(id) {
            let _ = writeln!(
                s,
                "- {id}: {} by {} ({})",
                i["title"].as_str().unwrap_or(""),
                i["uploader"].as_str().unwrap_or(""),
                i["license"].as_str().unwrap_or("")
            );
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(id: &str, labels: &str, split: &str) -> FsdClip {
        FsdClip {
            id: id.into(),
            labels: labels.split(',').map(str::to_string).collect(),
            split: split.into(),
        }
    }

    fn lic(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(a, b)| ((*a).into(), (*b).into()))
            .collect()
    }

    const CC0: &str = "http://creativecommons.org/publicdomain/zero/1.0/";
    const BY: &str = "http://creativecommons.org/licenses/by/3.0/";
    const NC: &str = "http://creativecommons.org/licenses/by-nc/3.0/";
    const SAMPLING: &str = "http://creativecommons.org/licenses/sampling+/1.0/";

    #[test]
    fn the_manifest_has_no_nc_or_sampling_clip() {
        let dev = vec![
            clip("1", "Knock", "train"),
            clip("2", "Knock", "train"),
            clip("3", "Knock", "train"),
            clip("4", "Knock", "val"),
        ];
        let licenses = lic(&[("1", CC0), ("2", NC), ("3", SAMPLING), ("4", BY)]);
        let rows = fsd_rows(&dev, &[], &licenses);
        let ids: Vec<&str> = rows.iter().map(|r| r.path.as_str()).collect();
        assert_eq!(ids.len(), 2, "{ids:?}");
        assert!(ids.contains(&"fsd/dev/1.wav") && ids.contains(&"fsd/dev/4.wav"));
        assert!(check(&rows).is_ok());
    }

    #[test]
    fn check_rejects_a_non_free_licence_outside_test() {
        let bad = Row {
            path: "x".into(),
            source: "fsd50k-dev".into(),
            split: "train".into(),
            group: 0,
            class: "c".into(),
            license: "cc-by-nc".into(),
        };
        assert!(check(&[bad]).is_err());
        let esc = Row {
            path: "y".into(),
            source: "esc50".into(),
            split: "test".into(),
            group: 0,
            class: "c".into(),
            license: "cc-by-nc (test only)".into(),
        };
        assert!(check(std::slice::from_ref(&esc)).is_ok());
        assert!(
            check(&[Row {
                split: "train".into(),
                ..esc
            }])
            .is_err()
        );
    }

    #[test]
    fn clips_of_two_groups_are_dropped_and_caps_hold() {
        let dev: Vec<FsdClip> = (0..500)
            .map(|i| clip(&i.to_string(), "Knock", "train"))
            .collect();
        let mut dev = dev;
        dev.push(clip("x", "Knock,Music", "train"));
        let licenses: BTreeMap<String, String> = dev
            .iter()
            .map(|c| (c.id.clone(), CC0.to_string()))
            .collect();
        let rows = fsd_rows(&dev, &[], &licenses);
        assert_eq!(rows.len(), DEV_CAP);
        assert!(rows.iter().all(|r| r.path != "fsd/dev/x.wav"));
    }

    #[test]
    fn tsv_round_trips() {
        let rows = vec![Row {
            path: "a/b.wav".into(),
            source: "esc50".into(),
            split: "test".into(),
            group: 3,
            class: "k".into(),
            license: "cc0".into(),
        }];
        assert_eq!(from_tsv(&to_tsv(&rows)), rows);
    }

    #[test]
    fn csv_fields_honour_quotes() {
        assert_eq!(
            csv_fields("1,\"a,b\",/m/x,val"),
            vec!["1", "a,b", "/m/x", "val"]
        );
    }
}
