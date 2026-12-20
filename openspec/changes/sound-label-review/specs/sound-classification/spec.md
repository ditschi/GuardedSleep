# Spec Delta

## ADDED Requirements

### Requirement: Report entry label

Once the developer has labelled a snippet, its report entry SHALL hold two more fields next to those of "Report entry fields": the label (child, notChild or unsure) and the time of the label. The entry's file name and retention date SHALL NOT change, and the entry stays sealed.

#### Scenario: Entry holds a label after review

- **WHEN** the developer labels a snippet Unsure at 03:41
- **THEN** its entry holds the label unsure and the time 03:41 in addition to the allowed fields, and its name and retention date are unchanged

### Requirement: Review queue and labels

The dev build SHALL offer a review screen, reachable only from the developer settings, on which the developer labels one stored snippet at a time Child, Not child or Unsure. The queue SHALL hold entries with a snippet and no label: unclear ones first (a noise event was sent and the highest group score is not baby/child), newest first, then every 5th clear entry (counted oldest first over all clear entries) as a control sample. Unsure SHALL be stored apart from Child.

#### Scenario: Review queue puts unclear snippets first

- **WHEN** four unlabelled entries with snippets exist: A (alert sent, top group music/TV, 03:00), B (alert sent, top group baby/child, 03:10), C (no alert, top group adult speech, 03:20), D (alert sent, top group door/knock, 03:30)
- **THEN** the queue is D, then A

#### Scenario: Every fifth clear snippet is a control sample

- **WHEN** ten clear entries with snippets exist and none is labelled
- **THEN** the queue holds the 5th and the 10th, oldest first counted, after any unclear entries

#### Scenario: Labelled entries stay ciphertext

- **WHEN** an entry has been labelled and the developer copies the app's files
- **THEN** the words label, unsure and startMs are not in the file

#### Scenario: Interrupted relabel keeps the old entry (failure)

- **WHEN** a relabel stops after its sealed tmp file was written and before the rename
- **THEN** the old entry is intact and the next sweep deletes the tmp file

### Requirement: Labels follow the entry's retention

Labels SHALL expire with their entry 30 days after it was stored and SHALL be deleted by "Delete collected data".

#### Scenario: A label survives the retention sweep

- **WHEN** an entry is labelled and a sweep runs one second before its 30 days
- **THEN** the entry keeps its label, and at 30 days entry and label are deleted

#### Scenario: Labels are deleted with the collected data

- **WHEN** the developer taps "Delete collected data"
- **THEN** labelled entries are deleted with all others

### Requirement: Review statistics

The review screen SHALL show these lines and no others: (a) labelled n of N snippets; (b) of the entries labelled Child (Unsure counted as Child, shown separately), how many the cutoff would have scored not child, first, with n and "Recorded loud periods only"; (c) of the alerted entries labelled Not child, how many it would have held back; (d) while no label exists: "Classifier says not child for k of N alerts. Not checked against what you heard. Includes real cries it may have missed." A percentage SHALL appear only for a line with n of 30 or more.

#### Scenario: Unsure is stored apart and counted as Child

- **WHEN** 4 entries are labelled Child, 1 Unsure and 1 Not child (alert sent), and the cutoff scores 1 of the Child-or-Unsure entries not child
- **THEN** line (b) reads "1 of 5" with "1 Unsure counted as Child" and line (c) reads "0 of 1", and the stored labels are child, unsure and notChild

#### Scenario: Fewer than 30 labels show counts only (failure)

- **WHEN** 29 entries are labelled Child and 2 would be scored not child
- **THEN** line (b) shows the counts and no percentage, and with 30 labelled Child it adds the percentage

#### Scenario: Stats show missed children first

- **WHEN** labels exist
- **THEN** line (b) comes before line (c) and carries n and the note "Recorded loud periods only"

#### Scenario: Stats without labels carry the no-truth caption

- **WHEN** no entry is labelled and 5 of 12 alerts are scored not child
- **THEN** the screen shows "Classifier says not child for 5 of 12 alerts. Not checked against what you heard. Includes real cries it may have missed." and no other count of held-back alerts

### Requirement: Review states its limit

The review screen SHALL say that its numbers can show the classifier is not good enough and cannot approve its use for alerts.

#### Scenario: Review screen states its limit

- **WHEN** the review screen is shown
- **THEN** it says the numbers can show the classifier is not good enough and cannot approve its use for alerts

### Requirement: Review playback is manual and blocked while monitoring

Playback SHALL start only on a tap, play one snippet at normal speed from memory with no temp file, and stop when the screen is left. The debug implementation SHALL refuse to play while monitoring runs or "Classify noise" is on, whatever the screen does.

#### Scenario: Playback is refused while monitoring (failure)

- **WHEN** monitoring runs on the baby device and the developer taps "Play" or the play call is made
- **THEN** no player is created and no sound plays

#### Scenario: Playback is refused while Classify is on (failure)

- **WHEN** "Classify noise" is on and monitoring is stopped
- **THEN** play is refused and the screen says why

#### Scenario: Playback starts only on a tap and writes no file

- **WHEN** the developer opens the review screen with monitoring stopped and Classify off
- **THEN** nothing plays; after a tap on "Play" the snippet plays once at normal speed from memory and no file is written

#### Scenario: Leaving the review stops playback

- **WHEN** a snippet is playing and the developer leaves the review screen
- **THEN** playback stops and the player is released

### Requirement: Review is private and debug only

The review screen SHALL block screenshots and have no share or send control. The review SHALL change no alert, SHALL use no network API and SHALL exist in no release build.

#### Scenario: Review screen blocks screenshots

- **WHEN** the review screen is shown
- **THEN** the window carries the secure flag and the screen has no share or send control

#### Scenario: Release build has no review screen

- **WHEN** the alpha or release build opens its settings
- **THEN** no review control, review screen, player class or label code exists

#### Scenario: Review sends nothing over the network

- **WHEN** the review files are scanned
- **THEN** none uses a network API
