# Design

## Context

`spike-sound-classification` (archived 2026-12-07) built the collector: sealed `.rep` entries and `.snd` snippets in `DevSoundStore`, write-once, 30 days, 1 GB cap; the developer settings (`DevSettingsSection`, debug only; the release source set holds a stub); `DevSettings` in `ui-contract`. The entry has no label and the spec's field list is closed, so labels need a delta. Evaluation and panel notes: `sound-classification-evaluation.md`, `sound-panel-{po,arch,critic}.md` (session scratchpad; the decisions are restated here).

## Goals / Non-Goals

**Goals:** let the owner listen to unclear snippets on the baby phone, label them, and see honest counts; cost one small debug-only screen.

**Non-Goals:** approving any alert use of the classifier; per-frame policies; parent reaction; anything in the core, wire, gate or release builds.

## Decisions

### D1 Where the labels live

- **A. Inside the sealed entry** (`label`, `labelledAtMs`), rewritten via a sealed tmp file and a rename. Pros: same retention, same deletion, same export line, no second store. Cons: the entry is no longer write-once.
- **B. A second sealed label file per entry.** Pros: entries stay write-once. Cons: two files to keep in step for retention, cap and deletion; orphan handling.
- **C. A label index file.** Pros: one write. Cons: single point of loss, rewrites grow with the data.

Recommendation: A. The rename is atomic and the file name (the retention key) never changes.

### D2 Playback

- **A. `AudioTrack(MODE_STATIC)` from memory behind a `PcmPlayer` interface** (debug implementation; a fake in JVM tests). A 30 s snippet is about 1.9 MB. Pros: no temp file, no share path. Cons: a little platform code.
- **B. `MediaPlayer` from a decrypted temp file.** Pros: less code. Cons: plaintext audio on disk; rejected by the Critical Reviewer's guardrail 2.

Recommendation: A. The debug implementation owns the block: `play` returns a refusal while monitoring runs or "Classify noise" is on (the platform hook now reports monitoring stop as well as start).

### D3 Queue and stats

Pure functions over small records (`ReviewQueue.kt`): the queue is unclear first (newest first), then the control samples (every 5th clear entry, counted oldest first over all clear entries so labelling never moves them). The stats come from labelled entries only, plus one caption-bound line before any label exists. The cutoff is the spike's validation cutoff for the shipping model (YAMNet zero-shot, `baby_child` score 4.7e-4); an entry is "scored not child" below it. Unsure counts as Child in the lines and is shown separately.

- **Recommendation:** keep exactly the lines of the proposal; the first (misses of Child) is shown first, always with n and the note "Recorded loud periods only"; the percentage appears from n = 30.

### D4 Reach and screen

A "Review snippets" button in the developer settings opens the screen in place (no new route, nothing in the monitoring screen). The screen sets `FLAG_SECURE`, has no share control and shows "Plays the room audio on this phone." Copy lives in `locales/en.json` under `native.dev.*` like the existing dev strings; the debug source set is not scanned by the literal lint and the dev keys are English only.

### D5 Contract

`DevSettings` gains `review: StateFlow<ReviewState>`, `reviewOpen()`, `reviewClose()`, `play(base)`, `stopPlayback()` and `label(base, label)`. The data classes (`ReviewState`, `ReviewItem`, `ReviewStats`, `ReviewLabel`) live in `ui-contract` main; only the debug source set implements them, so release has no implementation, player or screen.

## Risks / Trade-offs

- A small cry sample (few real cries a week) leaves the stats at counts only for a long time; the export plus PC analysis stays the evidence route.
- Selection bias: only loud periods the gate already judged loud are recorded; quiet cries are absent. Stated on the screen and in the spec.
- One labeller, one child, one microphone: evidence can find misses, never validate an alert use.
- Playback on the baby phone in the child's room: manual, behind settings, blocked while monitoring.

## Discarded alternatives

- **Stats only, no listening** (option B of the evaluation): shows "would have held back" with no truth and invites a wrong conclusion. Kept only as the one captioned line before labels exist.
- **Parent-reaction correlation:** needs a core and protocol change (§5.1, §7.4); out of scope.
- **Analysis off the phone only** (export and PC): stays the evidence route for per-frame work, but cannot give the owner the on-phone look he asked for.
- **Stop (do nothing):** the collection runs anyway; the cost of this change is small and the screen answers "is the classifier worth more work".
- **Random 10 % control sample:** replaced by every 5th clear entry, which is testable without randomness.
- **2x playback speed, share intent, longer export windows:** not needed for a first look; each widens the data's reach.

## Review answers

The Critical Reviewer's guardrails (panel, 2026-12-21) are scenarios of the delta spec: debug only; playback blocked while monitoring or classifying (with a test); in-memory player, no temp file, no share, `FLAG_SECURE`; no network; labels sealed, same retention and deletion; Unsure stored distinct; every recall line shows n and the loud-periods note; the limit statement is in the proposal and on the screen.

## Open Questions

- Owner review of the button wording (decided: "Child", "Not child", "Unsure") and of the control rate (every 5th).
