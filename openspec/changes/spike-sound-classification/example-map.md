# Example map

Session with the owner, started 2026-12-05. Already decided by the owner on 2026-12-05 (chat): raw audio is collected only in the dev build, off by default, stored only on the device, deleted automatically, exported by `adb pull` or copying to a computer; nothing is reported automatically. The values below are proposals until the owner confirms them.

Terms: **dev build** is the debug build `org.guardedsleep.app.dev`; **collection** is storing snippets; **snippet** is the audio of one noisy stretch on the baby device; **shadow scores** are a model's class scores for a snippet, stored but never used for an alert.

## Rule: Collection is off until the developer switches it on, and only the developer can switch it.

### Examples

- proposed: A fresh dev install pairs and monitors; the gate turns loud three times in one night. Next morning the snippet store holds 0 snippets.
- proposed: The developer runs `adb shell am broadcast -a org.guardedsleep.app.alpha.debug.SOUND_COLLECT --ez enabled true -n org.guardedsleep.app.dev/…` on the baby device; the next loud gate stores 1 snippet.
- proposed (failure): Another app on the phone sends the same broadcast without the adb shell's DUMP permission; collection stays off.
- proposed: The app restarts after collection was switched on; collection is still on.

### Questions

- [ ] Q1 Switch by adb broadcast only (no screen, no copy keys), as for the existing debug hooks? Recommended: yes.
- [ ] Q2 Does collection stay on across app restarts until switched off? Recommended: yes, with Q3 as the reminder.
- [ ] Q3 Visible reminder while collection is on: one extra line in the baby device's monitoring notification ("Dev: recording noise snippets"), dev build only, English only? Recommended: yes.

### Seam

Kotlin JVM tests of the dev store in the debug source set (switch state, restart). The DUMP permission is checked in the debug manifest test; the JVM seam does not catch a manifest misconfiguration on a real device.

## Rule: A snippet is stored only when the noise gate turns loud, and covers that noisy stretch with a short lead-in.

### Examples

- proposed: Hold time 5 s. The child cries from 02:10:00 to 02:12:30. The gate turns loud at 02:10:05. One snippet from 02:09:58 (2 s lead-in) to 02:10:28 (30 s cap) is stored.
- proposed: A door slams at 23:00:00 (0.5 s loud). The gate stays quiet; no snippet.
- proposed: Adults talk in the hallway from 22:00:00 to 22:00:12, the gate turns loud at 22:00:05 and quiet at 22:00:14. One snippet from 21:59:58 to 22:00:14 (16 s).
- proposed: The gate turns loud twice, at 03:00:05 and again at 03:00:40 after turning quiet in between. Two snippets.

### Questions

- [ ] Q4 Lead-in 2 s before the noisy stretch starts, cap 30 s per snippet, one snippet per loud period? Recommended: yes.
- [ ] Q5 Audio format: 16 kHz mono 16-bit (what the models take; about 1 MB per 30 s)? Recommended: yes.

### Seam

Kotlin JVM tests over the dev store with a scripted gate (the acceptance DSL actions `hearsNoise`, `noiseStops`, `passes`).

## Rule: Snippets stay on the baby device, encrypted, and are deleted automatically.

### Examples

- proposed: A snippet stored on 1 December is deleted on 15 December (14 days).
- proposed: The store reaches 300 MB; storing the next snippet deletes the oldest ones first.
- proposed (failure): The developer copies the app's files with `adb shell run-as`; the snippet files are ciphertext only, the key stays in the Android Keystore.
- proposed: The developer switches collection off; stored snippets stay until their 14 days end. A separate command `SOUND_WIPE` deletes all of them at once.

### Questions

- [ ] Q6 Retention 14 days and a 300 MB cap, oldest first? Recommended: yes.
- [ ] Q7 Encrypt with a key from the Android Keystore (as for pairing material)? Recommended: yes.
- [ ] Q8 Switching off keeps the snippets until retention ends; wiping is a separate command? Recommended: yes.

### Seam

Kotlin JVM tests of the dev store (retention with a fake clock, cap, wipe); encryption round trip in a Robolectric test. Keystore hardware backing needs a real device and is not covered.

## Rule: The developer exports by adb or by copying, and nothing leaves the device by itself.

### Examples

- proposed: The developer runs `SOUND_EXPORT`; the app writes decrypted snippets plus one `scores.jsonl` to the app's own external folder (`Android/data/org.guardedsleep.app.dev/files/sound-export/`); `adb pull` or a USB copy fetches it.
- proposed: 24 h after the export the export folder is deleted automatically; the encrypted store is unchanged.
- proposed (failure): Collection is on for a week with network access; no request carries snippet data or scores (no network code in the dev store).

### Questions

- [ ] Q9 Export by command into the app's external folder, deleted after 24 h? Recommended: yes.

### Seam

Kotlin JVM tests (export contents, 24 h deletion); the "no network" example by a dependency/lint check that the dev store module has no network access.

## Rule: The shadow model scores each snippet and never changes an alert.

### Examples

- proposed: A snippet is stored; the model writes, next to it: model id and version, the top 10 class scores, inference time in ms and peak memory.
- proposed (failure): The child cries; the shadow model scores "Music" 0.99 and "Baby cry" 0.02. The parent shows the noise alert at the same moment as with the shadow model off.
- proposed: With collection off, no model runs.

### Questions

- [ ] Q10 Scores only for stored snippets (the model runs only while collection is on)? Recommended: yes.
- [ ] Q11 One model in the dev build at a time, chosen by the host comparison; several only if the host results are too close? Recommended: yes.

### Seam

Kotlin acceptance DSL over TestPhones: the same noise script with the shadow model on and off gives `seesNoiseAlert` at the same time. The model scores themselves are covered by golden vectors in the Rust crate.

## Rule: Alpha and release builds contain no collection, no model and no switch.

### Examples

- proposed: The alpha APK contains no model file and no `SOUND_COLLECT` receiver; the release-APK assertion fails if either appears.
- proposed: Sending `SOUND_COLLECT` to the alpha app does nothing.

### Questions

- [ ] Q12 Extend the existing release-APK assertion for this? Recommended: yes.

### Seam

The release-APK assertion in the Android release build (script check on the built APK).
