//! UniFFI surface over `guardedsleep-sound` for the dev build. Wrapper objects only; no panic
//! crosses the boundary (errors are [`SoundError`], a poisoned lock becomes one too).

// aihealth: disable=primitive_obsession -- UniFFI facade: Kotlin callers pass plain numbers; domain types live in guardedsleep-sound
// The UniFFI macros expand to `unsafe` FFI glue; like the other facades, this crate may allow it.
#![allow(unsafe_code)]

use std::sync::{Arc, Mutex};
use std::time::Instant;

use guardedsleep_sound::collector::Collector;
use guardedsleep_sound::groups::{GROUPS, group_max, parse_labels, top_k};
use guardedsleep_sound::head::Head;
use guardedsleep_sound::model::{Model, ModelKind};
use guardedsleep_sound::resample::resample;

// Kotlin package `uniffi.guardedsleep_sound`.
uniffi::setup_scaffolding!("guardedsleep_sound");

#[derive(Debug, uniffi::Error)]
pub enum SoundError {
    Model { reason: String },
    Labels { reason: String },
    Head { reason: String },
    Audio { reason: String },
    Internal,
}

impl std::fmt::Display for SoundError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Model { reason } => write!(f, "model: {reason}"),
            Self::Labels { reason } => write!(f, "labels: {reason}"),
            Self::Head { reason } => write!(f, "head: {reason}"),
            Self::Audio { reason } => write!(f, "audio: {reason}"),
            Self::Internal => write!(f, "internal error"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SoundModelKind {
    Ced,
    Yamnet,
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct Period {
    pub start_ms: u64,
    pub end_ms: u64,
    pub peak_rms: f64,
    pub capped: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct LabelScore {
    pub label: String,
    pub score: f32,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Scores {
    pub top10: Vec<LabelScore>,
    /// Zero-shot group maxima (`baby_child`, `adult_speech`, `music_tv`, `door_knock`, `other`).
    pub groups: Vec<LabelScore>,
    /// Linear-head outputs when a head was given.
    pub head_groups: Option<Vec<LabelScore>>,
    pub inference_ms: u64,
    /// `ced` or `yamnet`.
    pub model_id: String,
    /// Length and FNV-1a 64 of the model file, so a result names the exact bytes.
    pub model_version: String,
}

/// Loud-period collector over the 10 Hz RMS samples (observation only).
#[derive(uniffi::Object)]
pub struct SoundCollector {
    inner: Mutex<Collector>,
}

#[uniffi::export]
impl SoundCollector {
    #[uniffi::constructor]
    pub fn new(threshold: f64, hold_ms: u64) -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(Collector::new(threshold, hold_ms)),
        })
    }

    pub fn set_params(&self, threshold: f64, hold_ms: u64) {
        if let Ok(mut c) = self.inner.lock() {
            c.set_params(threshold, hold_ms);
        }
    }

    pub fn pause(&self, paused: bool, now_ms: u64) {
        if let Ok(mut c) = self.inner.lock() {
            c.pause(paused, now_ms);
        }
    }

    /// Returns a period once it is finished (gate quiet or the 30 s cap).
    pub fn sample(&self, now_ms: u64, rms: f64) -> Option<Period> {
        let p = self.inner.lock().ok()?.sample(now_ms, rms)?;
        Some(Period {
            start_ms: p.start_ms,
            end_ms: p.end_ms,
            peak_rms: p.peak_rms,
            capped: p.capped,
        })
    }
}

#[derive(uniffi::Object)]
pub struct SoundScorer {
    model: Model,
    labels: Vec<String>,
    head: Option<Head>,
    model_id: &'static str,
    model_version: String,
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn pairs(names: impl IntoIterator<Item = (String, f32)>) -> Vec<LabelScore> {
    names
        .into_iter()
        .map(|(label, score)| LabelScore { label, score })
        .collect()
}

#[uniffi::export]
impl SoundScorer {
    /// `head_json` is the output of `sound-lab train` (see `guardedsleep_sound::head`).
    #[uniffi::constructor]
    pub fn new(
        model_bytes: Vec<u8>,
        labels_csv: String,
        kind: SoundModelKind,
        head_json: Option<String>,
    ) -> Result<Arc<Self>, SoundError> {
        let (core_kind, model_id) = match kind {
            SoundModelKind::Ced => (ModelKind::Ced, "ced"),
            SoundModelKind::Yamnet => (ModelKind::Yamnet, "yamnet"),
        };
        let model = Model::load(core_kind, &model_bytes).map_err(|e| SoundError::Model {
            reason: format!("{e:?}"),
        })?;
        let labels = parse_labels(&labels_csv);
        if labels.is_empty() {
            return Err(SoundError::Labels {
                reason: "no classes".into(),
            });
        }
        let head = head_json
            .map(|j| Head::from_json(&j))
            .transpose()
            .map_err(|e| SoundError::Head { reason: e.0 })?;
        if head.as_ref().is_some_and(|h| h.inputs() != labels.len()) {
            return Err(SoundError::Head {
                reason: "head inputs differ from the class count".into(),
            });
        }
        Ok(Arc::new(Self {
            model,
            labels,
            head,
            model_id,
            model_version: format!("{}-{:016x}", model_bytes.len(), fnv1a(&model_bytes)),
        }))
    }

    /// Scores 32 kHz mono 16-bit PCM (about 1 s or more).
    pub fn score(&self, pcm_32k_i16: Vec<i16>) -> Result<Scores, SoundError> {
        if pcm_32k_i16.len() < 16_000 {
            return Err(SoundError::Audio {
                reason: "less than 0.5 s of audio".into(),
            });
        }
        let started = Instant::now();
        let pcm: Vec<f32> = pcm_32k_i16
            .iter()
            .map(|s| f32::from(*s) / 32768.0)
            .collect();
        let scores = self
            .model
            .scores(&resample(&pcm, 32_000, 16_000))
            .map_err(|e| SoundError::Model {
                reason: format!("{e:?}"),
            })?;
        if scores.len() != self.labels.len() {
            return Err(SoundError::Labels {
                reason: format!("{} scores for {} labels", scores.len(), self.labels.len()),
            });
        }
        let head_groups = match &self.head {
            Some(h) => Some(pairs(h.apply(&scores).ok_or(SoundError::Internal)?)),
            None => None,
        };
        let max = group_max(&self.labels, &scores);
        Ok(Scores {
            top10: top_k(&scores, 10)
                .into_iter()
                .filter_map(|(i, score)| {
                    Some(LabelScore {
                        label: self.labels.get(i)?.clone(),
                        score,
                    })
                })
                .collect(),
            groups: pairs(GROUPS.iter().zip(max).map(|(n, s)| ((*n).to_string(), s))),
            head_groups,
            inference_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            model_id: self.model_id.to_string(),
            model_version: self.model_version.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_model_bytes_are_an_error_not_a_panic() {
        let r = SoundScorer::new(
            vec![1, 2, 3],
            "i,m,n\n0,a,b\n".into(),
            SoundModelKind::Ced,
            None,
        );
        assert!(matches!(r, Err(SoundError::Model { .. })));
    }

    #[test]
    fn collector_wraps_the_core_collector() {
        let c = SoundCollector::new(0.2, 5_000);
        let mut got = None;
        for i in 0..400u64 {
            let rms = if (100..160).contains(&i) { 0.5 } else { 0.01 };
            got = got.or(c.sample(i * 100, rms));
        }
        let p = got.expect("one period");
        assert!(p.start_ms <= 8_000 && p.end_ms > p.start_ms && !p.capped);
    }
}
