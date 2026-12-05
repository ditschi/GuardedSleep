//! Shared helpers of the integration tests: the committed test data and the model cache.

#![allow(dead_code)] // each test binary uses a different part

use std::path::{Path, PathBuf};

pub fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name)
}

/// 16-bit mono PCM of a RIFF/WAVE file as floats in [-1, 1].
pub fn read_wav(path: &Path) -> Vec<f32> {
    let b = std::fs::read(path).expect("read wav");
    assert_eq!(&b[..4], b"RIFF");
    let mut i = 12;
    while i + 8 <= b.len() {
        let size = u32::from_le_bytes([b[i + 4], b[i + 5], b[i + 6], b[i + 7]]) as usize;
        if &b[i..i + 4] == b"data" {
            return b[i + 8..i + 8 + size]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| f32::from(i16::from_le_bytes(*c)) / 32768.0)
                .collect();
        }
        i += 8 + size + (size & 1);
    }
    panic!("no data chunk");
}

/// A model file of the sound-lab cache (`scripts/sound-model.sh`), or `None` after printing why the
/// test is skipped. `GS_SOUND_CACHE` overrides the cache root.
pub fn cached(relative: &str) -> Option<PathBuf> {
    let root = std::env::var_os("GS_SOUND_CACHE")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache/guardedsleep/sound-lab"))
        })?;
    let p = root.join("models").join(relative);
    if p.is_file() {
        Some(p)
    } else {
        println!(
            "SKIPPED: needs sound-lab data ({} missing; run scripts/sound-model.sh)",
            p.display()
        );
        None
    }
}

/// Class display names of a label csv (`index,mid,display_name`, the name optionally quoted).
pub fn labels(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .expect("read labels")
        .lines()
        .skip(1)
        .map(|l| {
            let name = l.splitn(3, ',').nth(2).expect("three columns");
            name.trim_matches('"').to_string()
        })
        .collect()
}
