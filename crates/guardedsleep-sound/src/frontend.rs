//! CED front end: Kaldi-style 64-bin log-mel features (dB) of 16 kHz mono audio.

use std::sync::Arc;

use rustfft::{Fft, FftPlanner, num_complex::Complex};

/// Mel bins per frame.
pub const MEL_BINS: usize = 64;
const SAMPLE_RATE: f64 = 16_000.0;
const FRAME: usize = 512;
const SHIFT: usize = 160;
const LOW_HZ: f64 = 0.0;
const HIGH_HZ: f64 = 8_000.0;
const FLOOR: f64 = 1e-10;

fn mel(hz: f64) -> f64 {
    1127.0 * (1.0 + hz / 700.0).ln()
}

/// Triangular Kaldi mel filters over the `FRAME / 2 + 1` power bins (the Nyquist bin stays 0).
fn filters() -> Vec<Vec<f64>> {
    let bins = FRAME / 2;
    let bin_hz = SAMPLE_RATE / FRAME as f64;
    let (lo, hi) = (mel(LOW_HZ), mel(HIGH_HZ));
    let delta = (hi - lo) / (MEL_BINS + 1) as f64;
    (0..MEL_BINS)
        .map(|b| {
            let left = lo + b as f64 * delta;
            let center = left + delta;
            let right = center + delta;
            (0..=bins)
                .map(|i| {
                    let m = mel(bin_hz * i as f64);
                    let inside_triangle = i < bins && m > left && m < right;
                    if inside_triangle {
                        if m <= center {
                            (m - left) / (center - left)
                        } else {
                            (right - m) / (right - center)
                        }
                    } else {
                        0.0
                    }
                })
                .collect()
        })
        .collect()
}

/// Symmetric Hann window (Kaldi "hanning").
fn window() -> Vec<f64> {
    let a = std::f64::consts::TAU / (FRAME - 1) as f64;
    (0..FRAME)
        .map(|i| 0.5 - 0.5 * (a * i as f64).cos())
        .collect()
}

/// Reflects an index outside `0..len` back into it, as Kaldi does for `snip_edges = false`.
fn reflect(i: i64, len: usize) -> usize {
    let n = len as i64;
    let mut r = i;
    if r < 0 {
        r = -r - 1;
    }
    if r >= n {
        r = 2 * n - 1 - r;
    }
    r.clamp(0, n - 1) as usize
}

/// Log-mel features, one row of [`MEL_BINS`] values in dB per 10 ms frame: Hann window, 512-sample
/// frame, shift 160, `snip_edges = false`, no dither, pre-emphasis or DC removal, power spectrum,
/// then `10 * log10(max(x, 1e-10))`. Samples are floats in [-1, 1].
pub fn log_mel(samples_16k: &[f32]) -> Vec<Vec<f32>> {
    if samples_16k.is_empty() {
        return Vec::new();
    }
    let frames = (samples_16k.len() + SHIFT / 2) / SHIFT;
    let fft: Arc<dyn Fft<f64>> = FftPlanner::new().plan_fft_forward(FRAME);
    let (win, banks) = (window(), filters());
    let mut buf = vec![Complex::new(0.0, 0.0); FRAME];
    (0..frames)
        .map(|f| {
            let start = (f * SHIFT + SHIFT / 2) as i64 - (FRAME / 2) as i64;
            for (k, slot) in buf.iter_mut().enumerate() {
                let s = samples_16k[reflect(start + k as i64, samples_16k.len())];
                *slot = Complex::new(f64::from(s) * win[k], 0.0);
            }
            fft.process(&mut buf);
            let power: Vec<f64> = buf[..=FRAME / 2].iter().map(Complex::norm_sqr).collect();
            banks
                .iter()
                .map(|w| {
                    let e: f64 = w.iter().zip(&power).map(|(a, b)| a * b).sum();
                    (10.0 * e.max(FLOOR).log10()) as f32
                })
                .collect()
        })
        .collect()
}
