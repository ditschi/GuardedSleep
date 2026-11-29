//! The deterministic generator of attempt ids.

/// SplitMix64 (Steele, Lea and Flood), seeded from the platform's entropy at `start`. It only
/// names attempts, so it needs to be reproducible, not secret; nonces and secrets come from the
/// CSPRNG.
pub(super) struct SplitMix64(pub(super) u64);

/// The increment of the generator's counter (2^64 divided by the golden ratio).
const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

impl SplitMix64 {
    pub(super) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(GOLDEN_GAMMA);
        let z = xor_shift_multiply(self.0, 30, 0xBF58_476D_1CE4_E5B9);
        let z = xor_shift_multiply(z, 27, 0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// One round of the output mix: fold the high bits down, then spread them with an odd factor.
fn xor_shift_multiply(z: u64, shift: u32, factor: u64) -> u64 {
    (z ^ (z >> shift)).wrapping_mul(factor)
}
