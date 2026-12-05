# Example map

Session with the owner on 2026-12-05 (chat, two rounds). Every example below uses values the owner gave or accepted; where the owner changed a proposal, the question says so.

Terms: **dev build** is the debug build `org.guardedsleep.app.dev`; **developer settings** is a section of Settings that only the dev build shows; **loud period** is the time from the noise gate turning loud to it turning quiet; **segment** is a stretch of at most 30 s of a loud period (the first with a 2 s lead-in, Q12); **report entry** is the metadata and model scores of one segment, without audio; **snippet** is the audio of one segment; **zero-shot groups** are group scores taken as the maximum of the model's own AudioSet class scores in each group (D2 in tasks.md); **head groups** are the scores of the classification head trained for this spike.

## Rule: Both switches are off until the developer turns them on in the developer settings of the dev build.

### Examples

- confirmed: A fresh dev install pairs and monitors; the gate turns loud three times in one night. Next morning the store holds 0 report entries and 0 snippets.
- confirmed: The developer turns on "Classify noise (report only)" in the developer settings of the baby device; the next loud period adds 1 report entry and 0 snippets.
- confirmed: With "Classify noise" on, the developer also turns on "Keep audio snippets"; the next loud period adds 1 report entry and 1 snippet.
- confirmed: The app restarts after both switches were turned on; both are still on.
- confirmed (failure): The alpha build shows no developer settings; there is nothing to turn on.
- confirmed: While either switch is on, the baby device's monitoring notification shows the extra line "Dev: classifying noise" (dev build only, English only).

### Questions

- [x] Q1 Switch by adb broadcast only? No (owner): a switch in developer settings inside the app, visible only in the dev build.
- [x] Q2 Do the switches stay on across app restarts until turned off? Yes.
- [x] Q3 A reminder line in the monitoring notification while collecting? Yes.
- [x] Q4b One switch or two? Two (owner, round 2): "Classify noise (report only)" and "Keep audio snippets"; both off by default. This replaces round 1's single collection switch.

### Seam

Kotlin JVM tests of the dev settings state and the dev store (debug source set). The JVM seam does not catch whether a real device shows the section; the release-APK rule covers its absence in alpha and release.

## Rule: A report entry, and with audio on a snippet, is made only for a loud period of the noise gate.

### Examples

- changed (owner 2026-12-05, Q12): Hold time 5 s. The child cries from 02:10:00 to 02:12:30; the gate turns loud at 02:10:05. With audio on, one snippet from 02:09:58 (2 s lead-in before the noisy stretch) to 02:10:28 (30 s cap) is stored, plus one report entry for it.
- confirmed (owner 2026-12-05, Q12): Same night. A long loud period is cut into consecutive 30 s segments, each with its own snippet and report entry carrying a segment index: 02:09:58–02:10:28 (index 0, with the 2 s lead-in), 02:10:28–02:10:58 (1), 02:10:58–02:11:28 (2), 02:11:28–02:11:58 (3), 02:11:58–02:12:28 (4) and 02:12:28 until the gate turns quiet (5). So a child who starts crying after 30 s of TV is still collected.
- confirmed: Hold time 5 s. A door slams at 23:00:00 (0.5 s loud). The gate stays quiet; no report entry, no snippet.
- confirmed: Hold time 5 s. Adults talk in the hallway from 22:00:00 to 22:00:12; the gate is loud from 22:00:05 to 22:00:14. One snippet from 21:59:58 to 22:00:14 (16 s) and one report entry.
- confirmed: The gate turns loud at 03:00:05, quiet at 03:00:20 and loud again at 03:00:40. Two report entries, two snippets.
- confirmed: Snippets are mono 16-bit PCM at 32 kHz (about 2 MB per 30 s), so that every candidate model (EfficientAT takes 32 kHz) can be evaluated on them later.

### Questions

- [x] Q4 Lead-in 2 s, cap 30 s, one snippet per loud period? Yes.
- [x] Q5 Audio format 16 kHz? Changed (owner, round 2): 32 kHz mono 16-bit.
- [x] Q12 A loud period that hits the 30 s cap is collected no further, so a late-starting child is missed (policy review). Consecutive 30 s segments with a segment index field? Yes (owner 2026-12-05).

### Seam

Kotlin JVM tests over the dev store with a scripted gate and sample source (acceptance vocabulary `hearsNoise`, `noiseStops`, `passes`).

## Rule: A report entry holds only the fields needed to judge the classifier, and never identifying data.

### Examples

- confirmed: A report entry holds: start time, duration, segment index (Q12), peak level, noise threshold and hold time, whether a noise event was sent to the parent, model id and version, top 10 classes with scores, zero-shot groups (baby/child, adult speech, music/TV, door/knocks, other), head groups when a head ships, inference time in ms, memory use, device model, Android version, app version, and the snippet's file name when audio is kept.
- confirmed (failure): A report entry never holds a pairing id, a room id, a device or peer name, an IP address or any network data, a location, or audio outside a loud period.

### Questions

- [x] Q4c Which fields? The list above (owner, round 2).

### Seam

Kotlin JVM test that serialises a report entry and checks its field set against the allowed list (a new field fails the test until the list is changed on purpose).

## Rule: The baby core tells its own platform each time it sends a noise event to the parent, and the report takes "noise event sent" from that notice.

### Examples

- confirmed: The gate turns loud (level 0.2) while the link is trusted; the core sends the noise event and emits the notice "noise event sent" with level 0.2 on the baby; the report entry of that loud period says noise event sent = yes.
- confirmed (failure): The gate turns loud while no link is trusted and turns quiet before one comes up; the core sends nothing and emits no notice; the entry says noise event sent = no.
- confirmed: The gate turns loud while no link is trusted and is still loud when the link becomes trusted; the core sends the noise event at that moment and emits the notice; the entry says yes.
- confirmed (failure): A connection-test noise message (probe) emits no notice.

### Questions

- [x] Q11 Heuristic, a parent-side log or a core notice? A core notice (owner, 2026-12-05, point 6 option 3): it also works when only the baby runs the dev build, and a later classifier policy in the core needs it anyway.

### Seam

Rust unit test on the core `Link` (sans-IO, fake clock) for the notice; Kotlin JVM test for the report field. Neither seam proves that the parent displayed the alert (the notice means sent, not delivered).

## Rule: Collected data stays on the baby device, encrypted, and is deleted automatically.

### Examples

- confirmed: A report entry and snippet stored on 1 December are deleted on 31 December (30 days).
- confirmed: The store reaches 1 GB; storing the next snippet deletes the oldest data first.
- confirmed (failure): The developer copies the app's files with `adb shell run-as`; the snippet and report files are ciphertext, the key stays in the Android Keystore.
- confirmed: The developer turns both switches off; stored data stays until its 30 days end. "Delete collected data" in the developer settings deletes all of it at once.

### Questions

- [x] Q6 Retention and cap? Changed (owner): 30 days, then 1 GB (round 2), oldest first.
- [x] Q7 Encrypt with a key from the Android Keystore? Yes.
- [x] Q8 Turning off keeps the data; deleting is a separate action? Yes.

### Seam

Kotlin JVM tests of the dev store (retention with a fake clock, cap, delete); encryption round trip in a Robolectric test. Keystore hardware backing needs a real device and is not covered.

## Rule: The developer exports by adb or by copying, and nothing leaves the device by itself.

### Examples

- confirmed: The developer taps "Export" in the developer settings; the app writes the decrypted snippets and one `report.jsonl` to `Android/data/org.guardedsleep.app.dev/files/sound-export/`; `adb pull` or a USB copy fetches it.
- confirmed: 24 h after the export the export folder is deleted automatically; the encrypted store is unchanged.
- confirmed (failure): Collection runs for a week with network access; no request carries report or snippet data (the dev store has no network code).

### Questions

- [x] Q9 Export into the app's external folder, deleted after 24 h? Yes.

### Seam

Kotlin JVM tests (export contents, 24 h deletion); a source check that the dev store code uses no network API.

## Rule: The classifier scores each loud period and never changes an alert.

### Examples

- confirmed (failure): The child cries; the model scores "Music" 0.99 and "Baby cry, infant cry" 0.02. The parent shows the noise alert at the same moment as with both switches off.
- confirmed: With both switches off, no model runs and no audio is buffered for the classifier.
- confirmed: One model ships in the dev build, the winner of the host comparison; a head ships with it only if it beats the zero-shot groups on the host test set.

### Questions

- [x] Q10 The model runs only while collecting? Yes (round 2: while "Classify noise" is on).
- [x] Q11 One model at a time, chosen on the host? Yes.
- [x] Q13 Train a classification head on public data before the app? Yes (owner, round 2): trained per model on licence-cleared data split by source; shipped only if it beats the zero-shot groups on the never-tuned test set; the report carries both.

### Seam

Kotlin acceptance DSL over TestPhones: the same noise script with the switches on and off gives `seesNoiseAlert` at the same time. Model scores are covered by golden vectors in the Rust crate.

## Rule: Alpha and release builds contain no classifier, no model, no collection and no developer settings.

### Examples

- confirmed: The alpha APK contains no model file and no `libguardedsleep_sound.so`; the release-APK assertion fails if either appears.
- confirmed: A later product version would classify and discard audio at once without storing it; that is a separate change, not this one.

### Questions

- [x] Q12 Extend the release-APK assertion? Yes (owner): the evaluation tooling is never part of a release build.

### Seam

The release-APK assertion in the Android release build (script check on the built APK).
