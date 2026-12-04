# Design

## Context

- The parent plays the alert audio on the alarm stream; the gain is `AudioTrack.setVolume`, and the system alarm volume is the ceiling (`parent-alerts` "Alert output and gain"). Adaptation can only choose a step below that ceiling; at a system alarm volume of zero or low, no start step can help (the readiness check already warns about zero).
- The parent has never asked for `RECORD_AUDIO`. `MonitorService` declares `microphone|mediaPlayback` (the baby uses it); `add-talk-back` keeps the parent's foreground-service type unchanged (its Critical Review S15) and opens the parent microphone only while a button is held, with the activity in front.
- The core is sans-IO: it takes inputs and emits actions, with its own timers. Level samples are linear RMS (0 to 1), about every 100 ms (`noise` module).
- Alert order comes from `rework-noise-alerting` (screen and vibration, warning tone, then audio at steps from the minimum step). This change adds one thing in front of the tone: a measurement.

## Goals / Non-Goals

**Goals:** a start step that fits the room (party, quiet bedroom); no change in a quiet room; no loss of safety when the measurement fails; nothing recorded or sent; a plain off switch.

**Non-Goals:** the steps, their timing, the tone, presets, Custom, the quick switch and the safety net (`rework-noise-alerting`); continuous sampling; anything at the baby unit; per-place learning; time-of-day rules; calibrated sound pressure.

## Decisions

### 1. How to measure

**Option A: one measurement of about 1 000 ms when the sound channel starts (recommended).**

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

**Option A: one device setting, independent of the presets, Custom and the quick switch (recommended).** Pros: simple; the presets are about channels and delays, and the quick switch lasts for the session only, so a setting that needs a permission does not belong in it. Cons: a "party" preset cannot carry its own fixed level.
**Option B: part of each preset.** Pros: a party preset could set a higher fixed level without a microphone. Cons: the preset model grows; the presets are a closed list and named profiles do not exist (backlog IDEA). Revisit if named profiles come.

### 8. Calibration

Phone microphones differ by device and gain, so the bands are coarse and the mapping lives in one core function that can be retuned by vectors. Before the alpha ships the numbers are checked on at least two real phones (quiet bedroom, kitchen with a running tap, a loud room). Marked in the open questions.

### 9. Interaction with the safety net of `rework-noise-alerting`

The sibling's steps and its safety net stay as they are: full volume at the latest 90 s after the sound channel starts, and the short warning tone repeats at every step until a reaction (Pause or Listen only). The adapted start step is only the initial index of that schedule. With steps 0 to 4 every 30 s: from the minimum step the steps alone would reach full volume at 120 s, so the 90 s bound applies; from step 2 full volume comes at 60 s, from step 3 at 30 s. So an adapted start is never later than the minimum start, and the cap (maximum step minus one) leaves one step to rise. The warning tone plays at the level of the step it belongs to (it may grow with the steps) and is not measured again at its repeats, because the parent's own speaker would be measured.

### 10. Presets, delayed sound, output route

- The measurement is requested when the sound channel is due, not when the alert starts: with "Vibrate first" at 60 s, never with sound off ("Vibrate only", "Screen only", Custom with sound off). The 1 500 ms timeout counts from the request.
- Output follows the system route (owner decision, 2026-12-04: no forced phone speaker; a parent may deliberately use wired or Bluetooth headphones). With such a route there is no measurement and the start is the minimum step. This matches that decision and adds only the ear-safety rule.
- Soft starts (soft re-arm, breakthrough after 60 s of loud noise, a pause ending by duration with noise present): recommended to start at the minimum step without measuring, see Q15.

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

Same lines as in `example-map.md`. The form `- OPEN Qn` is deliberate: a ticked box would claim a decision that does not exist, and `just spec-check` ignores it (the sibling change uses it too). Each line carries a recommendation. When the owner decides, the line becomes `- [x] Qn ... Owner: <answer>` in the example map.

- OPEN Q1 Is the measurement allowed to lower the start step below the minimum step? Recommendation: no, only raise (the minimum is the audible-in-bed level).
- OPEN Q2 Are bands of 4 offsets (0 to 3) with the edges above right, and is the cap "maximum step minus one" right? Recommendation: yes, tuned later on real phones (design "Calibration").
- OPEN Q3 Is the 20th percentile of 10 frames over 1 000 ms right? Recommendation: yes.
- OPEN Q4 Is 1 500 ms the longest the warning tone may be held back for the measurement (window 1 000 ms plus 500 ms)? Recommendation: yes, and typically the tone is late by about 1.1 s.
- OPEN Q5 Fixed start level: a setting with the minimum step as default? Recommendation: yes.
- OPEN Q6 Is a capture of only exact zeros "silenced"? Recommendation: yes, a real microphone always has a noise floor above 0.0.
- OPEN Q7 Is it right to let the vibration run during the 1 000 ms window although its motor can add to the level (a bias towards louder, the safe side)? Recommendation: yes, the alert must not be delayed on all channels.
- OPEN Q8 With a headphone or Bluetooth route, start at the minimum step and never measure (ear safety; the phone microphone says nothing about the ears, and it matches the owner decision that output follows the system route)? Recommendation: yes.
- OPEN Q14 Does the warning tone play at the level of the start step, and louder with each step (`rework-noise-alerting` may let it grow with the steps)? Recommendation: yes, the tone uses the level of the step it belongs to, with no extra rule here.
- OPEN Q15 After a soft start (soft re-arm after a pause ended through quiet, breakthrough after 60 s of loud noise, a pause that ends by duration with noise present): start at the minimum step without measuring, or measure like a normal alert? Recommendation: minimum step, no measurement (the soft phase is meant to be gentle, the parent is likely close to the child, and no microphone opens in a gentle phase); the 90 s bound still applies.
- OPEN Q9 Is the log-canary extension (a known level must not appear anywhere) an acceptable proof? Recommendation: yes.
- OPEN Q10 Default off, offered in the settings and on the test alert sheet? Recommendation: yes (Persona B pays nothing).
- OPEN Q11 One setting for the device, not part of the presets, Custom or the quick switch? Recommendation: yes.
- OPEN Q12 Name the level in words ("quiet", "normal", "loud", "very loud") rather than a number? Recommendation: yes (plain status copy).
- OPEN Q13 Is a persistent browser microphone grant acceptable for the web parent (talk-back S5 prefers one-time)? Recommendation: ask for it only at the switch, accept what the browser gives, fall back otherwise.
