//! The resampler keeps the frequency and amplitude of a 1 kHz sine (within 1 %).

use guardedsleep_sound::resample::resample;

const TONE_HZ: f64 = 1_000.0;
const AMPLITUDE: f64 = 0.5;

fn sine(rate: u32, seconds: f64) -> Vec<f32> {
    let n = (f64::from(rate) * seconds) as usize;
    (0..n)
        .map(|i| {
            (AMPLITUDE * (std::f64::consts::TAU * TONE_HZ * i as f64 / f64::from(rate)).sin())
                as f32
        })
        .collect()
}

/// Frequency from rising zero crossings and amplitude from the RMS of the middle 80 %.
fn measure(x: &[f32], rate: u32) -> (f64, f64) {
    let mid = &x[x.len() / 10..x.len() - x.len() / 10];
    let crossings = mid.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
    let hz = crossings as f64 / (mid.len() as f64 / f64::from(rate));
    let rms = (mid.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / mid.len() as f64).sqrt();
    (hz, rms * std::f64::consts::SQRT_2)
}

fn check(to: u32) {
    let out = resample(&sine(48_000, 1.0), 48_000, to);
    let want_len = to as usize;
    assert!(
        out.len().abs_diff(want_len) <= 2,
        "length {} for {want_len}",
        out.len()
    );
    let (hz, amp) = measure(&out, to);
    assert!((hz / TONE_HZ - 1.0).abs() <= 0.01, "frequency {hz} Hz");
    assert!((amp / AMPLITUDE - 1.0).abs() <= 0.01, "amplitude {amp}");
}

#[test]
fn from_48_khz_to_16_khz() {
    check(16_000);
}

#[test]
fn from_48_khz_to_32_khz() {
    check(32_000);
}
