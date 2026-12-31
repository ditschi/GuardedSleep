# sound-classification Specification

## Purpose

Lets a developer collect noise reports and audio snippets on a dev-build baby device and score them with an on-device audio classifier, to measure whether a classifier could cut false noise alerts, without ever changing an alert or letting data leave the device by itself.

## Requirements

### Requirement: Developer switches off by default

The dev build SHALL show a developer settings section with two switches, "Classify noise (report only)" and "Keep audio snippets", both off on a fresh install. Both switches SHALL keep their state across app restarts. Nothing SHALL be collected while "Classify noise" is off.

#### Scenario: Fresh install collects nothing

- **WHEN** a fresh dev install pairs and monitors, and the noise gate turns loud three times in one night
- **THEN** the next morning the store holds 0 report entries and 0 snippets

#### Scenario: Classify only stores a report entry

- **WHEN** the developer turns on "Classify noise (report only)" on the baby device and the noise gate has one loud period
- **THEN** the store gains 1 report entry and 0 snippets

#### Scenario: Classify with audio stores entry and snippet

- **WHEN** "Classify noise" and "Keep audio snippets" are both on and the noise gate has one loud period
- **THEN** the store gains 1 report entry and 1 snippet

#### Scenario: Switches survive a restart

- **WHEN** both switches are on and the app restarts
- **THEN** both switches are still on

### Requirement: Collection reminder in the notification

While either developer switch is on, the dev build's monitoring notification on the baby device SHALL show the extra line "Dev: classifying noise". The line is English only and exists only in the dev build.

#### Scenario: Reminder line while classifying

- **WHEN** "Classify noise" is on and the baby device monitors
- **THEN** the monitoring notification shows the line "Dev: classifying noise"

### Requirement: Collection only for loud periods

A report entry, and with "Keep audio snippets" on a snippet, SHALL be made once per segment of a loud period of the noise gate and never otherwise. A loud period SHALL be cut into consecutive segments of at most 30 s: the first SHALL start 2 s before the start of the noisy stretch that made the gate loud, each further one where the previous one ended, and the last SHALL end when the gate turns quiet. Snippets SHALL be mono 16-bit PCM at 32 kHz.

#### Scenario: Long crying gives consecutive segments

- **WHEN** the hold time is 5 s, the child cries from 02:10:00 to 02:12:30, the gate turns loud at 02:10:05, and audio is kept
- **THEN** six snippets with one report entry each are stored: 02:09:58–02:10:28 with segment index 0, then 30 s segments with indexes 1 to 4, and 02:12:28 until the gate turns quiet with index 5

#### Scenario: Door slam stores nothing

- **WHEN** the hold time is 5 s and a door slams at 23:00:00 for 0.5 s, so the gate stays quiet
- **THEN** no report entry and no snippet are stored

#### Scenario: Hallway talk gives a short snippet

- **WHEN** the hold time is 5 s, adults talk in the hallway from 22:00:00 to 22:00:12, the gate is loud from 22:00:05 to 22:00:14, and audio is kept
- **THEN** one snippet from 21:59:58 to 22:00:14 (16 s) and one report entry are stored

#### Scenario: Two loud periods give two entries

- **WHEN** audio is kept and the gate turns loud at 03:00:05, quiet at 03:00:20 and loud again at 03:00:40
- **THEN** two report entries and two snippets are stored

#### Scenario: Snippet format

- **WHEN** a 30 s snippet is stored
- **THEN** it is mono 16-bit PCM at 32 kHz, about 2 MB

### Requirement: Report entry fields

A report entry SHALL hold only: start time, duration, segment index (0 for the first segment of a loud period), peak level, noise threshold and hold time, whether a noise event was sent to the parent, model id and version, the top 10 classes with scores, the zero-shot group scores (baby/child, adult speech, music/TV, door/knocks, other), the head group scores when a head ships, inference time, memory use, device model, Android version, app version, and the snippet file name when audio is kept.

#### Scenario: Entry holds the allowed fields

- **WHEN** a report entry is written for a loud period with audio kept
- **THEN** its fields are exactly the allowed fields, including the snippet file name

#### Scenario: Noise event sent comes from the core notice

- **WHEN** the core emitted a "noise event sent" notice between the start and the end of a segment
- **THEN** that segment's entry says noise event sent = yes, and otherwise no

#### Scenario: Entry never holds identifying data

- **WHEN** a report entry is written while the baby device is paired and connected over the network
- **THEN** it holds no pairing id, no room id, no device or peer name, no IP address or other network data, no location, and no audio from outside the loud period

### Requirement: Encrypted local store with automatic deletion

Report entries and snippets SHALL stay on the baby device, encrypted with a key held in the Android Keystore. Data SHALL be deleted 30 days after it was stored, and the oldest data first when the store would exceed 1 GB. Turning the switches off SHALL keep the data; "Delete collected data" in the developer settings SHALL delete all of it.

#### Scenario: Data expires after 30 days

- **WHEN** a report entry and a snippet were stored on 1 December
- **THEN** they are deleted on 31 December

#### Scenario: Cap deletes the oldest first

- **WHEN** the store holds 1 GB and a new snippet is stored
- **THEN** the oldest data is deleted first

#### Scenario: Copied files are ciphertext

- **WHEN** the developer copies the app's files with `adb shell run-as`
- **THEN** the snippet and report files are ciphertext and the key is not among them

#### Scenario: Turning off keeps the data

- **WHEN** the developer turns both switches off
- **THEN** stored data stays until its 30 days end

#### Scenario: Delete collected data

- **WHEN** the developer taps "Delete collected data"
- **THEN** all report entries and snippets are deleted

### Requirement: Export by the developer only

"Export" in the developer settings SHALL write the decrypted snippets and one `report.jsonl` to `sound-export/` in the app's external files folder (`Android/data/org.guardedsleep.app.dev/files/sound-export/`), and SHALL delete that folder 24 h later. Report entries and snippets SHALL never leave the device by any other path.

#### Scenario: Export for adb pull

- **WHEN** the developer taps "Export"
- **THEN** `Android/data/org.guardedsleep.app.dev/files/sound-export/` holds the decrypted snippets and one `report.jsonl`

#### Scenario: Export folder expires after 24 h

- **WHEN** 24 h have passed since an export
- **THEN** the export folder is deleted and the encrypted store is unchanged

#### Scenario: Nothing is sent over the network

- **WHEN** collection runs for a week with network access
- **THEN** no request carries report or snippet data

### Requirement: Classifier never changes an alert

While "Classify noise" is on, one model (with its classification head if one ships) SHALL score each loud period on the device. No score SHALL change whether or when the parent shows a noise alert. While "Classify noise" is off, no model SHALL run and no audio SHALL be buffered for the classifier.

#### Scenario: Misclassified cry still alerts on time

- **WHEN** the child cries and the model scores "Music" 0.99 and "Baby cry, infant cry" 0.02
- **THEN** the parent shows the noise alert at the same moment as with both switches off

#### Scenario: Switches off run no model

- **WHEN** both switches are off and the gate has a loud period
- **THEN** no model runs and no audio is buffered for the classifier

#### Scenario: One model ships

- **WHEN** the dev build is built with the sound engine and the model fetched
- **THEN** it contains one model, the winner of the host comparison, and a classification head only if that head beat the zero-shot groups on the host test set

### Requirement: Release builds contain no classifier

Alpha and release builds SHALL contain no classifier, no model file, no sound library, no collection and no developer settings; the release-APK assertion SHALL fail if a model file or `libguardedsleep_sound.so` appears.

#### Scenario: Alpha APK has no model and no sound library

- **WHEN** the alpha APK is built
- **THEN** it contains no model file and no `libguardedsleep_sound.so`, and the release-APK assertion fails if either appears

#### Scenario: Alpha shows no developer settings

- **WHEN** the alpha build opens its settings
- **THEN** no developer settings section is shown

### Requirement: Report entry label

Once the developer has labelled a snippet, its report entry SHALL hold two more fields next to those of "Report entry fields": the label (child, notChild or unsure) and the time of the label. The entry's file name and retention date SHALL NOT change, and the entry stays sealed.

#### Scenario: Entry holds a label after review

- **WHEN** the developer labels a snippet Unsure at 03:41
- **THEN** its entry holds the label unsure and the time 03:41 in addition to the allowed fields, and its name and retention date are unchanged

### Requirement: Review list and labels

The dev build SHALL offer a review screen, reachable only from the developer settings, that lists every entry with a snippet, newest first. Each recording SHALL have its own play and rating controls (Child, Not child, Unsure), and a rating SHALL be changeable while the recording is stored. Unsure SHALL be stored apart from Child.

#### Scenario: Review lists every recording newest first

- **WHEN** three recordings from 03:00, 03:10 and 03:20 are stored, the one from 03:10 is labelled, and a fourth entry has no snippet
- **THEN** the list is 03:20, 03:10, 03:00

#### Scenario: A wrong rating can be corrected

- **WHEN** "Not rated" is picked, the developer rates a recording Child by mistake and then taps Not child on it
- **THEN** the recording is still in place after the first tap, its rating is Not child, and it is listed under "Rated"

#### Scenario: Labelled entries stay ciphertext

- **WHEN** an entry has been labelled and the developer copies the app's files
- **THEN** the words label, unsure and startMs are not in the file

#### Scenario: Interrupted relabel keeps the old entry (failure)

- **WHEN** a relabel stops after its sealed tmp file was written and before the rename
- **THEN** the old entry is intact and the next sweep deletes the tmp file

### Requirement: Review list details and filters

Each listed recording SHALL show its date and time, the length of the stored audio, the classifier's group with the highest score, whether an alert was sent, and its rating or that it is not rated. The list SHALL have one filter for rated or not rated and one for the classifier's group, and both SHALL apply together.

#### Scenario: Filters combine rating and group

- **WHEN** recordings A (not rated, music/TV), B (rated, music/TV) and C (not rated, baby/child) exist and the developer picks "Not rated" and "Music or TV"
- **THEN** only A is shown

#### Scenario: Recording shows the length of its audio

- **WHEN** a snippet of 18.9 s is stored, made of a 2 s lead and a loud period of 16.9 s
- **THEN** its length is shown as 0:18

### Requirement: Labels follow the entry's retention

Labels SHALL expire with their entry 30 days after it was stored and SHALL be deleted by "Delete collected data".

#### Scenario: A label survives the retention sweep

- **WHEN** an entry is labelled and a sweep runs one second before its 30 days
- **THEN** the entry keeps its label, and at 30 days entry and label are deleted

#### Scenario: Labels are deleted with the collected data

- **WHEN** the developer taps "Delete collected data"
- **THEN** labelled entries are deleted with all others

### Requirement: Review statistics

The review screen SHALL show these lines and no others: (a) labelled n of N snippets; (b) of the entries labelled Child (Unsure counted as Child, shown separately), how many the cutoff would have scored not child, first, with n and "Recorded loud periods only"; (c) of the alerted entries labelled Not child, how many it would have held back; (d) while no label exists, a no-truth caption. A percentage SHALL appear only for a line with n of 30 or more.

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

Playback SHALL start only on a tap, play one snippet at normal speed from memory with no temp file, and stop when the screen is left. The debug implementation SHALL refuse to play while monitoring runs, whatever the screen does. "Classify noise" alone SHALL NOT block playback, because nothing is collected while monitoring is stopped.

#### Scenario: Playback is refused while monitoring (failure)

- **WHEN** monitoring runs on the baby device and the developer taps "Play" or the play call is made
- **THEN** no player is created, no sound plays and the screen says why

#### Scenario: Playback works while Classify is on

- **WHEN** "Classify noise" is on and monitoring is stopped
- **THEN** a tap on "Play" plays the snippet and the store gains no entry

#### Scenario: Playback starts only on a tap and writes no file

- **WHEN** the developer opens the review screen with monitoring stopped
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
