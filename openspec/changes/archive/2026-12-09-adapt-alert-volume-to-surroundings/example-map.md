# Example map

Status: the owner accepted every recommendation on 2026-12-04 ("as recommended"), so all examples and numbers below are `confirmed`. Every question is answered (`- [x] Qn ... Owner (2026-12-04): <answer>`). The band edges stay coarse and are tuned later on real phones (Q2). tasks.md 0.2 is done.

Facts: the parent has no microphone permission today and plays alert audio on the alarm stream, with the system alarm volume as the ceiling (`parent-alerts` "Alert output and gain"). The core takes level samples as a linear RMS between 0 and 1, about every 100 ms (`noise` module); the same scale is used here, but from the parent's microphone, which is not calibrated: devices differ, so the bands are coarse. "Ambient level" is the 20th percentile of the frame RMS values of a 1 000 ms measurement (the quietest fifth, so one bang does not count). "Start step" is the step at which the alert audio starts (`rework-noise-alerting`: the minimum step, then steps up to the maximum step; the full volume is reached at the latest 90 s after the sound channel starts, and the short warning tone repeats at every step until a reaction, which is Pause or Listen only).

## Rule 1: The start step rises with the ambient level, never below the minimum step and never to the maximum step

### Examples

- confirmed: "Party" — the parent is in loud surroundings when the sound of a noise alert starts: the alert audio starts above the minimum step and then rises from there.
- confirmed: "Silent bedroom" — the parent is in a silent bedroom at night: the alert audio starts at the minimum step.
- confirmed: "Silent bedroom" values — ambient level 0.002: start step = minimum step (offset 0).
- confirmed: "Party" values — ambient level 0.08: offset 2 above the minimum step; the steps then rise as `rework-noise-alerting` defines.
- confirmed: "Band edges" — offsets by ambient level: below 0.01 gives 0, 0.01 up to below 0.05 gives 1, 0.05 up to below 0.15 gives 2, 0.15 and above gives 3. 0.0099 gives 0, 0.01 gives 1, 0.0499 gives 1, 0.05 gives 2, 0.1499 gives 2, 0.15 gives 3.
- confirmed: "Very loud surroundings stay below the maximum" (safety) — ambient level 0.5 and a ladder whose highest step is 2: offset 3 is capped to step 1 (the maximum step minus one), so escalation still has a step left; with a highest step of 5 the start step is 3.
- confirmed: "Single bang" — 9 frames at 0.002 and one frame at 0.9: ambient level 0.002, start step = minimum step.

### Questions

- [x] Q1 Is the measurement allowed to lower the start step below the minimum step? Owner (2026-12-04): no, only raise (the minimum is the audible-in-bed level).
- [x] Q2 Are bands of 4 offsets (0 to 3) with the edges above right, and is the cap "maximum step minus one" right? Owner (2026-12-04): yes, tuned later on real phones (design "Calibration").
- [x] Q3 Is the 20th percentile of 10 frames over 1 000 ms right? Owner (2026-12-04): yes.

### Seam

Core: Rust unit tests and vectors for the pure function; the host simulation for the flow. Does not catch: real microphone levels on real phones (design "Calibration").

## Rule 2: Without a usable measurement the alert starts at the fixed start level, and never waits longer than 1 500 ms

### Examples

- confirmed: "Microphone permission denied" (failure) — the setting is on but the system permission is not granted: no measurement is attempted, the alert starts at once at the fixed start level (default: the minimum step).
- confirmed: "Capture silenced by the system" (failure) — all 10 frames are 0.0, or all below 1e-6 (for example 1e-7): a capture the system silenced, for example from the background; unavailable, fixed start level.
- confirmed: "Constant frames" (failure) — all 10 frames equal (0.01): variance 0, unavailable (vectors: 0.0, 1e-7, a constant).
- confirmed: "Quiet room is not silence" — nine frames at 1e-6 and one at 2e-6: valid, ambient level 1e-6, minimum step.
- confirmed: "Measurement too late" (failure) — the platform answers at 1 499 ms: the value counts; in another alert nothing has arrived at 1 500 ms: the core gives up and the audio starts at the fixed start level, and an answer at 1 501 ms is ignored.
- confirmed: "Invalid frames" (failure) — frames that are NaN, negative, above 1.0 or fewer than 5: unavailable, fixed start level.
- confirmed: "Manual start level" — the parent set the fixed start level to step 2: with the measurement off or failed the alert starts at step 2, never below the minimum step.

### Questions

- [x] Q4 Is 1 500 ms the longest the warning tone may be held back for the measurement (window 1 000 ms plus 500 ms)? Owner (2026-12-04): yes, and typically the tone is late by about 1.1 s.
- [x] Q5 Fixed start level: a setting with the minimum step as default? Owner (2026-12-04): yes.
- [x] Q6 Is capture "silent" when all frames are below 1e-6 or the frame variance is 0 (a real microphone has a noise floor and some variance)? Owner (2026-12-04): yes, a real microphone always has a noise floor above 0.0.

### Seam

Core (unit tests, vectors, simulation with the timer). Does not catch: how Android or a browser really behaves when capture is silenced (emulator gate, design "Calibration").

## Rule 3: The room is measured when the sound channel is due, before the parent's own sound, for a new alert only, and only for the phone speaker

### Examples

- confirmed: "Measure before the tone" — an alert starts with the setting on and sound "Now": the core asks for the measurement first; the warning tone and the audio start only after the answer or the timeout; vibration and the screen start at once (their delays are the channel delays of `rework-noise-alerting`).
- confirmed: "Already listening" — the parent is listening (audio already plays) when an alert starts: no measurement (the speaker would be measured), the playing level is kept.
- confirmed: "Sound after a delay" — the preset is "Vibrate first" (sound after 1 min): screen and vibration start at once, nothing is measured then; the measurement is requested at 60 s, when the sound is due, and the tone follows its answer or the 1 500 ms timeout.
- confirmed: "Sound is off" — the preset is "Vibrate only" or "Screen only", or Custom with sound off: the microphone is never opened.
- confirmed: "Headphones and Bluetooth" — the output follows the system route (owner decision, 2026-12-04, no forced phone speaker); with a wired route ("headphones") or a Bluetooth route ("Bluetooth: <name>") no measurement, start step = minimum step, for both.
- confirmed: "Event continues" — noise returns within the 2-minute quiet rule: the same event continues, no new measurement.

### Questions

- [x] Q7 Is it right to let the vibration run during the 1 000 ms window although its motor can add to the level (a bias towards louder, the safe side)? Owner (2026-12-04): yes, the alert must not be delayed on all channels.
- [x] Q8 With a wired (headphones) or Bluetooth route, start at the minimum step and never measure (ear safety; the phone microphone says nothing about the ears, and it matches the owner decision that output follows the system route)? Owner (2026-12-04): yes.

### Seam

Core (order of actions in the simulation); Android acceptance DSL for the output rule.

## Rule 3b: The adapted start step keeps the safety net of the sibling change

### Examples

- confirmed: "Adapted start reaches full volume sooner" — with 5 steps (0 to 4) at the 20 s marks after the sound starts and an adapted start step of 2: step 3 at 20 s, step 4 (full volume) at 40 s after the sound starts; from the minimum step, step 4 comes at 80 s, inside the 90 s bound. An adapted start is never later than the minimum start. (Planner, 2026-12-06: numbers updated to the sibling's 20 s marks, which the owner confirmed on 2026-12-05 after this example; the rule is unchanged.)
- confirmed: "Tone repeats at the step level" — the warning tone repeats at every step until a reaction, at the level of that step, and the repeats are never preceded by a measurement (the parent's own speaker would be measured).

### Questions

- [x] Q14 Does the warning tone play at the level of the start step, and louder with each step (`rework-noise-alerting` may let it grow with the steps)? Owner (2026-12-04): yes, the tone uses the level of the step it belongs to, with no extra rule here.
- [x] Q15 After a soft start (soft re-arm after a pause ended through quiet, breakthrough after 60 s of loud noise, a pause that ends by duration with noise present): start at the minimum step without measuring, or measure like a normal alert? Owner (2026-12-04): minimum step, no measurement (the soft phase is meant to be gentle, the parent is likely close to the child, and no microphone opens in a gentle phase); the 90 s bound still applies.

### Seam

Core (simulation with the step timer).

## Rule 4: The measured value stays on the device, in memory, and no audio is kept

### Examples

- confirmed: "Level never leaves the device" (safety) — in a simulation with a known ambient level, no outgoing message (none goes to the baby), log line, notification text or stored file contains the level or a raw frame value in any encoding (log canary).
- confirmed: "Level is dropped with the event" — the value is held until the event ends, and is gone after it; a new alert measures again.
- confirmed: "Acknowledgement not delayed by the measurement" — the acknowledgement of a noise message leaves on receipt, not after the measurement (no timing side channel).
- confirmed: "Measurer holds ten values" — the measurer holds ten floats and uses no log, file, MediaRecorder or second `AudioRecord`, and no exported component can start it; the band reaches the contract model only for the test alert sheet, is never in saved state and is cleared when the sheet closes (JVM test and lint).
- confirmed: "Band cleared with the sheet" — closing or rotating the sheet leaves the band in no saved state.
- confirmed: "No audio is stored" — the platform measurer keeps at most the 10 frame values; no sample buffer outlives the measurement.

### Questions

- [x] Q9 Is the log-canary extension (a known level must not appear anywhere) an acceptable proof? Owner (2026-12-04): yes.

### Seam

Core and host simulation (canary); Android JVM test for the stored files and the notification.

## Rule 5: A setting, off by default, with a disclosure; the permission is asked only when it is turned on

### Examples

- confirmed: "Turn on without permission" — the parent turns the setting on: the disclosure is shown and the microphone permission is requested; allowed: setting on; refused: setting stays off with a note.
- confirmed: "Do not ask again" — refusing with "Don't ask again": the setting is off and shows a note with a link to the system settings; no more asking. The disclosure says the indicator shows for about 1 s and the privacy dashboard logs the access.
- confirmed: "Offered once" — the offer on the test alert sheet is dismissed once and never comes back.
- confirmed: "Service type follows setting and permission" — setting on and permission granted: the parent service starts with type `microphone`; permission missing: it starts without the type (no SecurityException on Android 14+) at the fixed level; "Permission granted later": restart with the type; "Setting turned off while running": restart without. The declared type shows no indicator until a capture runs.
- confirmed: "Restart deferred during alert" — the setting or the permission changes while an alert is in flight: the service restart waits until the event ends; the alert is never interrupted. Owner (2026-12-06), Critical Review I-1.
- confirmed: "Type refused, monitoring continues" (failure) — the service start with type `microphone` throws: it starts without the type, the fixed start level applies, monitoring continues; a system-started service counts as "no type" until the next foreground start. Owner (2026-12-06), Critical Review I-1.
- confirmed: "Turn off" — the setting is off: the microphone is never opened for an alert.
- confirmed: "Permission revoked later" (failure) — setting on, permission revoked in the system settings: the next alert starts at the fixed start level and the setting shows that the microphone is not allowed.
- confirmed: "Not part of pairing" — the setting and the fixed start level are stored on the parent device only, never in pairing material, a message, a preset or Custom.

### Questions

- [x] Q10 Default off, offered once (settings and test alert sheet), never nagging? Owner (2026-12-04): yes (Persona B pays nothing).
- [x] Q11 One setting for the device, not part of the presets, Custom or the quick switch? Owner (2026-12-04): yes.

### Seam

Android acceptance DSL over `TestPhones` (settings, permission), Compose test as extra evidence.

## Rule 6: The test alert measures too and names the start volume

### Examples

- confirmed: "Test shows the start volume" — a test alert with the setting on and a measurement of 0.08: the test sheet says the alert would start at the loud-surroundings level (offset 2) and names it in words, not a number of dB.
- confirmed: "Test shows capture not working" (failure) — all frames 1e-7 in a test alert: the sheet says the microphone is not working, never "quiet".
- confirmed: "Test with the setting off" — the sheet says the start volume is fixed.

### Questions

- [x] Q12 Name the level in words ("quiet", "normal", "loud", "very loud") rather than a number? Owner (2026-12-04): yes (plain status copy).

### Seam

Android acceptance DSL; core unit test for the band name.

## Rule 7: The web parent measures with a short stream that closes at once

### Examples

- confirmed: "Web parent measures" — the web parent with the setting on opens a microphone stream with echo cancellation, noise suppression and gain control off at the alert start, reads about 1 000 ms, stops every track, and the core gets the frames.
- confirmed: "Web permission refused" (failure) — the browser refuses or has no stream: fixed start level.
- confirmed: "Web keeps nothing" — no MediaRecorder or ScriptProcessor, no buffer retained, no level in any storage; every track stopped; strict content security policy, no third-party scripts.
- confirmed: "Refusal is final" (failure) — after a refusal the web parent never asks again and shows how to allow it in the browser.
- confirmed: "Grant is disclosed" — the copy says the browser remembers the grant and where to revoke it; the web microphone grant is a named asset of the threat model.
- confirmed: "Permission asked at the switch" — the browser permission prompt appears only when the parent turns the setting on (a user gesture), never when an alert arrives.

### Questions

- [x] Q13 Is a persistent browser microphone grant acceptable for the web parent (talk-back S5 prefers one-time)? Owner (2026-12-04): yes; ask only when the setting is switched on, and accept the persistent browser grant with the disclosure.

### Seam

Vitest (driver with a fake stream), Playwright with a fake media device. Does not catch: autoplay and background-tab throttling in real browsers.

## Rule 8: Measurement requests are limited and bounded on both sides (abuse of the microphone)

### Examples

- confirmed: "One request per event" — an event that had its measurement gets no second request while noise messages keep arriving.
- confirmed: "Sixty seconds between requests" — a request at t, a new event at t + 59 s: fixed start level without request; at t + 60 s: a request. A test alert counts too.
- confirmed: "Replayed noise message" (failure) — a captured noise message resent within the run is dropped by the replay state (`signaling-mailboxes` "Replay state per run", envelope ids and sequence numbers per `Link` run) and starts nothing; negative vector.
- confirmed: "Soft start never measures" — a soft start (soft re-arm, breakthrough, pause ending with noise) starts at the minimum step and emits no request (Q15).
- confirmed: "Request without an alert" (failure) — the platform opens no microphone when no alert is in flight.
- confirmed: "Second request while one is open" (failure) — dropped.
- confirmed: "Window is fixed" — a request with `window_ms` of 60 000 captures 1 000 ms.
- confirmed: "Route checked first" — a Bluetooth route is seen before any capture, so no switch to the call profile.
- confirmed: "Test alert from outside" (failure) — a test event injected by the baby unit never measures; only the local user's action does.

### Questions

- [x] Q16 Does a test alert count against the 60 s limit between requests? Owner (2026-12-04): yes, so repeated tests cannot be used to hold the microphone open.

### Seam

Core (simulation, negative vector) for the limits and the replay; Android JVM test for the platform rules, the manifest and the source check; lint for `AudioRecord`, Log, file and MediaRecorder use.
