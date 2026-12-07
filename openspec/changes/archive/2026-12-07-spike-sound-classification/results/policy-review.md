# Policy review: alert for child or doubt (2026-12-05)

Owner direction: alert when a child sound is detected or the classifier is unsure; hold back only when the noise is probably TV, adults, music or a door; keep re-checking during held-back noise so a child who starts later still alerts on time. Three role reviews (audio ML, safety and critical review, product and battery) of the planner's draft policy; the measurements are in [`policy.md`](policy.md) (task 12.1). Nothing here is decided; it feeds the later product change.

## Key findings

- **Mean over a period is the wrong aggregate** (today's dev app and the D38 evaluation): a 5 s cry in 30 s of TV lowers the mean about sixfold. Policies must work per frame (max, top-k, share in a sliding window, or an evidence accumulator).
- **Never let the non-child score veto the child score.** AudioSet is multi-label; a cry under loud TV has high child and high non-child scores. Hold back on low child evidence only; non-child evidence may support a hold-back, never cancel an alert. A whimper under loud TV is the hardest case (CRITICAL).
- **Recall is defined per period**, not per frame: the policy alerts at some point within a latency bound after the child starts. Frame errors are correlated (50 % overlap, and a cry the model misreads is misread for its whole length), so frame-level arguments overstate safety.
- **Thresholds are device- and mic-path specific** (uncalibrated sigmoids; AGC, reverb, resampling). Public clips give an upper bound on recall only.
- **Child class set:** `Screaming` sits in the adult group in `groups.rs` but FSD50K labels it child; add `Screaming` and `Children shouting` to the child detector. Laughter, playing and singing are cheap doubt but cost hold-back; candidates for a share-only tier.
- **TV with a baby on screen** cannot be told apart acoustically; it alerts (safe direction). Accept and measure.

## Safety invariants for any product policy

1. No positive, fresh "not child" verdict means alert (fail-safe default).
2. The classifier adds no latency beyond the configured hold time; its verdict is due when the gate would alert.
3. Hold-back is always temporary: an absolute cap (60 s recommended) after which the alert fires; the cap restarts only after quiet.
4. Re-check every frame during hold-back; one doubtful frame alerts at once; leaving hold-back is cheap, entering it expensive.
5. Never downgrade a running alert; never hold back while the parent listens, in a test alert, or on link recovery with ongoing noise.
6. A level rise (for example 6-10 dB over the held-back baseline) alerts regardless of class.
7. Watchdog: stale or slow scores (thermal throttling, dropped worker jobs, model error, battery under 15 %) mean alert.
8. State is kept across gate fragments within the 2 min continuation window; a restart mid-period means alert.
9. Parameters are clamped in the core; scores are bound to samples the core saw; a test feeds an "always confident non-child" stream that must still alert at the cap.
10. Held-back periods are visible to the parent (history line, optional mild note after the cap); a kill switch restores today's behaviour; the setting is opt-in.

## Battery (estimates; phone bench, task 9.1, still open)

The classifier runs only while the gate is loud. Estimated 34-68 ms per frame on a phone with tract (no NPU): one score per 0.48 s costs about 7-14 % of one big core while loud (+12-23 % over a baby unit's baseline drain), one per 0.96 s about half that. A quiet night costs nearly nothing; a 3 h party about 0.5-2.5 % battery, with thermal throttling as the real risk (covered by invariant 7). Scoring once after the period is the same work, only later, and cannot meet invariant 2.

## Acceptance before product use

- Lab (necessary, not sufficient): period recall ≥ 99.5 % with a Clopper-Pearson lower bound ≥ 99 % on independent child recordings (rule of three: zero misses in ≥ 600), evaluated on late-onset mixtures at SNR -10 to +10 dB; per source, not pooled silently.
- Device: shadow mode first; real nights on several phones with owner-labelled cries; a scripted playback session (a recorded cry played in the nursery over TV at several volumes) is the only way to measure real-room recall at a known SNR.
- First product step to consider: label-only (no suppression) has zero missed-alarm risk, but conflicts with the 2026-12-04 wording rule (the app names no cause); owner decision later.

## Consequences for the dev-build collection

- **Long periods are cut:** the collector stops at 30 s and resumes only after the gate turned quiet once (`collector.rs`), so a child who wakes after 30 s of TV is never collected. Fix candidates: consecutive 30 s segments with a segment index (a new report field) or a longer cap; owner decision.
- With audio kept, per-frame series, onsets and policy replays can be recomputed on the host from the snippets; no per-frame field is needed on the device for now.
- D47 (clean resampling) before snippets become a labelled dataset.
- A party night can fill most of the 1 GB; export after such nights.
- Labelling stays on the host (`labels.jsonl` keyed by snippet file name: child, no child, mixed with onset, unsure).
