# Example map

Examples decided by a three-role panel (Product Owner, Technical Architect, Critical Reviewer) under the owner's mandate of 2026-12-21; owner review pending. Every example is `confirmed (panel, owner review pending)`. Sources: `sound-panel-po.md`, `sound-panel-arch.md`, `sound-panel-critic.md`, `sound-consensus-proposal.md` (scratchpad of the session) and the spike results (`openspec/changes/archive/2026-12-07-spike-sound-classification/results/results.md`: the shipping model is YAMNet zero-shot with the validation cutoff 4.70e-4 on the `baby_child` group score).

## Terms

| Term               | Meaning                                                                                               |
| ------------------ | ----------------------------------------------------------------------------------------------------- |
| unclear            | An entry with a snippet whose noise event was sent and whose highest group score is not `baby_child`. |
| clear              | Any other entry with a snippet.                                                                       |
| control            | Every 5th clear entry (counted oldest first over all clear entries, labelled or not).                 |
| scored "not child" | The entry's `baby_child` group score is below the cutoff 4.7e-4.                                      |
| label              | Child, Not child or Unsure, set by the developer after listening.                                     |

## Rule: The review queue shows unclear snippets first, plus control samples

### Examples

- confirmed (panel, owner review pending): Four unlabelled entries with snippets: A (alert sent, top group music_tv, 03:00), B (alert sent, top group baby_child, 03:10), C (no alert, top group adult_speech, 03:20), D (alert sent, top group door_knock, 03:30). The queue is D, A: unclear first, newest first. B and C are clear and are not shown.
- confirmed (panel, owner review pending): Ten clear entries c1..c10 (oldest first). The queue holds c5 and c10 as control samples, after any unclear ones.
- confirmed (panel, owner review pending): An entry without a snippet never appears in the queue.
- confirmed (panel, owner review pending): A labelled entry leaves the queue; the control positions do not move because labelled entries still count.

### Questions

- [x] Why a control sample? Without clear cases the classifier's misses cannot be seen at all. Panel decision: every 5th, not 10 %, so the rule needs no randomness and is testable.

### Seam

Pure function over stored entries (JVM unit test, `platform`, debug). Does not catch: how the row looks (Compose test).

## Rule: A label is stored distinct in the sealed entry and ends with the entry

### Examples

- confirmed (panel, owner review pending): The developer labels an entry Unsure at 03:41. The entry then holds `label` = `unsure` and `labelledAtMs` = 03:41; its file name and the retention date do not change.
- confirmed (panel, owner review pending): A labelled entry is still ciphertext on disk: the words `label`, `unsure` and `startMs` are not in the file.
- confirmed (panel, owner review pending): A labelled entry survives a sweep one second before its 30 days and is deleted with its label at 30 days.
- confirmed (panel, owner review pending): "Delete collected data" removes labelled entries as well; the export README gains one line that labels are not ground truth.
- confirmed (panel, owner review pending, failure): A relabel is cut off after the tmp file was written but before the rename. The old entry is intact, the leftover tmp file is deleted by the next sweep.
- confirmed (panel, owner review pending): Labelling an entry that was deleted meanwhile changes nothing and reports failure.

### Questions

- [x] Atomic write? Panel decision: sealed tmp file in the store folder, then rename; never a plain temp file.

### Seam

`DevSoundStore` JVM tests with the real sealed file layout.

## Rule: Playback is manual, in memory, and impossible while monitoring or classifying

### Examples

- confirmed (panel, owner review pending): The developer opens the review screen and taps "Play". The snippet plays once at normal speed from memory; no file is written and nothing starts by itself.
- confirmed (panel, owner review pending, failure): Monitoring runs on the baby device. A tap on "Play" does nothing in the screen, and a call to play in the debug implementation is refused too; the player is never created.
- confirmed (panel, owner review pending, failure): "Classify noise" is on and monitoring is stopped. Play is refused the same way, and the screen says why.
- confirmed (panel, owner review pending): Leaving the review screen stops a running playback and releases the player.
- confirmed (panel, owner review pending): The review screen sets `FLAG_SECURE`; no share or send control exists on it.

### Questions

- [x] Why hard-block in the implementation, not the UI only? The speaker would trip the real gate, add a polluted period to the data and could wake the child (Critical Reviewer, IMPORTANT-1).

### Seam

`DevSound` with a fake `PcmPlayer` (JVM); screen test with a fake `DevSettings`.

## Rule: Stats show the dangerous direction first and never a percentage below 30

### Examples

- confirmed (panel, owner review pending): No label yet, 12 entries with an alert, the classifier scores 5 of them not child. The screen says "Classifier says not child for 5 of 12 alerts. Not checked against what you heard. Includes real cries it may have missed." and no other number.
- confirmed (panel, owner review pending): 6 labels: 4 Child, 1 Unsure, 1 Not child (alert sent). Of the 5 Child-or-Unsure entries the cutoff would have scored 1 as not child. The first line reads "1 of 5 labelled Child would be scored not child (1 Unsure counted as Child). Recorded loud periods only." The second line reads "0 of 1 alerted Not child would be held back." No percentage anywhere.
- confirmed (panel, owner review pending): 30 entries labelled Child, 2 scored not child: the first line adds "(7 %)". With 29 labels it does not.
- confirmed (panel, owner review pending): "Labelled n of N snippets" is always shown.
- confirmed (panel, owner review pending): The screen carries a fixed note: "These numbers can show the classifier is not good enough. They cannot approve using it for alerts."

### Questions

- [x] Percentage threshold n = 30? Panel decision (Critical Reviewer): with 30 samples the upper bound on a miss rate is still about 10 %, so a percentage is shown only from 30 on and always with n.

### Seam

Pure function (JVM) and a Compose test of the screen with a fake state.

## Rule: The review exists in debug builds only and sends nothing

### Examples

- confirmed (panel, owner review pending): A release APK holds no `AudioTrack` player class of the review, no review screen and no label code; the release assertion fails if one appears.
- confirmed (panel, owner review pending, failure): A source line in the new files that uses a network API fails the grep test.
- confirmed (panel, owner review pending): The review does not change the Rust core, the gate or any alert.

### Seam

Release check script and JVM source-grep test; release Compose test (no section, no review).
