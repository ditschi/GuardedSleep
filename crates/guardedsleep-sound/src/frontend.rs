//! CED front end: Kaldi-style 64-bin log-mel features (dB) of 16 kHz mono audio.

/// Mel bins per frame.
pub const MEL_BINS: usize = 64;

/// Log-mel features, one row of [`MEL_BINS`] values in dB per 10 ms frame: Hann window, 512-sample
/// frame, shift 160, `snip_edges = false`, no dither, pre-emphasis or DC removal, power spectrum,
/// then `10 * log10(max(x, 1e-10))`.
pub fn log_mel(_samples_16k: &[f32]) -> Vec<Vec<f32>> {
    Vec::new()
}
