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
