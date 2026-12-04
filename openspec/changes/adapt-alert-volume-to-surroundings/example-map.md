# Example map

Status: the owner stated two examples (rule 1: the party and the silent bedroom, decision record 2026-12-04); they are `confirmed`. Every other example and every number is a planner proposal, `proposed`, and is not confirmed until the owner agrees (design "Open questions for the owner"). No slice starts before its examples are confirmed (tasks.md 0.2). The questions below are written in the answered form because `just spec-check` rejects an open box; each carries the recommended answer, marked "pending owner".

Facts: the parent has no microphone permission today and plays alert audio on the alarm stream, with the system alarm volume as the ceiling (`parent-alerts` "Alert output and gain"). The core takes level samples as a linear RMS between 0 and 1, about every 100 ms (`noise` module); the same scale is used here, but from the parent's microphone, which is not calibrated: devices differ, so the bands are coarse. "Ambient level" is the 20th percentile of the frame RMS values of a 1 000 ms measurement (the quietest fifth, so one bang does not count). "Start step" is the step at which the alert audio starts (`rework-noise-alerting`: the minimum step, then steps up to the maximum step).

## Rule 1: The start step rises with the ambient level, never below the minimum step and never to the maximum step

### Examples

- confirmed: "Party" — the parent is in loud surroundings when a noise alert starts: the alert audio starts above the minimum step and then rises from there.
- confirmed: "Silent bedroom" — the parent is in a silent bedroom at night: the alert audio starts at the minimum step.
- proposed: "Silent bedroom" values — ambient level 0.002: start step = minimum step (offset 0).
- proposed: "Party" values — ambient level 0.08: offset 2 above the minimum step; the steps then rise as `rework-noise-alerting` defines.
- proposed: "Band edges" — offsets by ambient level: below 0.01 gives 0, 0.01 up to below 0.05 gives 1, 0.05 up to below 0.15 gives 2, 0.15 and above gives 3. 0.0099 gives 0, 0.01 gives 1, 0.0499 gives 1, 0.05 gives 2, 0.1499 gives 2, 0.15 gives 3.
- proposed: "Very loud surroundings stay below the maximum" (safety) — ambient level 0.5 and a ladder whose highest step is 2: offset 3 is capped to step 1 (the maximum step minus one), so escalation still has a step left; with a highest step of 5 the start step is 3.
- proposed: "Single bang" — 9 frames at 0.002 and one frame at 0.9: ambient level 0.002, start step = minimum step.

### Questions

- [x] Q1 Is the measurement allowed to lower the start step below the minimum step? Recommended: no, only raise (the minimum is the audible-in-bed level); pending owner.
- [x] Q2 Are bands of 4 offsets (0 to 3) with the edges above right, and is the cap "maximum step minus one" right? Recommended: yes, tuned later on real phones (design "Calibration"); pending owner.
- [x] Q3 Is the 20th percentile of 10 frames over 1 000 ms right? Recommended: yes; pending owner.

### Seam

Core: Rust unit tests and vectors for the pure function; the host simulation for the flow. Does not catch: real microphone levels on real phones (design "Calibration").

## Rule 2: Without a usable measurement the alert starts at the fixed start level, and never waits longer than 1 500 ms

### Examples

- proposed: "Microphone permission denied" (failure) — the setting is on but the system permission is not granted: no measurement is attempted, the alert starts at once at the fixed start level (default: the minimum step).
- proposed: "Capture silenced by the system" (failure) — all 10 frames are exactly 0.0 (a capture the system silenced, for example from the background): treated as unavailable, fixed start level.
- proposed: "Measurement too late" (failure) — the platform answers at 1 499 ms: the value counts; in another alert nothing has arrived at 1 500 ms: the core gives up and the audio starts at the fixed start level, and an answer at 1 501 ms is ignored.
- proposed: "Invalid frames" (failure) — frames that are NaN, negative, above 1.0 or fewer than 5: unavailable, fixed start level.
- proposed: "Manual start level" — the parent set the fixed start level to step 2: with the measurement off or failed the alert starts at step 2, never below the minimum step.

### Questions

- [x] Q4 Is 1 500 ms the longest the warning tone may be held back for the measurement (window 1 000 ms plus 500 ms)? Recommended: yes, and typically the tone is late by about 1.1 s; pending owner.
- [x] Q5 Fixed start level: a setting with the minimum step as default? Recommended: yes; pending owner.
- [x] Q6 Is a capture of only exact zeros "silenced"? Recommended: yes, a real microphone always has a noise floor above 0.0; pending owner.

### Seam

Core (unit tests, vectors, simulation with the timer). Does not catch: how Android or a browser really behaves when capture is silenced (emulator gate, design "Calibration").

## Rule 3: The room is measured before the parent's own sound, for a new alert only, and only for the speaker

### Examples

- proposed: "Measure before the tone" — an alert starts with the setting on: the core asks for the measurement first; the warning tone and the audio start only after the answer or the timeout; vibration and the screen start at once (their delays are the channel delays of `rework-noise-alerting`).
- proposed: "Already listening" — the parent is listening (audio already plays) when an alert starts: no measurement (the speaker would be measured), the playing level is kept.
- proposed: "Headphones connected" — the alert output is not the built-in speaker (headphones, Bluetooth): no measurement, start step = minimum step.
- proposed: "Event continues" — noise returns within the 2-minute quiet rule: the same event continues, no new measurement.

### Questions

- [x] Q7 Is it right to let the vibration run during the 1 000 ms window although its motor can add to the level (a bias towards louder, the safe side)? Recommended: yes, the alert must not be delayed on all channels; pending owner.
- [x] Q8 Is a start at the minimum step with headphones right (ear safety)? Recommended: yes; pending owner.

### Seam

Core (order of actions in the simulation); Android acceptance DSL for the output rule.

## Rule 4: The measured value stays on the device, in memory, and no audio is kept

### Examples

- proposed: "Level never leaves the device" (safety) — in a simulation with a known ambient level, no outgoing message, log line, notification text or stored file contains the value in any encoding (log canary).
- proposed: "Level is dropped with the event" — the value is held until the event ends, and is gone after it; a new alert measures again.
- proposed: "No audio is stored" — the platform measurer keeps at most the 10 frame values; no sample buffer outlives the measurement.

### Questions

- [x] Q9 Is the log-canary extension (a known level must not appear anywhere) an acceptable proof? Recommended: yes; pending owner.

### Seam

Core and host simulation (canary); Android JVM test for the stored files and the notification.

## Rule 5: A setting, off by default, with a disclosure; the permission is asked only when it is turned on

### Examples

- proposed: "Turn on without permission" — the parent turns the setting on: the disclosure is shown and the microphone permission is requested; allowed: setting on; refused: setting stays off with a note.
- proposed: "Turn off" — the setting is off: the microphone is never opened for an alert.
- proposed: "Permission revoked later" (failure) — setting on, permission revoked in the system settings: the next alert starts at the fixed start level and the setting shows that the microphone is not allowed.
- proposed: "Not part of pairing" — the setting and the fixed start level are stored on the parent device only, never in pairing material, a message or a named profile.

### Questions

- [x] Q10 Default off, offered in the settings and on the test alert sheet? Recommended: yes (Persona B pays nothing); pending owner.
- [x] Q11 One setting for the device, not part of the named profiles? Recommended: yes; pending owner.

### Seam

Android acceptance DSL over `TestPhones` (settings, permission), Compose test as extra evidence.

## Rule 6: The test alert measures too and names the start volume

### Examples

- proposed: "Test shows the start volume" — a test alert with the setting on and a measurement of 0.08: the test sheet says the alert would start at the loud-surroundings level (offset 2) and names it in words, not a number of dB.
- proposed: "Test with the setting off" — the sheet says the start volume is fixed.

### Questions

- [x] Q12 Name the level in words ("quiet", "normal", "loud", "very loud") rather than a number? Recommended: yes (plain status copy); pending owner.

### Seam

Android acceptance DSL; core unit test for the band name.

## Rule 7: The web parent measures with a short stream that closes at once

### Examples

- proposed: "Web parent measures" — the web parent with the setting on opens a microphone stream with echo cancellation, noise suppression and gain control off at the alert start, reads about 1 000 ms, stops every track, and the core gets the frames.
- proposed: "Web permission refused" (failure) — the browser refuses or has no stream: fixed start level.
- proposed: "Permission asked at the switch" — the browser permission prompt appears only when the parent turns the setting on (a user gesture), never when an alert arrives.

### Questions

- [x] Q13 Is a persistent browser microphone grant acceptable for the web parent (talk-back S5 prefers one-time)? Recommended: ask for it only at the switch, accept what the browser gives, fall back otherwise; pending owner.

### Seam

Vitest (driver with a fake stream), Playwright with a fake media device. Does not catch: autoplay and background-tab throttling in real browsers.
