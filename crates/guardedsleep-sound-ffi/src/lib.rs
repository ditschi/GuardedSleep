//! UniFFI surface over `guardedsleep-sound` for the dev build. Wrapper objects only; no panic
//! crosses the boundary (errors are [`SoundError`], a poisoned lock becomes one too).

// aihealth: disable=primitive_obsession -- UniFFI facade: Kotlin callers pass plain numbers; domain types live in guardedsleep-sound
// The UniFFI macros expand to `unsafe` FFI glue; like the other facades, this crate may allow it.
#![allow(unsafe_code)]

use std::sync::{Arc, Mutex};
use std::time::Instant;

use sound::collector::Collector;
use sound::groups::{GROUPS, group_max, parse_labels, top_k};
use sound::head::Head;
use sound::model::{Model, ModelKind};
use sound::resample::resample;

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
    /// Position of the segment in its loud period: 0 for the first, then 1, 2, ...
    pub index: u32,
}

impl From<sound::collector::Period> for Period {
    fn from(p: sound::collector::Period) -> Self {
        Self {
            start_ms: p.start_ms,
            end_ms: p.end_ms,
            peak_rms: p.peak_rms,
            index: p.index,
        }
    }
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

    /// Returns a segment once it is finished (gate quiet or the 30 s cap).
    pub fn sample(&self, now_ms: u64, rms: f64) -> Option<Period> {
        self.inner
            .lock()
            .ok()?
            .sample(now_ms, rms)
            .map(Period::from)
    }
}

/// Mono 16-bit PCM from `from_hz` to `to_hz` with the core's low-pass resampler (no aliasing),
/// for the debug snippets (capture rate to 32 kHz).
#[uniffi::export]
pub fn resample_pcm(pcm: Vec<i16>, from_hz: u32, to_hz: u32) -> Vec<i16> {
    let floats: Vec<f32> = pcm.iter().map(|s| f32::from(*s) / 32768.0).collect();
    resample(&floats, from_hz, to_hz)
        .into_iter()
        .map(|v| (v * 32768.0).round().clamp(-32768.0, 32767.0) as i16)
        .collect()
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
    /// `head_json` is the output of `sound-lab train` (see `sound::head`).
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
        let mut core = Collector::new(0.2, 5_000);
        let (mut got, mut want) = (Vec::new(), Vec::new());
        for i in 0..400u64 {
            let rms = if (100..160).contains(&i) { 0.5 } else { 0.01 };
            got.extend(c.sample(i * 100, rms));
            want.extend(core.sample(i * 100, rms));
        }
        assert!(!want.is_empty(), "the input makes the core emit a period");
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.start_ms, w.start_ms);
            assert_eq!(g.end_ms, w.end_ms);
            assert_eq!(g.peak_rms, w.peak_rms);
            assert_eq!(g.index, w.index);
        }
    }

    /// A sine of `hz` at `rate`, one second, at 0.5 full scale.
    fn tone(hz: f64, rate: u32) -> Vec<i16> {
        (0..rate)
            .map(|n| {
                let t = f64::from(n) / f64::from(rate);
                (16_384.0 * (std::f64::consts::TAU * hz * t).sin()) as i16
            })
            .collect()
    }

    /// RMS of the middle of `pcm`, away from the filter edges.
    fn mid_rms(pcm: &[i16]) -> f64 {
        let mid = &pcm[pcm.len() / 4..pcm.len() * 3 / 4];
        (mid.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>() / mid.len() as f64).sqrt()
    }

    #[test]
    fn resample_pcm_does_not_alias_a_tone_above_the_new_nyquist_rate() {
        // 20 kHz is above 16 kHz (half of 32 kHz); nearest-sample picking would fold it to 12 kHz.
        let out = resample_pcm(tone(20_000.0, 48_000), 48_000, 32_000);
        assert_eq!(out.len(), 32_000);
        let passed = mid_rms(&resample_pcm(tone(1_000.0, 48_000), 48_000, 32_000));
        // 1 kHz keeps its level (0.5 full scale sine: 11585 RMS), 20 kHz falls below -40 dB.
        assert!((passed - 11_585.0).abs() < 600.0, "pass band rms {passed}");
        assert!(
            mid_rms(&out) < passed / 100.0,
            "stop band rms {}",
            mid_rms(&out)
        );
    }

    #[test]
    fn resample_pcm_of_nothing_is_nothing() {
        assert!(resample_pcm(Vec::new(), 48_000, 32_000).is_empty());
        assert!(resample_pcm(vec![1, 2], 0, 32_000).is_empty());
    }

    #[test]
    fn fnv1a_matches_the_published_vectors() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn pairs_keeps_names_scores_and_order() {
        let got = pairs([("b".to_string(), 0.5), ("a".to_string(), 0.25)]);
        assert_eq!(
            got,
            vec![
                LabelScore {
                    label: "b".into(),
                    score: 0.5
                },
                LabelScore {
                    label: "a".into(),
                    score: 0.25
                },
            ]
        );
        assert!(pairs(Vec::new()).is_empty());
    }

    #[test]
    fn errors_name_their_kind_and_reason() {
        let x = || "x".to_string();
        let cases = [
            (SoundError::Model { reason: x() }, "model: x"),
            (SoundError::Labels { reason: x() }, "labels: x"),
            (SoundError::Head { reason: x() }, "head: x"),
            (SoundError::Audio { reason: x() }, "audio: x"),
            (SoundError::Internal, "internal error"),
        ];
        for (err, text) in cases {
            assert_eq!(err.to_string(), text);
        }
    }

    /// Loud samples every 100 ms from `from` to `to`, then quiet ones until the gate releases;
    /// returns the first period.
    fn first_period(c: &SoundCollector, from: u64, to: u64) -> Option<Period> {
        let loud = (from..=to).step_by(100).map(|t| (t, 0.5));
        let quiet = (to + 100..=to + 4_000).step_by(100).map(|t| (t, 0.01));
        loud.chain(quiet).find_map(|(t, rms)| c.sample(t, rms))
    }

    #[test]
    fn set_params_reaches_the_collector() {
        // With a 60 s hold nothing fires within 2 s of noise; the shortened hold does.
        let c = SoundCollector::new(0.2, 60_000);
        assert_eq!(first_period(&c, 10_000, 12_000), None);
        let c = SoundCollector::new(0.2, 60_000);
        c.set_params(0.2, 500);
        let p = first_period(&c, 10_000, 12_000).expect("period under the new hold");
        assert_eq!(p.start_ms, 8_000);
        // A raised threshold makes the same noise quiet.
        let c = SoundCollector::new(0.2, 500);
        c.set_params(0.9, 500);
        assert_eq!(first_period(&c, 10_000, 12_000), None);
    }

    #[test]
    fn pause_reaches_the_collector() {
        let c = SoundCollector::new(0.2, 500);
        c.pause(true, 10_000);
        assert_eq!(c.sample(10_100, 0.5), None);
        assert_eq!(
            first_period(&c, 10_100, 12_000),
            None,
            "paused collector gets nothing"
        );
        // Ending the pause restarts the hold, so the stretch begins with the first sample after.
        let c = SoundCollector::new(0.2, 500);
        c.sample(10_000, 0.5);
        c.pause(true, 10_050);
        c.pause(false, 10_060);
        let p = first_period(&c, 10_100, 11_000).expect("period after the pause");
        assert_eq!(p.start_ms, 8_100);
    }
}
