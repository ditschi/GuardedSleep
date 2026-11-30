//! Sequence and replay windows.

use std::collections::{BTreeSet, VecDeque};

use super::units::{Distance, Nonce, Seq};
use super::{HARD_CAP, REPLAY_IDS, REPLAY_WINDOW_MS, SEQ_WINDOW};
use crate::time::MonoMs;

const SEQ_WORDS: usize = (SEQ_WINDOW / 64) as usize;

/// Which of the last [`SEQ_WINDOW`] sequence numbers of one sender session were seen.
pub(super) struct SeqWindow {
    highest: Option<Seq>,
    /// Bit `i` set: `highest - i` was seen.
    bits: [u64; SEQ_WORDS],
}

impl SeqWindow {
    pub(super) fn new() -> Self {
        Self {
            highest: None,
            bits: [0; SEQ_WORDS],
        }
    }

    pub(super) fn is_new(&self, seq: Seq) -> bool {
        let Some(high) = self.highest else {
            return true;
        };
        match seq.behind(high) {
            None => true,
            Some(back) => back.is_inside_window() && self.is_unseen(back),
        }
    }

    /// Whether the number `back` behind the highest one was not seen yet.
    fn is_unseen(&self, back: Distance) -> bool {
        let (word, bit) = back.word_and_bit();
        self.bits.get(word).is_some_and(|w| (w >> bit) & 1 == 0)
    }

    pub(super) fn mark(&mut self, seq: Seq) {
        match self.highest.and_then(|high| seq.behind(high)) {
            Some(back) => self.set_bit(back),
            None => self.advance_to(seq),
        }
    }

    fn set_bit(&mut self, back: Distance) {
        let (word, bit) = back.word_and_bit();
        if let Some(w) = self.bits.get_mut(word) {
            *w |= 1 << bit;
        }
    }

    /// `seq` is ahead of the highest one (or the first): slide the window up to it.
    fn advance_to(&mut self, seq: Seq) {
        let shift = self.highest.map_or(Distance(0), |high| seq.ahead_of(high));
        self.shift_up(shift);
        self.highest = Some(seq);
        self.set_bit(Distance(0));
    }

    fn shift_up(&mut self, shift: Distance) {
        if !shift.is_inside_window() {
            self.bits = [0; SEQ_WORDS];
            return;
        }
        let (words, bits) = shift.word_and_bit();
        let old = self.bits;
        for (i, slot) in self.bits.iter_mut().enumerate() {
            let lo = i.checked_sub(words).and_then(|j| old.get(j)).copied();
            let hi = i
                .checked_sub(words + 1)
                .and_then(|j| old.get(j))
                .copied()
                .unwrap_or(0);
            *slot = match (lo, bits) {
                (None, _) => 0,
                (Some(l), 0) => l,
                (Some(l), b) => (l << b) | (hi >> (64 - b)),
            };
        }
    }
}

/// Envelope ids processed in this run, across all mailboxes: at least [`REPLAY_IDS`] ids and at
/// least [`REPLAY_WINDOW_MS`] of history.
pub(super) struct ReplayWindow {
    order: VecDeque<(Nonce, MonoMs)>,
    seen: BTreeSet<Nonce>,
}

impl ReplayWindow {
    pub(super) fn new() -> Self {
        Self {
            order: VecDeque::new(),
            seen: BTreeSet::new(),
        }
    }

    pub(super) fn contains(&self, id: &Nonce) -> bool {
        self.seen.contains(id)
    }

    pub(super) fn record(&mut self, id: Nonce, now: MonoMs) {
        if self.seen.insert(id) {
            self.order.push_back((id, now));
        }
        while let Some((front_id, t)) = self.order.front().copied() {
            if !self.must_forget(now, t) {
                break;
            }
            self.order.pop_front();
            self.seen.remove(&front_id);
        }
    }

    /// The oldest id (recorded at `oldest`) goes when it is past the time bound and more than
    /// [`REPLAY_IDS`] are kept, or when the hard cap is exceeded.
    fn must_forget(&self, now: MonoMs, oldest: MonoMs) -> bool {
        self.is_aged_and_over(now, oldest) || self.order.len() > HARD_CAP
    }

    fn is_aged_and_over(&self, now: MonoMs, oldest: MonoMs) -> bool {
        now.since(oldest).as_millis() >= REPLAY_WINDOW_MS && self.order.len() > REPLAY_IDS
    }
}
