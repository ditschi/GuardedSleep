//! The sequence and replay windows.

use crate::envelope::units::{Nonce, Seq};
use crate::envelope::window::{ReplayWindow, SeqWindow};
use crate::envelope::{NONCE_LEN, REPLAY_WINDOW_MS};
use crate::time::MonoMs;

/// A nonce whose first four bytes count `i` and whose other bytes are `fill`.
fn nonce(fill: u8, i: u32) -> Nonce {
    let mut id = [fill; NONCE_LEN];
    id[..4].copy_from_slice(&i.to_be_bytes());
    Nonce(id)
}

#[test]
fn seq_window_accepts_reordering_and_rejects_old_and_seen() {
    let mut w = SeqWindow::new();
    for s in [5u32, 3, 4, 300, 100] {
        let seq = Seq(s);
        assert!(w.is_new(seq), "{s}");
        w.mark(seq);
        assert!(!w.is_new(seq), "{s} twice");
    }
    assert!(!w.is_new(Seq(44)));
    assert!(w.is_new(Seq(45)));
    w.mark(Seq(10_000));
    assert!(!w.is_new(Seq(300)));
    assert!(w.is_new(Seq(9_999)));
}

#[test]
fn the_replay_window_keeps_ids_for_thirty_minutes_and_4096_ids() {
    let mut w = ReplayWindow::new();
    let old = MonoMs::new(0);
    let later = MonoMs::new(REPLAY_WINDOW_MS * 5);
    for i in 0..10u32 {
        w.record(nonce(0, i), old);
    }
    let id0 = nonce(0, 0);
    w.record(Nonce([0xEE; NONCE_LEN]), later);
    assert!(w.contains(&id0));
    for i in 0..5000u32 {
        w.record(nonce(1, i), later);
    }
    assert!(!w.contains(&id0));
    assert!(w.contains(&nonce(1, 4999)));
    assert!(w.contains(&nonce(1, 0)), "young ids are kept past 4096");
}
