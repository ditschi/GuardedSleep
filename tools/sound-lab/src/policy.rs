//! The classifier policies of `sound-lab policy run`: pure functions of one period's per-frame
//! series. Every policy ends in the same fail-safe frame: no confident hold-back verdict by the
//! decision deadline (the 5 s gate hold) is an alert, and a policy that holds back keeps checking
//! every frame, so a child starting late in held-back noise still alerts.

use crate::policy_prep::SLOTS;

/// Seconds of the gate hold: the latest moment a verdict may arrive before the alert goes out.
pub const DEADLINE: f64 = 5.0;
const HOP_S: f64 = 0.48;
const FRAME_S: f64 = 0.96;
/// Frames of the 10 s window of the share path and the loudness reference.
const TEN_S: usize = 21;

/// Which classes count as child.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Variant {
    /// The groups of today's dev app: cry, sobbing, whimper, babbling, child speech, shouting,
    /// laughter, playing, singing.
    Current,
    /// Current plus "Screaming".
    Screaming,
    /// Screaming set, but laughter, playing and singing count only in the share path.
    TwoTier,
}

pub const VARIANTS: [Variant; 3] = [Variant::Current, Variant::Screaming, Variant::TwoTier];

impl Variant {
    pub fn name(self) -> &'static str {
        match self {
            Variant::Current => "current",
            Variant::Screaming => "+screaming",
            Variant::TwoTier => "two-tier",
        }
    }
}

/// One period as the policies see it.
pub struct Series {
    /// Child score of the main paths, per frame.
    pub main: Vec<f32>,
    /// Child score of the share path (equals `main` except in the two-tier variant).
    pub share: Vec<f32>,
    /// Best non-child group score.
    pub non: Vec<f32>,
    /// Frame level in dB.
    pub db: Vec<f32>,
    pub secs: f64,
}

impl Series {
    pub fn new(frames: &[[f32; SLOTS]], v: Variant, secs: f64) -> Self {
        let pick = |f: &[f32; SLOTS], soft: bool, scream: bool| {
            let mut m = f[0];
            if soft {
                m = m.max(f[1]);
            }
            if scream {
                m = m.max(f[2]);
            }
            m
        };
        let (main_soft, scream) = match v {
            Variant::Current => (true, false),
            Variant::Screaming => (true, true),
            Variant::TwoTier => (false, true),
        };
        Self {
            main: frames.iter().map(|f| pick(f, main_soft, scream)).collect(),
            share: frames.iter().map(|f| pick(f, true, scream)).collect(),
            non: frames
                .iter()
                .map(|f| f[3..7].iter().copied().fold(0.0, f32::max))
                .collect(),
            db: frames
                .iter()
                .map(|f| 20.0 * (f[7] + 1e-6).log10())
                .collect(),
            secs,
        }
    }

    /// End of frame `f` in seconds, never past the period.
    fn at(&self, f: usize) -> f64 {
        (FRAME_S + HOP_S * f as f64).min(self.secs)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Via {
    Trigger,
    Deadline,
}

#[derive(Clone, Copy, Debug)]
pub struct Outcome {
    /// First alert: time in seconds from the period start, and why.
    pub alert: Option<(f64, Via)>,
    /// When the policy reached its hold-back verdict (trigger-only policies: at the deadline).
    pub hold: Option<f64>,
}

#[derive(Clone, Copy, Debug)]
pub struct Draft {
    pub hi: f32,
    pub lo: f32,
    pub p: f32,
    pub k: usize,
    pub non: Option<f32>,
}

#[derive(Clone, Copy, Debug)]
pub enum Params {
    /// P0, today: mean over the whole period, judged once at its end.
    MeanEnd { t: f32 },
    /// P0 judged every frame on the mean so far.
    MeanRun { t: f32 },
    /// P1: max with latch.
    Max { t: f32 },
    /// P2: the draft of the planner.
    Draft(Draft),
    /// P3: leaky evidence accumulator.
    Leaky { tref: f32, leak: f32, e: f32 },
    /// P4: mean of the `k` best frames in the last `w` s.
    TopK { t: f32, k: usize, w: f64 },
    /// P5: P4 plus an alert on a loudness rise of `d` dB against the previous 10 s.
    Reset { t: f32, k: usize, w: f64, d: f32 },
}

fn first_at(vals: impl Iterator<Item = f32>, t: f32) -> Option<usize> {
    vals.enumerate().find(|(_, v)| *v >= t).map(|(i, _)| i)
}

fn trigger_only(s: &Series, first: Option<usize>, end_only: bool) -> Outcome {
    let alert = first.map(|f| (if end_only { s.secs } else { s.at(f) }, Via::Trigger));
    Outcome {
        alert,
        hold: Some(DEADLINE),
    }
}

fn median3(x: &[f32]) -> Vec<f32> {
    (0..x.len())
        .map(|i| {
            let mut w = [x[i.saturating_sub(2)], x[i.saturating_sub(1)], x[i]];
            w.sort_by(f32::total_cmp);
            w[1]
        })
        .collect()
}

fn topk_mean(x: &[f32], k: usize, w: f64) -> Vec<f32> {
    let wf = (w / HOP_S).round() as usize;
    (0..x.len())
        .map(|i| {
            let mut win: Vec<f32> = x[(i + 1).saturating_sub(wf)..=i].to_vec();
            win.sort_by(|a, b| b.total_cmp(a));
            win.iter().take(k).sum::<f32>() / k as f32
        })
        .collect()
}

fn leaky(x: &[f32], tref: f32, leak: f32) -> Vec<f32> {
    let mut e = 0.0f32;
    x.iter()
        .map(|c| {
            e = (leak * e + (c - tref) / tref).max(0.0);
            e
        })
        .collect()
}

/// Time of the first frame at least `d` dB above the level of the 10 s before it (needs 5 frames).
fn rise(s: &Series, d: f32) -> Option<usize> {
    (7..s.db.len()).find(|&f| {
        let prev = &s.db[f.saturating_sub(TEN_S + 1)..=f - 2];
        let power = prev.iter().map(|db| 10f32.powf(db / 10.0)).sum::<f32>() / prev.len() as f32;
        s.db[f] - 10.0 * power.log10() >= d
    })
}

fn draft(s: &Series, d: Draft) -> Outcome {
    let (hi, share) = (median3(&s.main), median3(&s.share));
    let (mut hold, mut run, mut count, mut trig) = (None, 0usize, 0usize, None);
    for f in 0..hi.len() {
        let child_ish = share[f] >= d.lo;
        count += usize::from(child_ish);
        if f >= TEN_S {
            count -= usize::from(share[f - TEN_S] >= d.lo);
        }
        if hi[f] >= d.hi || count as f32 / TEN_S as f32 >= d.p {
            trig = Some(s.at(f));
            break;
        }
        let sure = !child_ish && d.non.is_none_or(|n| s.non[f] >= n);
        run = if sure { run + 1 } else { 0 };
        if run >= d.k && hold.is_none() {
            hold = Some(s.at(f));
        }
    }
    let late = hold.is_none_or(|h| h > DEADLINE);
    let deadline = (late && s.secs > DEADLINE).then_some(DEADLINE);
    let alert = match (trig, deadline) {
        (Some(t), Some(d)) if t > d => Some((d, Via::Deadline)),
        (Some(t), _) => Some((t, Via::Trigger)),
        (None, d) => d.map(|d| (d, Via::Deadline)),
    };
    Outcome { alert, hold }
}

pub fn run(p: Params, s: &Series) -> Outcome {
    match p {
        Params::MeanEnd { t } => {
            let m = s.main.iter().sum::<f32>() / s.main.len().max(1) as f32;
            trigger_only(s, (m >= t).then_some(0), true)
        }
        Params::MeanRun { t } => {
            let mut sum = 0.0;
            let run = s.main.iter().enumerate().map(|(i, c)| {
                sum += c;
                sum / (i + 1) as f32
            });
            trigger_only(s, first_at(run, t), false)
        }
        Params::Max { t } => trigger_only(s, first_at(s.main.iter().copied(), t), false),
        Params::Draft(d) => draft(s, d),
        Params::Leaky { tref, leak, e } => trigger_only(
            s,
            first_at(leaky(&s.main, tref, leak).into_iter(), e),
            false,
        ),
        Params::TopK { t, k, w } => {
            trigger_only(s, first_at(topk_mean(&s.main, k, w).into_iter(), t), false)
        }
        Params::Reset { t, k, w, d } => {
            let a = first_at(topk_mean(&s.main, k, w).into_iter(), t);
            let b = rise(s, d);
            trigger_only(s, [a, b].into_iter().flatten().min(), false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn series(main: &[f32], non: f32) -> Series {
        Series {
            main: main.to_vec(),
            share: main.to_vec(),
            non: vec![non; main.len()],
            db: vec![-20.0; main.len()],
            secs: 40.0,
        }
    }

    fn quiet_then_child(n: usize, at: usize) -> Series {
        let mut m = vec![0.0f32; n];
        m[at..].fill(0.9);
        series(&m, 0.9)
    }

    #[test]
    fn max_alerts_at_the_first_frame_over_the_threshold() {
        let s = quiet_then_child(80, 30);
        let o = run(Params::Max { t: 0.5 }, &s);
        assert_eq!(o.alert, Some((FRAME_S + HOP_S * 30.0, Via::Trigger)));
        assert!(run(Params::Max { t: 0.95 }, &s).alert.is_none());
    }

    #[test]
    fn the_draft_holds_back_and_still_rechecks() {
        let d = Draft {
            hi: 0.5,
            lo: 0.1,
            p: 0.1,
            k: 3,
            non: Some(0.3),
        };
        let o = run(Params::Draft(d), &quiet_then_child(80, 40));
        assert!(o.hold.is_some_and(|h| h <= DEADLINE));
        let (t, via) = o.alert.expect("the late child alerts");
        assert!(t > 19.0 && via == Via::Trigger);
        let quiet = run(Params::Draft(d), &series(&[0.0; 80], 0.9));
        assert!(quiet.alert.is_none() && quiet.hold.is_some());
    }

    #[test]
    fn no_verdict_by_the_deadline_alerts_at_the_deadline() {
        // The non-child score never reaches T_non, so the hold-back is never confident.
        let d = Draft {
            hi: 0.5,
            lo: 0.1,
            p: 0.1,
            k: 3,
            non: Some(0.3),
        };
        let o = run(Params::Draft(d), &series(&[0.0; 80], 0.1));
        assert_eq!(o.alert, Some((DEADLINE, Via::Deadline)));
    }

    #[test]
    fn one_early_frame_is_not_enough_for_the_share_path() {
        // A single child-ish frame is 1/21 of the 10 s window, below p = 10 %.
        let mut m = vec![0.0f32; 80];
        m[10] = 0.2;
        let d = Draft {
            hi: 0.9,
            lo: 0.1,
            p: 0.1,
            k: 3,
            non: None,
        };
        // median3 removes the lone frame as well.
        assert!(run(Params::Draft(d), &series(&m, 0.0)).alert.is_none());
    }

    #[test]
    fn mean_end_judges_once_at_the_end() {
        let s = quiet_then_child(80, 70);
        let o = run(Params::MeanEnd { t: 0.05 }, &s);
        assert_eq!(o.alert, Some((40.0, Via::Trigger)));
        assert!(run(Params::MeanEnd { t: 0.5 }, &s).alert.is_none());
    }

    #[test]
    fn topk_needs_k_frames_inside_the_window() {
        let s = quiet_then_child(80, 20);
        let one = run(
            Params::TopK {
                t: 0.8,
                k: 1,
                w: 5.0,
            },
            &s,
        );
        let three = run(
            Params::TopK {
                t: 0.8,
                k: 3,
                w: 5.0,
            },
            &s,
        );
        let (t1, t3) = (one.alert.unwrap().0, three.alert.unwrap().0);
        assert!((t3 - t1 - 2.0 * HOP_S).abs() < 1e-9);
    }

    #[test]
    fn leaky_forgets_and_a_loud_rise_resets() {
        let mut m = vec![0.0f32; 80];
        m[10] = 0.02;
        assert!(
            run(
                Params::Leaky {
                    tref: 0.01,
                    leak: 0.5,
                    e: 3.0
                },
                &series(&m, 0.0)
            )
            .alert
            .is_none(),
            "one frame decays away"
        );
        let mut s = series(&[0.0; 80], 0.0);
        for v in &mut s.db[30..] {
            *v = -5.0;
        }
        let o = run(
            Params::Reset {
                t: 0.9,
                k: 1,
                w: 5.0,
                d: 10.0,
            },
            &s,
        );
        assert_eq!(o.alert.map(|a| a.0), Some(FRAME_S + HOP_S * 30.0));
    }
}
