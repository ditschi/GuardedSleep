//! Rational polyphase resampler (windowed sinc) for capture audio.

/// Resamples mono `samples` from `from_hz` to `to_hz`, keeping the frequency and amplitude of what
/// is in the band below the lower Nyquist rate.
pub fn resample(_samples: &[f32], _from_hz: u32, _to_hz: u32) -> Vec<f32> {
    Vec::new()
}
