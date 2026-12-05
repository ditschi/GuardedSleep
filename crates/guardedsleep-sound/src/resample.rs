//! Rational polyphase resampler (windowed sinc) for capture audio.

use std::f64::consts::PI;

/// One-sided filter length in zero crossings of the low-pass.
const ZEROS: f64 = 16.0;

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-12 {
        1.0
    } else {
        (PI * x).sin() / (PI * x)
    }
}

fn blackman(t: f64) -> f64 {
    // t in -1..1
    let x = (t + 1.0) / 2.0;
    0.42 - 0.5 * (2.0 * PI * x).cos() + 0.08 * (4.0 * PI * x).cos()
}

/// Resamples mono `samples` from `from_hz` to `to_hz`, keeping the frequency and amplitude of what
/// is in the band below the lower Nyquist rate. Zero input beyond both ends.
pub fn resample(samples: &[f32], from_hz: u32, to_hz: u32) -> Vec<f32> {
    let nothing_to_do = samples.is_empty() || from_hz == 0 || to_hz == 0;
    if nothing_to_do {
        return Vec::new();
    }
    if from_hz == to_hz {
        return samples.to_vec();
    }
    let g = gcd(u64::from(from_hz), u64::from(to_hz));
    let (up, down) = (u64::from(to_hz) / g, u64::from(from_hz) / g);
    let fc = (up as f64 / down as f64).min(1.0);
    let half = (ZEROS / fc).ceil() as i64;
    let taps = (2 * half) as usize;
    // One normalised filter per output phase.
    let table: Vec<Vec<f64>> = (0..up)
        .map(|p| {
            let frac = (p * down % up) as f64 / up as f64;
            let mut h: Vec<f64> = (0..taps as i64)
                .map(|k| {
                    let t = (k - half + 1) as f64 - frac;
                    fc * sinc(fc * t) * blackman(t / half as f64)
                })
                .collect();
            let sum: f64 = h.iter().sum();
            h.iter_mut().for_each(|v| *v /= sum);
            h
        })
        .collect();
    let out_len = (samples.len() as u64 * up / down) as usize;
    (0..out_len as u64)
        .map(|n| {
            let pos = n * down;
            let base = (pos / up) as i64;
            let h = &table[(pos % up) as usize];
            let mut acc = 0.0;
            for (k, w) in h.iter().enumerate() {
                let idx = base + k as i64 - half + 1;
                if let Some(s) = usize::try_from(idx).ok().and_then(|i| samples.get(i)) {
                    acc += w * f64::from(*s);
                }
            }
            acc as f32
        })
        .collect()
}
