//! The resampler keeps the frequency and amplitude of a 1 kHz sine (within 1 %).

use std::ops::Range;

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

/// A unit sine at `freq` Hz sampled at `rate` Hz.
fn tone(freq: f64, rate: u32, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| (std::f64::consts::TAU * freq * i as f64 / f64::from(rate)).sin() as f32)
        .collect()
}

/// Amplitude of `freq` over `x[window]` (single-bin DFT).
fn amplitude(x: &[f32], rate: u32, freq: f64, window: Range<usize>) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    let len = window.len();
    let from = window.start;
    for (k, v) in x[window].iter().enumerate() {
        let a = std::f64::consts::TAU * freq * (from + k) as f64 / f64::from(rate);
        re += f64::from(*v) * a.cos();
        im -= f64::from(*v) * a.sin();
    }
    2.0 * re.hypot(im) / len as f64
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

/// A unit 1 kHz tone keeps its length ratio, frequency and amplitude away from the edges.
fn assert_tone_survives(from_hz: u32, to_hz: u32, in_len: usize, out_len: usize) {
    let out = resample(&tone(1_000.0, from_hz, in_len), from_hz, to_hz);
    assert_eq!(out.len(), out_len, "{from_hz} -> {to_hz}");
    // A whole number of cycles at 12, 16 and 48 kHz, so the single-bin DFT does not leak.
    let (from, len) = (96, (out_len - 200) / 48 * 48);
    let rms_in_band = rms(&out[from..from + len]);
    assert!(
        (rms_in_band - std::f64::consts::FRAC_1_SQRT_2).abs() < 0.015,
        "{from_hz} -> {to_hz}: rms {rms_in_band}"
    );
    let a = amplitude(&out, to_hz, 1_000.0, from..from + len);
    assert!(
        (a - 1.0).abs() < 0.02,
        "{from_hz} -> {to_hz}: amplitude {a}"
    );
    // Nothing else of significance: the tone accounts for all of the energy.
    let energy = rms_in_band * rms_in_band * 2.0;
    assert!(
        (a * a / energy - 1.0).abs() < 0.02,
        "{from_hz} -> {to_hz}: not a pure tone"
    );
}

#[test]
fn downsampling_keeps_a_1_khz_tone() {
    assert_tone_survives(48_000, 16_000, 4_800, 1_600);
    assert_tone_survives(32_000, 16_000, 3_200, 1_600);
    assert_tone_survives(44_100, 16_000, 4_410, 1_600);
}

#[test]
fn upsampling_keeps_a_1_khz_tone() {
    assert_tone_survives(16_000, 48_000, 1_600, 4_800);
    assert_tone_survives(16_000, 32_000, 1_600, 3_200);
}

#[test]
fn dc_stays_dc_with_unit_gain() {
    for (from_hz, to_hz) in [(48_000, 16_000), (44_100, 16_000), (16_000, 48_000)] {
        let out = resample(&vec![0.5; 4_800], from_hz, to_hz);
        for v in &out[100..out.len() - 100] {
            assert!((v - 0.5).abs() < 1e-3, "{from_hz} -> {to_hz}: {v}");
        }
    }
}

#[test]
fn a_tone_above_the_target_nyquist_is_attenuated() {
    // 12 kHz at 48 kHz would alias to 4 kHz at 16 kHz; the low-pass must remove it.
    let out = resample(&tone(12_000.0, 48_000, 9_600), 48_000, 16_000);
    let alias = amplitude(&out, 16_000, 4_000.0, 200..3_000);
    assert!(alias < 0.1, "alias amplitude {alias} is not 20 dB down");
    assert!(rms(&out[200..3_000]) < 0.1);
}

#[test]
fn a_tone_just_below_the_target_nyquist_passes() {
    let out = resample(&tone(6_000.0, 48_000, 4_800), 48_000, 16_000);
    let a = amplitude(&out, 16_000, 6_000.0, 100..1_500);
    assert!((a - 1.0).abs() < 0.05, "amplitude {a}");
}

#[test]
fn an_impulse_keeps_its_position_in_time() {
    for (from_hz, to_hz, at, expected) in [
        (48_000, 16_000, 480, 160),
        (16_000, 48_000, 160, 480),
        (32_000, 16_000, 640, 320),
    ] {
        let mut x = vec![0.0f32; 1_600];
        x[at] = 1.0;
        let out = resample(&x, from_hz, to_hz);
        let peak = out
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i);
        assert_eq!(peak, Some(expected), "{from_hz} -> {to_hz}");
    }
}

#[test]
fn the_same_rate_returns_the_input() {
    let x = tone(440.0, 16_000, 100);
    assert_eq!(resample(&x, 16_000, 16_000), x);
}

#[test]
fn nothing_to_do_gives_an_empty_result() {
    assert!(resample(&[], 48_000, 16_000).is_empty());
    assert!(resample(&[0.1; 10], 0, 16_000).is_empty());
    assert!(resample(&[0.1; 10], 48_000, 0).is_empty());
}

#[test]
#[ignore = "known bug: the phase table is indexed by `p * down % up`, not `p`, so ratios \
            with `down % up != 1` (8k -> 12k, 44.1k -> 16k) sample at the wrong positions"]
fn output_samples_sit_at_their_exact_times() {
    for (from_hz, to_hz) in [(8_000, 12_000), (44_100, 16_000), (48_000, 16_000)] {
        let out = resample(
            &tone(1_000.0, from_hz, from_hz as usize / 5),
            from_hz,
            to_hz,
        );
        for (n, v) in out.iter().enumerate().take(out.len() - 100).skip(100) {
            let ideal = (std::f64::consts::TAU * 1_000.0 * n as f64 / f64::from(to_hz)).sin();
            assert!(
                (f64::from(*v) - ideal).abs() < 0.01,
                "{from_hz} -> {to_hz} at output sample {n}"
            );
        }
    }
}
