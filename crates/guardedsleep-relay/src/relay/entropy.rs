//! The relay's source of unpredictable bytes, injected so that the crate stays free of OS
//! randomness.

/// Source of unpredictable bytes, injected so that the crate stays free of OS randomness.
pub trait Entropy {
    fn fill(&mut self, buf: &mut [u8]);
}

/// Added to the state before every output of the splitmix64 stream.
const STREAM_STEP: u64 = 0x9E37_79B9_7F4A_7C15;

/// One xor-shift-multiply round of the splitmix64 finalizer.
fn mix_round(z: u64, shift: u32, multiplier: u64) -> u64 {
    (z ^ (z >> shift)).wrapping_mul(multiplier)
}

/// Splitmix64 stream for tests and simulation. Predictable: never use it on a live listener.
#[derive(Debug, Clone)]
pub struct DeterministicEntropy(u64);

impl DeterministicEntropy {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(STREAM_STEP);
        let z = mix_round(self.0, 30, 0xBF58_476D_1CE4_E5B9);
        let z = mix_round(z, 27, 0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

impl Entropy for DeterministicEntropy {
    fn fill(&mut self, buf: &mut [u8]) {
        for chunk in buf.chunks_mut(8) {
            let bytes = self.next().to_le_bytes();
            for (dst, src) in chunk.iter_mut().zip(bytes) {
                *dst = src;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stream_is_deterministic_and_matches_splitmix64() {
        let mut a = DeterministicEntropy::new(0);
        let mut b = DeterministicEntropy::new(0);
        assert_eq!(a.next(), b.next());
        // Reference output of splitmix64 for seed 0.
        assert_eq!(DeterministicEntropy::new(0).next(), 0xE220_A839_7B1D_CDAF);
    }

    #[test]
    fn the_stream_differs_per_call() {
        let mut e = DeterministicEntropy::new(1);
        let (mut a, mut b) = ([0u8; 16], [0u8; 16]);
        e.fill(&mut a);
        e.fill(&mut b);
        assert_ne!(a, b);
    }

    #[test]
    fn fill_covers_partial_trailing_chunks() {
        let mut buf = [0u8; 11];
        DeterministicEntropy::new(1).fill(&mut buf);
        assert!(buf.iter().any(|b| *b != 0));
    }
}
