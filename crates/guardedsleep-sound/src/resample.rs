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
            // Output n sits at n * down / up input samples; the table is looked up by its
            // remainder `p = n * down % up`, so phase p is p / up of an input step.
            let frac = p as f64 / up as f64;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gcd_is_the_greatest_common_divisor() {
        assert_eq!(gcd(48_000, 16_000), 16_000);
        assert_eq!(gcd(44_100, 16_000), 100);
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(18, 12), 6);
        assert_eq!(gcd(7, 0), 7);
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(gcd(13, 7), 1);
    }

    #[test]
    fn sinc_has_its_zeros_at_the_integers() {
        assert_eq!(sinc(0.0), 1.0);
        assert!(sinc(1.0).abs() < 1e-12 && sinc(-2.0).abs() < 1e-12);
        assert!((sinc(0.5) - 2.0 / PI).abs() < 1e-12);
        assert!((sinc(-0.5) - sinc(0.5)).abs() < 1e-15);
        assert!((sinc(1.5) + 2.0 / (3.0 * PI)).abs() < 1e-12);
    }

    #[test]
    fn blackman_is_a_symmetric_bell() {
        assert!(blackman(-1.0).abs() < 1e-12 && blackman(1.0).abs() < 1e-12);
        assert!((blackman(0.0) - 1.0).abs() < 1e-12);
        // 0.42 - 0.5 cos(pi/2) + 0.08 cos(pi) = 0.34
        assert!((blackman(-0.5) - 0.34).abs() < 1e-12);
        assert!((blackman(0.5) - blackman(-0.5)).abs() < 1e-12);
        assert!(blackman(0.25) > blackman(0.5) && blackman(0.0) > blackman(0.25));
    }
}
