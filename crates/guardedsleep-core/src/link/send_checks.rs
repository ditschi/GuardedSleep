//! The baby's two self-checks of its audio sender (`quiet-link-no-rtp`): a leak while muted and a
//! resume that does not deliver packets. The platform measures; the core decides what follows.

use super::LinkAction;
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::protocol::MAX_SEND_LEAK_KBPS;

/// The night the estimate covers: kbit/s over 10 hours, in megabytes (rounded up).
fn mb_per_night(kbps: u32) -> u32 {
    // kbit/s * 36 000 s / 8 / 1 000 = kbps * 4.5
    (kbps.saturating_mul(9)).div_ceil(2)
}

impl Link {
    /// The muted sender still sent: a notice for the baby UI, once per leak, and the rate in the
    /// status for the parent. `0` (a clean check) clears both and arms the notice again.
    pub(super) fn on_quiet_send_leak(&mut self, kbps: u32, out: &mut Vec<LinkAction>) {
        let kbps = kbps.min(u32::try_from(MAX_SEND_LEAK_KBPS).unwrap_or(u32::MAX));
        let leak = (kbps > 0).then_some(kbps);
        let first = self.audio.send_leak_kbps.is_none() && leak.is_some();
        if leak == self.audio.send_leak_kbps {
            return;
        }
        // A rate that changes within a running leak updates the parent, not the notice.
        self.audio.send_leak_kbps = leak;
        if first {
            emit(
                out,
                LinkEvent::QuietSendLeak {
                    kbps,
                    mb_per_night: mb_per_night(kbps),
                },
            );
        }
        self.flush_status(out);
    }

    /// Packets did not flow after an attach: one more attach, then "no sound" for the parent. The
    /// noise events are not touched: they travel over the DataChannel.
    pub(super) fn on_audio_resume_failed(&mut self, out: &mut Vec<LinkAction>) {
        self.audio.resume_failures = self.audio.resume_failures.saturating_add(1);
        if self.audio.resume_failures == 1 {
            out.push(LinkAction::RetryAudioAttach);
        } else if !self.audio.no_sound {
            self.audio.no_sound = true;
            self.flush_status(out);
        }
    }

    /// The microphone path switched: the next attach has its own check, so the last verdict goes.
    pub(super) fn reset_resume_check(&mut self, out: &mut Vec<LinkAction>) {
        self.audio.resume_failures = 0;
        if self.audio.no_sound {
            self.audio.no_sound = false;
            self.flush_status(out);
        }
    }
}
