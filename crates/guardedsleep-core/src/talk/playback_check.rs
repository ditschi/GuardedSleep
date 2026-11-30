//! The playback check of one talk (`talk-back` "Playback check"): the baby's own microphone against
//! the room before the chime. Level numbers only; nothing is kept beyond the peaks.

use super::levels::{CheckStart, db};
use super::{TALK_CHECK_NO_CHIME_MS, TALK_CHECK_VOICE_MS, TALK_HEARD_MIN_DB, TALK_VOICE_FLOOR};
use crate::protocol::PlaybackResult;

#[derive(Debug, Clone)]
pub struct PlaybackCheck {
    chime: bool,
    /// The room level before the talk in dB; `None` when the check cannot decide.
    baseline_db: Option<f64>,
    /// The voice has started (the chime, if any, is over).
    voice_at: Option<u64>,
    chime_peak_db: Option<f64>,
    voice_peak_db: Option<f64>,
    result: Option<PlaybackResult>,
}

impl PlaybackCheck {
    /// Starts the check when the chime would start.
    pub fn start(now: u64, start: CheckStart) -> Self {
        Self {
            chime: start.chime,
            baseline_db: start.baseline_db(now),
            voice_at: None,
            chime_peak_db: None,
            voice_peak_db: None,
            result: None,
        }
    }

    /// The chime is over and the voice starts now.
    pub fn voice_started(&mut self, now: u64) {
        self.voice_at.get_or_insert(now);
    }

    /// One level sample of the baby's microphone (about 10 Hz) with the latest level of the
    /// incoming talk, if one was reported.
    pub fn sample(&mut self, now: u64, rms: f64, talk_level: Option<f64>) {
        if self.result.is_some() {
            return;
        }
        let level = db(rms);
        let peak = |slot: &mut Option<f64>| *slot = Some(slot.map_or(level, |p| p.max(level)));
        match self.voice_at {
            None => {
                if self.chime {
                    peak(&mut self.chime_peak_db);
                }
            }
            Some(at) => {
                let window = self.window_ms();
                // A sample after the window belongs to nobody; `poll` decides.
                if now.saturating_sub(at) <= window
                    && talk_level.is_some_and(|l| l.is_finite() && l > TALK_VOICE_FLOOR)
                {
                    peak(&mut self.voice_peak_db);
                }
            }
        }
    }

    /// How long the voice is judged: shorter when no chime preceded it.
    fn window_ms(&self) -> u64 {
        if self.chime {
            TALK_CHECK_VOICE_MS
        } else {
            TALK_CHECK_NO_CHIME_MS
        }
    }

    /// The result once the window is over; `None` before. Decides at most once.
    pub fn poll(&mut self, now: u64) -> Option<PlaybackResult> {
        if self.result.is_none()
            && let Some(at) = self.voice_at
        {
            let window = self.window_ms();
            if now.saturating_sub(at) >= window {
                self.result = Some(self.decide());
            }
        }
        self.result
    }

    /// The talk ended: decides with what was seen so far (once).
    pub fn finish(&mut self) -> PlaybackResult {
        let decided = self.result.unwrap_or_else(|| self.decide());
        self.result = Some(decided);
        decided
    }

    fn decide(&self) -> PlaybackResult {
        let Some(baseline) = self.baseline_db else {
            return PlaybackResult::Unknown;
        };
        let peak = self
            .chime_peak_db
            .into_iter()
            .chain(self.voice_peak_db)
            .reduce(f64::max);
        match peak {
            // A parent who said nothing (no chime either) is not judged.
            None => PlaybackResult::Unknown,
            Some(p) if p - baseline >= TALK_HEARD_MIN_DB => PlaybackResult::Heard,
            Some(_) => PlaybackResult::Unconfirmed,
        }
    }
}
