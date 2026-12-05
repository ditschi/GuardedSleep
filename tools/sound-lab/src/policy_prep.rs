//! `sound-lab policy prep`: synthetic loud periods in the signal domain, scored once per YAMNet
//! frame and cached, so every policy sweep afterwards is a pure function of the cache.
//!
//! Periods (all seeded, so a rerun builds the same audio):
//! - `onset`: a 40 s non-child background (clips glued with 50 ms crossfades) with one child clip
//!   mixed in at a given SNR against the background RMS over the child span;
//! - `child`: a child clip looped to 10 s;
//! - `nonchild`: a 40 s background alone, of one group or of all four.
//!
//! Every clip comes from one split, so a period never mixes validation and test clips.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use guardedsleep_sound::groups::group_of;
use guardedsleep_sound::model::Model;

use crate::audio;
use crate::features::{MODELS, load};
use crate::manifest::Row;

pub const SLOTS: usize = 8;
/// Samples of one YAMNet frame (0.96 s) and of its hop (0.48 s) at 16 kHz.
pub const FRAME: usize = 15_360;
pub const HOP: usize = 7_680;
pub const SNRS: [i32; 5] = [-10, -5, 0, 5, 10];
pub const ONSETS: [f64; 3] = [3.0, 15.0, 28.0];
pub const BG_SECS: usize = 40;
const CHILD_SECS: usize = 10;
const LEVEL: f32 = 0.1;
const FADE: usize = 800;
const MAX_CLIP: usize = 160_000;
const HZ: usize = 16_000;
const SOFT: [&str; 3] = ["Baby laughter", "Children playing", "Child singing"];
const CORE: [&str; 6] = [
    "Baby cry, infant cry",
    "Crying, sobbing",
    "Whimper",
    "Babbling",
    "Child speech, kid speaking",
    "Children shouting",
];

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n.max(1) as u64) as usize
    }
}

pub struct Spec {
    pub kind: &'static str,
    /// `tv` (adult speech and music/TV) or `mix` for onsets; a group name or `mix` for non-child.
    pub bg: String,
    /// Index into the rows of the child clip.
    pub child: Option<usize>,
    pub snr: i32,
    pub onset: f64,
    pub secs: usize,
    pub seed: u64,
}

/// Which pool of non-child rows a background kind draws from.
fn pool(rows: &[Row], split: &str, bg: &str) -> Vec<usize> {
    let ok = |g: usize| match bg {
        "mix" => g != 0,
        "tv" => g == 1 || g == 2,
        name => crate::manifest::GROUPS[g] == name,
    };
    (0..rows.len())
        .filter(|&i| rows[i].split == split && ok(rows[i].group))
        .collect()
}

/// The period list of one split. `limit` keeps only that many child clips and half as many
/// non-child periods per kind (a smoke test).
pub fn specs(rows: &[Row], split: &str, limit: Option<usize>) -> Vec<Spec> {
    let mut children: Vec<usize> = (0..rows.len())
        .filter(|&i| rows[i].split == split && rows[i].group == 0)
        .collect();
    let per_kind = if split == "test" { 150 } else { 50 };
    let per_kind = limit.map_or(per_kind, |l| (l / 2).max(2));
    if let Some(l) = limit {
        children.truncate(l);
    }
    let seed0 = if split == "test" { 7 } else { 3 } << 32;
    let mut out = Vec::new();
    for (ci, &c) in children.iter().enumerate() {
        out.push(Spec {
            kind: "child",
            bg: String::new(),
            child: Some(c),
            snr: 0,
            onset: 0.0,
            secs: CHILD_SECS,
            seed: seed0 + c as u64,
        });
        for (si, &snr) in SNRS.iter().enumerate() {
            let seed = seed0 + 1_000_000 + (c * 8 + si) as u64;
            let mut rng = Rng::new(seed);
            out.push(Spec {
                kind: "onset",
                bg: if (ci + si) % 2 == 0 { "tv" } else { "mix" }.into(),
                child: Some(c),
                snr,
                onset: ONSETS[rng.below(ONSETS.len())],
                secs: BG_SECS,
                seed,
            });
        }
    }
    for (ki, bg) in ["adult_speech", "music_tv", "door_knock", "other", "mix"]
        .iter()
        .enumerate()
    {
        for i in 0..per_kind {
            out.push(Spec {
                kind: "nonchild",
                bg: (*bg).into(),
                child: None,
                snr: 0,
                onset: 0.0,
                secs: BG_SECS,
                seed: seed0 + 2_000_000 + (ki * 10_000 + i) as u64,
            });
        }
    }
    out
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

/// A clip at 16 kHz, at most 10 s, scaled to RMS [`LEVEL`]; `None` for silence or unreadable.
fn level_clip(data: &Path, row: &Row) -> Option<Vec<f32>> {
    let mut x = audio::clip_16k(&data.join(&row.path)).ok()?;
    x.truncate(MAX_CLIP);
    let r = rms(&x);
    (r > 1e-4).then(|| x.iter().map(|v| v * LEVEL / r).collect())
}

/// Appends `x` to `out` with a linear crossfade over the overlap.
fn append(out: &mut Vec<f32>, x: &[f32]) {
    let n = FADE.min(x.len()).min(out.len());
    let at = out.len() - n;
    for i in 0..n {
        let w = i as f32 / n as f32;
        out[at + i] = out[at + i] * (1.0 - w) + x[i] * w;
    }
    out.extend_from_slice(&x[n..]);
}

/// `secs` of audio made of clips picked by `pick`, which returns the next clip.
fn glue(secs: usize, mut pick: impl FnMut() -> Option<Vec<f32>>) -> Vec<f32> {
    let mut out = Vec::new();
    for _ in 0..400 {
        if out.len() >= secs * HZ {
            break;
        }
        if let Some(x) = pick() {
            append(&mut out, &x);
        }
    }
    out.resize(secs * HZ, 0.0);
    out
}

fn mix_child(bg: &mut [f32], child: &[f32], spec: &Spec) {
    let start = (spec.onset * HZ as f64) as usize;
    let end = (start + child.len()).min(bg.len());
    let span = rms(&bg[start..end]);
    let gain = span * 10f32.powf(spec.snr as f32 / 20.0) / rms(child).max(1e-9);
    for (i, b) in bg[start..end].iter_mut().enumerate() {
        let fade = (i.min(end - start - 1 - i).min(FADE)) as f32 / FADE as f32;
        *b += child[i] * gain * fade;
    }
}

/// The audio of one period; `None` when no clip could be read.
pub fn synth(spec: &Spec, rows: &[Row], split: &str, data: &Path) -> Option<Vec<f32>> {
    let mut rng = Rng::new(spec.seed);
    let child = spec.child.and_then(|c| level_clip(data, &rows[c]));
    if spec.kind == "child" {
        let c = child?;
        return Some(glue(spec.secs, || Some(c.clone())));
    }
    let bgs = pool(rows, split, &spec.bg);
    if bgs.is_empty() {
        return None;
    }
    let mut audio = glue(spec.secs, || {
        level_clip(data, &rows[bgs[rng.below(bgs.len())]])
    });
    if spec.kind == "onset" {
        mix_child(&mut audio, &child?, spec);
    }
    Some(audio)
}

/// Class indices behind the eight slots of a frame.
pub struct Slots(Vec<Vec<usize>>);

impl Slots {
    pub fn new(labels: &[String]) -> Self {
        let by = |f: &dyn Fn(&str) -> bool| -> Vec<usize> {
            (0..labels.len()).filter(|&i| f(&labels[i])).collect()
        };
        Self(vec![
            by(&|l| CORE.contains(&l)),
            by(&|l| SOFT.contains(&l)),
            by(&|l| l == "Screaming"),
            by(&|l| group_of(l) == 1 && l != "Screaming"),
            by(&|l| group_of(l) == 2),
            by(&|l| group_of(l) == 3),
            by(&|l| group_of(l) == 4),
        ])
    }

    /// Per frame: core child, soft child, screaming, adult speech, music/TV, door/knock, other
    /// (best class score of each) and the frame RMS in 0..1 (slot 7).
    pub fn frames(&self, model: &Model, audio: &[f32]) -> Result<Vec<[f32; SLOTS]>, String> {
        let scores = model.frame_scores(audio).map_err(|e| format!("{e:?}"))?;
        Ok(scores
            .iter()
            .enumerate()
            .map(|(f, s)| {
                let mut v = [0.0f32; SLOTS];
                for (slot, ix) in self.0.iter().enumerate() {
                    v[slot] = ix.iter().map(|&i| s[i]).fold(0.0, f32::max);
                }
                let a = (f * HOP).min(audio.len().saturating_sub(1));
                v[7] = rms(&audio[a..(a + FRAME).min(audio.len())]);
                v
            })
            .collect())
    }
}

fn dir(root: &Path) -> PathBuf {
    root.join("policy")
}

pub fn threads() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get().min(4))
}

type Scored = Vec<(usize, Vec<[f32; SLOTS]>)>;

fn score_all(
    root: &Path,
    data: &Path,
    rows: &[Row],
    split: &str,
    list: &[Spec],
) -> Result<Scored, String> {
    let n = threads();
    let spec = MODELS.last().ok_or("no model")?;
    let (_, labels) = load(root, spec)?;
    let slots = Slots::new(&labels);
    let slots = &slots;
    let done = std::sync::atomic::AtomicUsize::new(0);
    let done = &done;
    let parts: Vec<Result<Scored, String>> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..n)
            .map(|t| {
                s.spawn(move || -> Result<Scored, String> {
                    let (model, _) = load(root, spec)?;
                    let mut v = Vec::new();
                    for (i, sp) in list.iter().enumerate().filter(|(i, _)| i % n == t) {
                        let a = synth(sp, rows, split, data).ok_or("period without clips")?;
                        v.push((i, slots.frames(&model, &a)?));
                        let d = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                        if d.is_multiple_of(200) {
                            eprintln!("{split}: {d}/{} periods", list.len());
                        }
                    }
                    Ok(v)
                })
            })
            .collect();
        hs.into_iter()
            .map(|h| h.join().map_err(|_| "worker panicked".to_string())?)
            .collect()
    });
    let mut all: Scored = parts.into_iter().collect::<Result<Vec<_>, _>>()?.concat();
    all.sort_by_key(|p| p.0);
    Ok(all)
}

/// Builds and caches the periods of both splits (skips a split whose cache exists unless `force`).
pub fn prep(
    root: &Path,
    data: &Path,
    rows: &[Row],
    force: bool,
    limit: Option<usize>,
) -> Result<(), String> {
    std::fs::create_dir_all(dir(root)).map_err(|e| e.to_string())?;
    for split in ["val", "test"] {
        let bin = dir(root).join(format!("{split}.bin"));
        if bin.exists() && !force {
            println!("{split}: cached");
            continue;
        }
        let list = specs(rows, split, limit);
        let t0 = std::time::Instant::now();
        let scored = score_all(root, data, rows, split, &list)?;
        let (mut meta, mut raw) = (String::from("kind\tbg\tclip\tsnr\tonset\tframes\n"), vec![]);
        for (i, frames) in &scored {
            let sp = &list[*i];
            let clip = sp.child.map_or("", |c| rows[c].path.as_str());
            let _ = writeln!(
                meta,
                "{}\t{}\t{clip}\t{}\t{}\t{}",
                sp.kind,
                sp.bg,
                sp.snr,
                sp.onset,
                frames.len()
            );
            raw.extend(frames.iter().flatten().flat_map(|v| v.to_le_bytes()));
        }
        std::fs::write(dir(root).join(format!("{split}.meta.tsv")), meta)
            .map_err(|e| e.to_string())?;
        std::fs::write(&bin, raw).map_err(|e| e.to_string())?;
        println!(
            "{split}: {} periods in {:.0} s",
            list.len(),
            t0.elapsed().as_secs_f64()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(split: &str, group: usize, i: usize) -> Row {
        Row {
            path: format!("{split}/{group}/{i}.wav"),
            source: "x".into(),
            split: split.into(),
            group,
            class: "c".into(),
            license: "cc0".into(),
        }
    }

    #[test]
    fn the_period_list_is_seeded_and_stays_inside_its_split() {
        let mut rows = Vec::new();
        for split in ["val", "test"] {
            for g in 0..5 {
                rows.extend((0..4).map(|i| row(split, g, i)));
            }
        }
        let a = specs(&rows, "val", None);
        // per child clip: one pure period and five onset periods; 50 per non-child kind.
        assert_eq!(a.len(), 4 * 6 + 5 * 50);
        assert!(
            a.iter()
                .filter_map(|s| s.child)
                .all(|c| rows[c].split == "val")
        );
        let b = specs(&rows, "val", None);
        assert!(
            a.iter()
                .zip(&b)
                .all(|(x, y)| x.seed == y.seed && x.onset == y.onset)
        );
        assert!(
            a.iter()
                .filter(|s| s.kind == "onset")
                .all(|s| ONSETS.contains(&s.onset))
        );
    }

    #[test]
    fn a_crossfade_overlaps_by_the_fade_length() {
        let mut out = vec![1.0f32; 2000];
        append(&mut out, &vec![0.0f32; 3000]);
        assert_eq!(out.len(), 2000 + 3000 - FADE);
        assert!((out[2000 - FADE] - 1.0).abs() < 1e-6 && out[2000].abs() < 1e-6);
    }

    #[test]
    fn the_child_is_mixed_at_the_requested_snr() {
        let spec = Spec {
            kind: "onset",
            bg: String::new(),
            child: None,
            snr: -10,
            onset: 3.0,
            secs: 40,
            seed: 0,
        };
        let mut rng = Rng::new(1);
        let noise: Vec<f32> = (0..40 * HZ)
            .map(|_| (rng.below(2000) as f32 / 1000.0 - 1.0) * 0.17)
            .collect();
        let child: Vec<f32> = (0..4 * HZ).map(|i| (i as f32 * 0.05).sin()).collect();
        let mut mixed = noise.clone();
        mix_child(&mut mixed, &child, &spec);
        let (a, b) = (3 * HZ, 7 * HZ);
        let added: Vec<f32> = (a..b).map(|i| mixed[i] - noise[i]).collect();
        // noise over child in dB: +10 when the child is 10 dB below the noise (SNR -10).
        let below = 20.0 * (rms(&noise[a..b]) / rms(&added)).log10();
        assert!((below - 10.0).abs() < 0.2, "child is {below} dB below");
    }
}
