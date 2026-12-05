## Method

**Question.** The owner wants an alert when the sound is a child or the classifier is unsure, and a hold-back only when it is confidently not a child. A child who starts crying late inside TV or adult noise must still alert, so a held-back period is checked again on every frame.

**Frames.** YAMNet scores one 0.96 s frame every 0.48 s; a frame is decided at its end. Per frame the cache keeps the best score of the core child classes (cry, sobbing, whimper, babbling, child speech, children shouting), of the soft child classes (baby laughter, children playing, child singing), of "Screaming", of each non-child group (adult speech without "Screaming", music/TV, door/knock, other) and the frame RMS.

**Periods** (signal domain, seeded, rebuilt identically by `sound-lab policy prep`; every clip of a period comes from one split):

- Non-child background: random non-child clips of the split (all four groups, or only adult speech and music/TV for the `tv` kind), each scaled to RMS 0.1, glued with 50 ms crossfades to 40 s.
- Onset period: one child clip scaled to the SNR (-10, -5, 0, +5, +10 dB) against the background RMS over the child span and mixed in at 3, 15 or 28 s (one random onset per clip and SNR; the background kind alternates between `tv` and `mix`).
- Pure child period: the child clip looped to 10 s. Pure non-child periods: 40 s of one group or of all four.

**Policies** (every one: no confident hold-back by the 5 s deadline means alert at 5 s; a policy that holds back keeps scoring every frame; the child score `c` is the maximum over the chosen child classes):

- P0: mean of `c` over the whole period, judged once at the period end (today's dev app); P0r: the same mean judged on every frame.
- P1: alert at the first frame with `c >= T`; otherwise held back at the deadline, still re-checked.
- P2 (the draft): alert when `median3(c) >= T_hi`, or when the share of frames with `median3(c) >= T_lo` in the last 10 s is at least `p`. Hold back after `K` consecutive frames below `T_lo`. P2n additionally needs the best non-child score `>= T_non` for those frames. No verdict by 5 s alerts at 5 s ("deadline").
- P3: `e = max(0, leak*e + (c - T_ref)/T_ref)`, alert at `e >= E`.
- P4: mean of the `k` best frames of the last `W` s (missing frames count as 0), alert at `>= T`.
- P5: P4, and an alert when a frame is `D` dB louder than the previous 10 s (frames at least 0.96 s earlier, at least 5 of them).

**Child classes.** `current`: the nine classes of today's groups (children shouting is already one of them). `+screaming`: plus "Screaming". `two-tier`: the `+screaming` set, but laughter, playing and singing count only in the share path of P2 (all other policies read the core classes only).

**What counts as a hit.** A pure child period is a hit when the policy alerts at all. An onset period is a hit when it alerts at or after the child onset. An onset period that already alerted before the child began is left out of the recall (the background alone raised the alarm, so it says nothing about finding a late child) and is counted in "alert before onset"; latency after onset is measured on the remaining periods only. A policy that alerts on almost every background therefore has few testable onset periods: read "n" in each cell.

**Choice of parameters.** Thresholds on a log grid (1e-4 to 0.75, eight per decade) and the other parameters on small grids. On validation the point with period recall >= 99.5 % and the fewest alerts on non-child periods (mean over the five background kinds) wins; without such a point the best recall wins (marked "target missed"). Test periods never influence a choice; the operating curves in `policy.json` (`frontier_test`) show every grid point of the test periods for reference.

**What is not simulated.** The escalation cap (60 or 90 s of continued loudness alerts anyway) cannot fire inside 40 s periods. It only bounds how long a hold-back can last: a held-back period that is still loud after X s alerts, so the hold-back saving of any policy ends at X.

## Limits

- The mixtures are synthetic: sums of clips at a stated SNR, no room, microphone or gate; clips are scaled to the same level, so loudness differences between sources are smaller than in a real room (this favours P5 less than a real room would).
- The labels are clip labels. A "non-child" clip may contain a voice that sounds childlike, and a child clip may contain silence; neither is cleaned.
- Donate-a-Cry clips may be near-duplicates of each other (several clips per infant); the lower bounds treat clips as independent, so they are optimistic. The rule-of-three bound of a clean 0 misses in n clips is about 3/n (704 clips: 0.43 %).
- One random onset per clip and SNR bounds the compute; the per-cell recalls (SNR, onset) rest on about 700 periods each.
- YAMNet zero-shot only, host (x86) scoring; no phone timing and no thermal or dropped-work behaviour, so the fail-safe path (alert as today) is untested here.
- Parameters were chosen on 76 validation child clips: with a 99.5 % target on about 456 periods only two misses are tolerated, so the choice is noisy and the test numbers are the honest ones.
