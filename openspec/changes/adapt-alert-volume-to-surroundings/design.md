# Design

## Context

- The parent plays the alert audio on the alarm stream; the gain is `AudioTrack.setVolume`, and the system alarm volume is the ceiling (`parent-alerts` "Alert output and gain"). Adaptation can only choose a step below that ceiling; at a system alarm volume of zero or low, no start step can help (the readiness check already warns about zero).
- The parent has never asked for `RECORD_AUDIO`. `MonitorService` declares `microphone|mediaPlayback` (the baby uses it); `add-talk-back` keeps the parent's foreground-service type unchanged (its Critical Review S15) and opens the parent microphone only while a button is held, with the activity in front.
- The core is sans-IO: it takes inputs and emits actions, with its own timers. Level samples are linear RMS (0 to 1), about every 100 ms (`noise` module).
- Alert order comes from `rework-noise-alerting` (screen and vibration, warning tone, then audio at steps from the minimum step). This change adds one thing in front of the tone: a measurement.

## Goals / Non-Goals

**Goals:** a start step that fits the room (party, quiet bedroom); no change in a quiet room; no loss of safety when the measurement fails; nothing recorded or sent; a plain off switch.

**Non-Goals:** the steps, their timing, the tone, channel delays and profiles (`rework-noise-alerting`); continuous sampling; anything at the baby unit; per-place learning; time-of-day rules; calibrated sound pressure.

## Decisions

### 1. How to measure

**Option A: one measurement of about 1 000 ms at alert start (recommended).**

- Pros: the microphone is open about one second per alert and not otherwise; no standing indicator; no battery cost between alerts; the value is fresh; simple to explain ("listens briefly when an alert starts").
- Cons: the warning tone starts up to 1.5 s later (about 1.1 s typically); capturing from a locked phone in the background depends on the foreground-service type and the Android version; the system microphone indicator flashes for a second during an alert.

**Option B: continuous sampling while monitoring.**

- Pros: no delay at the alert; a trend is available.
- Cons: the always-visible microphone indicator all night (a baby monitor that appears to listen to the parent's room, against the privacy promise and Persona B's nightly use); the parent service would hold type `microphone` permanently and capture constantly; battery cost on the main phone of Persona B; every sample is a privacy surface; mic conflicts with calls and voice assistants.

**Option C: a ring buffer of the last seconds, kept only in memory.**

- Pros: no delay, still no persistence.
- Cons: this is option B with a different name: the microphone is open all the time.

**Recommendation: A.** The one-second delay is paid once per alert and bounded by 1 500 ms; the warning tone is a signal, not the alarm, and vibration and screen start at once.

**Android capture.** `AudioRecord` with the `UNPROCESSED` source (fallback `MIC`), 16 kHz mono, ten frames of 100 ms, RMS per frame, buffers dropped after each frame; the platform never keeps more than the ten numbers. From the background this works only while the parent service is a foreground service of type `microphone`, which Android 14 and later allow only when `RECORD_AUDIO` is granted at the start of the service. So while the setting is on and the permission is granted the parent service starts with the `microphone` type; otherwise it does not. This reverses talk-back's S15 for this one case and needs the Security Architect (Review, item 1). If the system delivers silence anyway, the core sees exact zeros and falls back (Decision 4).

**Web capture.** `getUserMedia` with echo cancellation, noise suppression and auto gain control off (otherwise the level is flattened), an `AudioContext` and an analyser for ten frames, then every track is stopped. The permission prompt needs a user gesture, so it is requested when the parent turns the setting on, never during an alert. A tab in the background may throttle timers and suspend the context: then no answer arrives and the 1 500 ms timeout falls back. The alert audio itself still needs the autoplay unlock the web parent already has (`web-client`).

**Fallback without a microphone:** the fixed start level, a setting with the minimum step as default (also used when the setting is off). A test alert (Decision 6) shows which start the parent gets.

### 2. Privacy (effect on AGENTS.md section 7)

- Guardrail 1 (no third party in the media or alert path): unaffected, nothing leaves the phone.
- Guardrail 5 (no telemetry): the level is not telemetry because it is never sent or stored; this is stated in the requirement and proven with the log canary.
- Guardrail 6 (no raw PII in logs): the level and any derived band are never logged (not even at debug level); the core's failure keys carry no value.
- Local only: the value is one number in core memory until the event ends; the platform keeps at most ten frame values during the second; no file, notification text, message, heartbeat or pairing field holds it. The log canary of the simulation gets a known ambient level and fails the run if it appears.
- Disclosure and switch: setting off by default, permission asked only on turning it on, disclosure text in `locales/en.json` ("When an alert starts, this phone listens to the room for about a second to choose a fitting volume. It measures the loudness and keeps no sound. Nothing is recorded or sent.").
- New asset: a parent microphone permission (and, on the web, a possible persistent grant). The permission exists only for this setting; revocation is handled (fallback plus a note).

### 3. Ceiling and floor

**Option A: only raise, cap below the maximum (recommended).** Start step = minimum step + offset (0 to 3), capped at the maximum step minus one.

- Pros: the minimum is the owner's "audible in a quiet bedroom"; a faulty measurement can never silence an alert or start at full volume; escalation always has a step left.
- Cons: a very loud party may deserve the maximum at once; at a quiet bedroom the minimum may still be too loud for some (that is the sibling change's level).

**Option B: also lower the start below the minimum in a silent room.**

- Pros: gentler at night.
- Cons: breaks the sibling's audibility floor; a safety loss from one number. Discarded.

**Option C: allow the maximum step at the start in very loud surroundings.**

- Pros: loudest first.
- Cons: no escalation left, a startling alert in a pocket, hearing risk. Discarded.

**Recommendation: A.** The bands (proposed, tuned on real phones): ambient level below 0.01 gives offset 0, below 0.05 offset 1, below 0.15 offset 2, otherwise offset 3.

### 4. Failure behaviour

Any of: setting off, permission missing, capture error, an answer with exact zeros, fewer than 5 frames or an invalid value, no answer within 1 500 ms of the alert start: the core starts the audio at the fixed start level (never below the minimum step). It never retries during an alert and ignores a late answer. The failure key is not user-visible except in the setting ("microphone not allowed").

### 5. Where the logic lives (layers, AGENTS.md section 5.1)

- **Core (`guardedsleep-core`, pure):** `start_step(frames, fixed_level, steps) -> (step, band)`: validation, 20th percentile of the frames, bands, floor and cap. Inputs `ambient_frames { values }` and `ambient_unavailable`; action `measure_ambient { window_ms: 1000 }`; a timer of 1 500 ms at the alert start; setting inputs `adapt_start_volume`, `fixed_start_level`; output band for the test alert. Vectors for the band edges, the cap, the failures and the timer; no binding attributes in the core. The core is the only place that decides when the tone starts, so the platforms hold no timers for it.
- **Platform (Android `platform`, web link driver):** captures ten frames on `measure_ambient`, answers with the numbers, drops the buffers; permission flow; foreground-service type. The contract models carry the settings and the test alert line; the UI renders them only.
- **UI:** the setting with the disclosure, the note when the permission is missing, one line on the test alert sheet. Copy only through the catalogue (not critical keys).

### 6. Test alert

The test alert measures and names the band in words. Pros: parents can check at home before a party and see what the phone will do; also exercises the permission. Cons: a second of microphone during a test. Recommended.

### 7. Where the setting lives

**Option A: one device setting, not part of named profiles (recommended).** Pros: simple; a "Party" profile of `rework-noise-alerting` is about channels and delays. Cons: a party profile cannot carry a different fixed level.
**Option B: part of each profile.** Pros: "Party" could set a fixed higher level without a microphone. Cons: profile model grows; the sibling is not built yet. Revisit after both ship.

### 8. Calibration

Phone microphones differ by device and gain, so the bands are coarse and the mapping lives in one core function that can be retuned by vectors. Before the alpha ships the numbers are checked on at least two real phones (quiet bedroom, kitchen with a running tap, a loud room). Marked in the open questions.

## Risks / Trade-offs

- The warning tone is late by about 1.1 s (at most 1.5 s). Mitigation: vibration and screen start at once; the timeout is hard.
- The vibration motor and a phone on a table can add to the level and push the start up a band: a bias to the safe, louder side.
- Background capture may be silenced on some Android versions or vendors: falls back to the fixed level and is shown in the test alert (the test runs in front, so it cannot prove the background case; the emulator gate and a hardware check do, task 8).
- A parent microphone permission on a privacy app: off by default, plain disclosure, never asked during an alert.
- A loud party with a low system alarm volume: adaptation cannot exceed the ceiling; the readiness check stays the remedy.

## Discarded alternatives

- Continuous or ring-buffer sampling during monitoring: see Decision 1, options B and C.
- Time of day as the signal (night means quiet): needs no microphone, but a party at 23:00 or a quiet afternoon nap break it, and it guesses instead of measuring.
- Using the baby unit's noise level: it measures the nursery, not where the parent is.
- Learning from the parent's volume changes: needs stored usage data and a learning model, against the no-telemetry and keep-it-simple rules.
- Lowering below the minimum step or starting at the maximum step: Decision 3, options B and C.
- Measuring after the warning tone: the parent's own speaker would be measured.
- A microphone permission requested at alert time: a system dialog during an alarm, unreadable and ignorable.

## Review

Roles applied: Product Owner (owner wish, plain copy), Technical Architect (core and platform split), UX (disclosure, off by default, test alert), Security/Privacy (below), Critical Reviewer (mandatory: security model and a prior decision change).

Needs a Security Architect review before apply:

1. The parent foreground service gets type `microphone` while the setting is on (reverses `add-talk-back` S15 in this one case); alternatives that avoid it (measure only with the app in front) lose the locked-phone case.
2. A new parent microphone permission and, on the web, a possible persistent grant (talk-back S5).
3. The proof that no level or audio escapes: log canary extension, no stored buffer, no notification text.
4. Silence-detection by exact zeros as the only signal that capture was blocked.
5. The microphone indicator flash during every alert, and the wording of the disclosure.

## Open questions for the owner

Each has a recommended answer; the example map carries them in the accepted form, "pending owner".

1. Can the measurement only raise the start step, never lower it below the minimum step? Recommended: yes.
2. Is the cap "maximum step minus one" and 4 bands (offsets 0 to 3, edges 0.01, 0.05, 0.15) right as the starting point? Recommended: yes, tuned later on real phones.
3. Is it acceptable that the warning tone starts up to 1.5 s later (about 1.1 s typically) so the room is measured before the phone makes a sound? Recommended: yes.
4. Default off, switched on in the settings or on the test alert sheet, so Persona B is never asked for the microphone? Recommended: yes.
5. With headphones or a Bluetooth output, start at the minimum step and do not measure (ear safety)? Recommended: yes.
6. Is the parent service allowed to run with the foreground-service type `microphone` while the setting is on (needed for a locked phone)? Recommended: yes, after the Security Architect review.
7. One device setting, not part of the named profiles? Recommended: yes.
8. Name the level in words on the test alert, not in numbers? Recommended: yes.
9. Web: accept the browser's persistent microphone grant when the browser offers only that, ask only at the switch? Recommended: yes.
10. Is a hardware check on two real phones before alpha a condition for shipping the bands? Recommended: yes.
