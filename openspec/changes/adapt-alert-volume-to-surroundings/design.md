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

**Android capture.** The platform opens nothing outside a measure request and checks the audio route first, so a Bluetooth headset is not switched to the call profile (SCO). `AudioRecord` with the `UNPROCESSED` source (fallback `MIC`), 16 kHz mono, ten frames of 100 ms, RMS per frame, buffers dropped after each frame; the platform never keeps more than the ten numbers. From the background this works only while the parent service is a foreground service of type `microphone`, which Android 14 and later allow only when `RECORD_AUDIO` is granted at the start of the service. The type is evaluated at every start: only if the setting is on and `RECORD_AUDIO` is granted at that moment the service starts with `microphone`; otherwise it starts without the type and the fixed start level applies (Android 14 and later throw a `SecurityException` for the type without the permission). A later grant restarts the service; turning the setting off restarts it without the type. The declared type shows no indicator by itself, only a running capture does. This reverses talk-back's S15 for this one case and needs the Security Architect (Review, item 1). If the system delivers silence anyway, the core sees exact zeros and falls back (Decision 4).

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

Any of: setting off, permission missing, capture error, silent capture (all frames below 1e-6, or frame variance 0; vectors for 0.0, 1e-7 and a constant value), fewer than 5 frames or an invalid value, no answer within 1 500 ms of the alert start: the core starts the audio at the fixed start level (never below the minimum step). It never retries during an alert and ignores a late answer. The failure key is not user-visible except in the setting ("microphone not allowed").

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

The sibling's steps and its safety net stay as they are: full volume at the latest 90 s after the sound channel starts, and the short warning tone repeats at every step until a reaction (Pause or Listen only). The adapted start step is only the initial index of that schedule. With steps 0 to 4 every 20 s (as built by `rework-noise-alerting`): from the minimum step full volume comes at 80 s, inside the 90 s bound; from step 2 at 40 s, from step 3 at 20 s. So an adapted start is never later than the minimum start, and the cap (maximum step minus one) leaves one step to rise. The warning tone plays at the level of the step it belongs to (it may grow with the steps) and is not measured again at its repeats, because the parent's own speaker would be measured.

### 10. Presets, delayed sound, output route

- The measurement is requested when the sound channel is due, not when the alert starts: with "Vibrate first" at 60 s, never with sound off ("Vibrate only", "Screen only", Custom with sound off). The 1 500 ms timeout counts from the request.
- Output follows the system route (owner decision, 2026-12-04: no forced phone speaker; a parent may deliberately use a wired route, named "headphones", or a Bluetooth route, named "Bluetooth: <name>", as in the sibling change). With either route there is no measurement and the start is the minimum step. This matches that decision and adds only the ear-safety rule.
- Soft starts (soft re-arm, breakthrough after 60 s of loud noise, a pause ending by duration with noise present): recommended to start at the minimum step without measuring, see Q15.

### 11. Abuse, limits and leak proof (Security review)

- The core emits `measure_ambient` at most once per alert event and at most once per 60 s, never for a duplicate noise message and never for a soft start. Replay protection that exists today: the replay state of `signaling-mailboxes` "Replay state per run" (envelope ids and sequence numbers over the whole `Link` run, across mailboxes). A negative vector replays a noise message and expects no event and no request. A paired but misbehaving baby unit can still send new events, which is why the 60 s limit exists.
- The platform accepts a request only while the core's alert-in-flight state is set, uses a fixed 1 000 ms window and ignores `window_ms`, drops a second request while one is open, and its measurer is the sole `AudioRecord` user (JVM test and lint).
- No external IPC path: no exported component, intent or service reaches the measurer; frame values are never logged, so bugreports hold none.
- The acknowledgement of a noise message is sent on receipt, so the measurement adds no timing side channel. Neither level nor band enters a message to the baby.
- The canary covers the raw frame values as well as the level. A JVM test and a lint check that the measurer has no Log, file or MediaRecorder use and holds ten floats. The band reaches the contract model only for the test alert sheet, never saved state, cleared when the sheet closes.
- Web: strict content security policy without third-party scripts; every track stopped; no MediaRecorder or ScriptProcessor; no buffer retained; no level stored; after a refusal never ask again; the copy says the browser remembers the grant and where to revoke it; the web microphone grant is a named asset of the threat model.
- Disclosure (M1): the indicator shows for about 1 s and the privacy dashboard logs the access; "Don't ask again" turns the setting off with a note and a link to the system settings; the offer comes once and never nags (Q10).
- The measurement of a test alert starts only from the local user's action; a test event from the baby unit never measures.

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

Needed a Security Architect review before apply (done: "Security review", "Critical Review Gate" and "Close-out review" below):

1. The parent foreground service gets type `microphone` while the setting is on (reverses `add-talk-back` S15 in this one case); alternatives that avoid it (measure only with the app in front) lose the locked-phone case.
2. A new parent microphone permission and, on the web, a possible persistent grant (talk-back S5).
3. The proof that no level or audio escapes: log canary extension, no stored buffer, no notification text.
4. Silence-detection by exact zeros as the only signal that capture was blocked.
5. The microphone indicator flash during every alert, and the wording of the disclosure.

## Security review (2026-12-04)

Verdict: approved with concerns, no CRITICAL finding. Each finding and its resolution:

| Finding                                 | Resolution                                                                                                                                                                                                                |
| --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| I1 abuse and rate limit                 | Decision 11; requirements "Measurement requests are limited" and "Platform accepts only a bounded measure request"; negative vector for a replayed noise message; soft starts never measure (Q15); tasks: slices 5 and 7. |
| I2 foreground-service type              | Decision 1 (Android capture); requirement "Service type follows setting and permission"; Play foreground-service declaration and data-safety answer in task 11.3.                                                         |
| I3 leak proof beyond the canary         | Decision 11; requirements "Measured loudness stays local" and "The measurer holds nothing"; canary covers raw frames; JVM test and lint (slices 6 and 7).                                                                 |
| I4 silence detection                    | Decision 4; requirement "Fixed start level without a usable measurement"; vectors 0.0, 1e-7, constant; test alert says "not working"; Q6 updated.                                                                         |
| M1 disclosure and revoke path           | Requirement "Adaptation setting and disclosure" (indicator for 1 s, privacy dashboard, "Don't ask again").                                                                                                                |
| M2 web                                  | Requirements "Web parent measures the surroundings briefly" and "Web microphone permission is asked once, at the switch"; threat-model asset in task 10.3.                                                                |
| M3 route before microphone              | Requirement "Platform accepts only a bounded measure request" (scenario "Route checked first").                                                                                                                           |
| M4 no external IPC, frames never logged | Requirement "The measurer holds nothing".                                                                                                                                                                                 |
| M5 local user only for the test alert   | Requirement "Local user only for the test alert measurement".                                                                                                                                                             |
| Q10 offer once                          | Q10 and scenario "Offered once".                                                                                                                                                                                          |

## Close-out review (2026-12-08, Security Architect and Critical Reviewer, task 0.3)

Checked the 23 conditions of the security review and the Critical Review Gate against the built code: 14 met, 8 partly, 1 missing (M-6), none CRITICAL. One round; answers:

- I-3 (IMPORTANT, was missing): the Android measurer answers unavailable while the audio mode is in a call or in communication, before any capture opens; scenario "No measurement during a call", `AmbientMeasurerTest.noCaptureOpensDuringACall`.
- I-4 (IMPORTANT, partly): the web disclosure names the origin in local PC mode (`localModeOrigin`, scenario "Local mode microphone origin"); the requirement now names `frame-ancestors 'none'` and `Permissions-Policy: microphone=(self)`. Left open (MINOR): the getUserMedia single-module lint counts only the ambient module (talk-back has its own caller), the nginx header has no test (the Rust server's has), and `permissions.query` "unknown" is treated as granted after an in-page grant.
- M2 (IMPORTANT, partly): the Playwright web permission specs are `test.fixme` (issue #193); the Vitest measurer tests cover the measurer. Stays with #193.
- I-5 (MINOR): Debug of `Band` and `StartStep` is pinned by a test; simulation traces record only the kind and frame count of ambient input.
- I-8 (MINOR): the privacy policy names the indicator, once per alert start while the setting is on, and the parent's microphone use in the permission table.
- I-2, M-2, the "sole AudioRecord user" claim (MINOR): the core never measures during a talk (`ambient_sequence.rs`); the requirement now scopes the measurer to the only AudioRecord user for the room measurement; the archived talk-back design keeps its historical S15 wording; "Don't ask again" detection still rests on the rationale check after a refusal, accepted for alpha.
- M-6 (MINOR, missing): the AGENTS.md section 7 item 6 sync stays a separate `chore(docs): sync AGENTS.md` change.

Provisional owner decisions of 2026-12-06 (web parent in this change; service type set by a restart from the foreground) stay as built; the owner can still reverse them.

## Emulator gate (task 11.1)

AC-14 passes (2026-12-08, `GATE_ONLY=ambient`, `AMBIENT_SLACK_MS=2000` on a machine at load about 18): locked parent, setting on, measured and answered after 1229 ms, warning tone 1375 ms after the request (limit 1500), alert audio 3278 ms after it, packets 549 -> 810. The default slack of 250 ms is tight on a loaded machine; rerun on an idle one before relying on it. The recorded 1375 ms would also pass the default slack. A full local `DOZE_MINUTES=2 just gate` the same day stopped at AC-1 before AC-14 because the Maestro driver did not start on the emulator (machine load about 26), an infrastructure timeout; the full gate on CI is the judge.

The first failures were in the gate: the parent auto-listened, so the core treated the event as acked and started neither sound nor measurement, and a 3 s noise left no packets to count. The gate parent now starts without auto-listen and the noise lasts 30 s. One product bug turned up: `setPlaybackGainPct` threw on a remote track of an ended attempt and dropped the rest of the runner batch; disposed tracks are now forgotten.

## Calibration (task 11.2, owner, open)

The bands (Decision 3: offset 0 below 0.01, 1 below 0.05, 2 below 0.15, 3 above; `BAND_EDGES` in `crates/guardedsleep-core/src/link/ambient.rs`) are checked on at least two real phones before alpha ships. No level is ever logged or shown as a number (guardrail 6, Gate I-5), so the check reads the band in words from the test alert sheet.

How: on each phone, a debug or alpha build paired with a baby unit; parent settings "Adapt alert volume to the room" on and the microphone allowed; the phone lies on a table or bedside shelf, speaker up, nothing playing; open the test alert three times per room (wait 60 s between tests, the request limit) and note the sheet's line ("would start quietly / normally / loud / very loud", or "microphone not working").

| Room                                       | Expected band | Phone 1 (model, Android) | Phone 2 (model, Android) |
| ------------------------------------------ | ------------- | ------------------------ | ------------------------ |
| Quiet bedroom at night, door closed        | quiet         | open                     | open                     |
| Kitchen, tap running fully, phone 1 m away | normal        | open                     | open                     |
| Loud room (TV or music at party level)     | loud          | open                     | open                     |

Decision rule: if a room lands one band off on both phones, move the edge in `BAND_EDGES` and its band-edge vectors (`crates/guardedsleep-core/src/link/tests/ambient_start.rs`, spec scenario "Band edges") in a follow-up light-track PR; one phone off alone stays as is (device spread is expected, the bias is towards louder). A quiet bedroom that shows "microphone not working" on a phone means that phone silences capture and is noted here. Record the table, the date and the outcome here, then tick task 11.2.

## Open questions for the owner

Same lines as in `example-map.md`. The owner accepted every recommendation on 2026-12-04; each line is now `- [x] Qn ... Owner (2026-12-04): <answer>`.

- [x] Q1 Is the measurement allowed to lower the start step below the minimum step? Owner (2026-12-04): no, only raise (the minimum is the audible-in-bed level).
- [x] Q2 Are bands of 4 offsets (0 to 3) with the edges above right, and is the cap "maximum step minus one" right? Owner (2026-12-04): yes, tuned later on real phones (design "Calibration").
- [x] Q3 Is the 20th percentile of 10 frames over 1 000 ms right? Owner (2026-12-04): yes.
- [x] Q4 Is 1 500 ms the longest the warning tone may be held back for the measurement (window 1 000 ms plus 500 ms)? Owner (2026-12-04): yes, and typically the tone is late by about 1.1 s.
- [x] Q5 Fixed start level: a setting with the minimum step as default? Owner (2026-12-04): yes.
- [x] Q6 Is capture "silent" when all frames are below 1e-6 or the frame variance is 0 (a real microphone has a noise floor and some variance)? Owner (2026-12-04): yes, a real microphone always has a noise floor above 0.0.
- [x] Q7 Is it right to let the vibration run during the 1 000 ms window although its motor can add to the level (a bias towards louder, the safe side)? Owner (2026-12-04): yes, the alert must not be delayed on all channels.
- [x] Q8 With a headphone or Bluetooth route, start at the minimum step and never measure (ear safety; the phone microphone says nothing about the ears, and it matches the owner decision that output follows the system route)? Owner (2026-12-04): yes.
- [x] Q14 Does the warning tone play at the level of the start step, and louder with each step (`rework-noise-alerting` may let it grow with the steps)? Owner (2026-12-04): yes, the tone uses the level of the step it belongs to, with no extra rule here.
- [x] Q15 After a soft start (soft re-arm after a pause ended through quiet, breakthrough after 60 s of loud noise, a pause that ends by duration with noise present): start at the minimum step without measuring, or measure like a normal alert? Owner (2026-12-04): minimum step, no measurement (the soft phase is meant to be gentle, the parent is likely close to the child, and no microphone opens in a gentle phase); the 90 s bound still applies.
- [x] Q9 Is the log-canary extension (a known level must not appear anywhere) an acceptable proof? Owner (2026-12-04): yes.
- [x] Q10 Default off, offered once (settings and test alert sheet), never nagging? Owner (2026-12-04): yes (Persona B pays nothing).
- [x] Q11 One setting for the device, not part of the presets, Custom or the quick switch? Owner (2026-12-04): yes.
- [x] Q12 Name the level in words ("quiet", "normal", "loud", "very loud") rather than a number? Owner (2026-12-04): yes (plain status copy).
- [x] Q13 Is a persistent browser microphone grant acceptable for the web parent (talk-back S5 prefers one-time)? Owner (2026-12-04): yes; ask only when the setting is switched on, and accept the persistent browser grant with the disclosure.
- [x] Q16 Does a test alert count against the 60 s limit between requests? Owner (2026-12-04): yes, so repeated tests cannot be used to hold the microphone open.

## Critical Review Gate (2026-12-06, Security Architect and Critical Reviewer)

Verdict: approved with conditions; no CRITICAL finding. Answers to every IMPORTANT finding:

- I-1 Service restart: restarts happen only from the foreground and never while an alert is in flight (deferred to the event end); a start that throws falls back to no type and the fixed level, and monitoring continues; a system-started service counts as "no type" until the next foreground start. New scenarios "Restart deferred during alert" and "Type refused, monitoring continues" (slice 8).
- I-2 Talk-back consistency: `add-talk-back`'s "service type unchanged" wording and any test asserting a fixed service type are amended in this change; `measure_ambient` is never emitted while talk-back holds the microphone.
- I-3 Calls and other capturers: no measurement while the audio mode is in-call or in-communication, or when `AudioRecord` does not initialise; no audio focus request, no mode change; the fixed level applies.
- I-4 Web grant: `Permissions-Policy: microphone=(self)`, `frame-ancestors 'none'` and the strict CSP are tested requirements; one module (shared with talk-back) is the only `getUserMedia` caller, enforced by lint; `permissions.query` must report `granted` before any capture, so no prompt appears during an alert; tracks stop in a `finally` block that also runs on timeout and error. In local PC mode the disclosure names the `http://localhost:<port>` origin.
- I-5 Rust types: frames, level and band have a hand-written redacting `Debug` and no `Serialize`; recorded simulation traces exclude them (committed vectors are synthetic); a test blocks a derived `Debug`; the start step is not logged either.
- I-6 Android paths: nothing in saved state (`SavedStateHandle`, `rememberSaveable`), exception messages or trace sections; the proof of "The measurer holds nothing" covers them; `UiContract` has no numeric level field.
- I-7 Silence: `AudioRecord` state errors, a non-recording state and fewer than 5 frames count as unavailable; a vector for alternating 0 and 1e-7. A spoofed or blocked capture can only fall back or raise the start step, never go below the minimum step or reach full volume.
- I-8 Wording: the disclosure and `docs/legal/privacy-policy.md` say it applies while the setting is on, once per alert start, with the indicator for about a second; concept and privacy docs are searched for "the parent never listens" claims and amended in this change.

Minor items: M-1 (no new permission beyond `RECORD_AUDIO`), M-2 (disclosure before the system dialog; "don't ask again" detection does not rest on `shouldShowRequestPermissionRationale` alone), M-3 (folded into I-6), M-4 (folded into I-7), M-5 (the Play declaration with purpose text and demo video is prepared before the first Play upload; Data Safety: processed on device, ephemeral, not collected), M-6 (AGENTS.md section 7 item 6 gains "ambient level and frames are never logged" in a separate `chore(docs): sync AGENTS.md` change).

Owner decisions taken provisionally by the planner (2026-12-06, for the owner's review): web parent stays in this change with I-4 as a hard requirement (alternative: Android first, web uses the fixed level); the service type is set by a restart from the foreground (alternative: request the `microphone` type at every foreground start whenever the permission is held, which breaks "type only with the setting and the permission").
