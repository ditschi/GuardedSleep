//! Join-window waves (`parent-manager-role`, `link-supervision` "Join-window links open in
//! waves"): at most [`WAVE`] saved pairings start at once, so ten of them never exceed the
//! signaling limits of one address. The next pairing starts when a started one is trusted, and
//! the rest of the next wave [`WAVE_PAUSE_MS`] after the previous wave. Pure bookkeeping on
//! the hub's own time; links trusted tonight are not part of it.

use std::collections::VecDeque;

/// Links that start at once.
pub const WAVE: usize = 5;
/// The longest wait for an answer before the next wave starts.
pub const WAVE_PAUSE_MS: u64 = 20_000;

#[derive(Debug, Default)]
pub struct Waves {
    /// Link indices waiting to start, in order.
    pending: VecDeque<u8>,
    /// When the next wave starts without an answer.
    next_at: u64,
    /// Links whose answer already freed a slot.
    answered: Vec<bool>,
}

impl Waves {
    /// A start at `now` with `order` the links to start, in order: returns the first wave.
    pub fn begin(&mut self, now: u64, links: usize, order: Vec<u8>) -> Vec<u8> {
        self.answered = vec![false; links];
        self.pending = order.into();
        self.next_at = now.saturating_add(WAVE_PAUSE_MS);
        self.take(WAVE)
    }

    pub fn clear(&mut self) {
        self.pending.clear();
    }

    /// A link that starts on its own (a rejoin, a probe) leaves the queue.
    pub fn remove(&mut self, id: u8) {
        self.pending.retain(|p| *p != id);
    }

    /// The links to start now: one per newly trusted link, and the next wave when the pause is
    /// over. `trusted[i]` tells whether link `i` is trusted at the moment.
    pub fn due(&mut self, now: u64, trusted: &[bool], exists: impl Fn(u8) -> bool) -> Vec<u8> {
        self.pending.retain(|p| exists(*p));
        if self.pending.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (i, flag) in self.answered.iter_mut().enumerate() {
            if trusted.get(i).copied().unwrap_or(false) && !*flag {
                *flag = true;
                out.extend(self.pending.pop_front());
            }
        }
        if now >= self.next_at && !self.pending.is_empty() {
            out.extend(self.take(WAVE));
            self.next_at = now.saturating_add(WAVE_PAUSE_MS);
        }
        out
    }

    fn take(&mut self, n: usize) -> Vec<u8> {
        let n = n.min(self.pending.len());
        self.pending.drain(..n).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn begin_takes_one_wave_and_keeps_the_rest_in_order() {
        let mut w = Waves::default();
        assert_eq!(w.begin(0, 8, (0..8).collect()), vec![0, 1, 2, 3, 4]);
        assert_eq!(w.due(WAVE_PAUSE_MS, &[false; 8], |_| true), vec![5, 6, 7]);
    }

    #[test]
    fn a_forgotten_pairing_never_starts() {
        let mut w = Waves::default();
        w.begin(0, 7, (0..7).collect());
        assert_eq!(w.due(WAVE_PAUSE_MS, &[false; 7], |i| i != 5), vec![6]);
    }

    #[test]
    fn an_answer_counts_once() {
        let mut w = Waves::default();
        w.begin(0, 8, (0..8).collect());
        let mut trusted = [false; 8];
        trusted[0] = true;
        assert_eq!(w.due(1, &trusted, |_| true), vec![5]);
        assert!(w.due(2, &trusted, |_| true).is_empty());
    }
}
