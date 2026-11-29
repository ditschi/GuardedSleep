//! Small value types of the envelope logic: time, sequence numbers, nonces and challenges.

use chacha20::rand_core::Rng;

use super::{CHALLENGE_LEN, NO_CHALLENGE, NONCE_LEN, SEQ_WINDOW};

/// A reading of the monotonic clock in milliseconds. The core never reads a clock itself; the
/// caller passes the reading with every call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct MonoMs(pub(super) u64);

impl MonoMs {
    /// Milliseconds from `earlier` to `self`; zero if the clock reads earlier.
    pub(super) fn since(self, earlier: MonoMs) -> u64 {
        self.0.saturating_sub(earlier.0)
    }
}

/// A per-session sequence number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Seq(pub(super) u32);

impl Seq {
    /// How far `self` lies behind `high`; `None` when it is ahead of it.
    pub(super) fn behind(self, high: Seq) -> Option<Distance> {
        high.0.checked_sub(self.0).map(Distance)
    }

    /// How far `self` lies ahead of `low`; zero when it is not.
    pub(super) fn ahead_of(self, low: Seq) -> Distance {
        Distance(self.0.saturating_sub(low.0))
    }
}

/// The distance between two sequence numbers, which is also a bit position in the sequence window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Distance(pub(super) u32);

impl Distance {
    /// Whether the distance still lies inside the [`SEQ_WINDOW`] numbers that are remembered.
    pub(super) fn is_inside_window(self) -> bool {
        self.0 < SEQ_WINDOW
    }

    /// The 64-bit word and the bit in it.
    pub(super) fn word_and_bit(self) -> (usize, u32) {
        ((self.0 / 64) as usize, self.0 % 64)
    }
}

/// The envelope id: 24 random bytes that are also the AEAD nonce.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Nonce(pub(super) [u8; NONCE_LEN]);

impl Nonce {
    pub(super) fn random<R: Rng>(rng: &mut R) -> Self {
        let mut bytes = [0u8; NONCE_LEN];
        rng.fill_bytes(&mut bytes);
        Self(bytes)
    }
}

/// A `here` challenge or the echo of one; all zeros means "none".
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Challenge(pub(super) [u8; CHALLENGE_LEN]);

impl Challenge {
    pub(super) const NONE: Challenge = Challenge(NO_CHALLENGE);

    /// A fresh non-zero challenge: all zeros is reserved for "none".
    pub(super) fn fresh<R: Rng>(rng: &mut R) -> Self {
        let mut bytes = NO_CHALLENGE;
        while bytes == NO_CHALLENGE {
            rng.fill_bytes(&mut bytes);
        }
        Self(bytes)
    }

    pub(super) fn is_set(&self) -> bool {
        self.0 != NO_CHALLENGE
    }

    /// Constant-time equality.
    pub(super) fn matches(&self, other: &Challenge) -> bool {
        ct_eq(&self.0, &other.0)
    }
}

/// Constant-time equality of two equally long byte arrays (challenges and pin tags).
pub(super) fn ct_eq<const N: usize>(a: &[u8; N], b: &[u8; N]) -> bool {
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}
