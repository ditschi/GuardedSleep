# Example map

Status: the owner stated two examples (rule 1: the party and the silent bedroom, decision record 2026-12-04); they are `confirmed`. Every other example and every number is a planner proposal, `proposed`, and is not confirmed until the owner agrees (design "Open questions for the owner"). No slice starts before its examples are confirmed (tasks.md 0.2). The questions below are open. They use the form `- OPEN Qn ...` (not a checkbox: a ticked box would claim a decision that does not exist, and `just spec-check` rejects an open box); each carries a recommendation. When the owner decides, the line becomes `- [x] Qn ... Owner: <answer>`.

Facts: the parent has no microphone permission today and plays alert audio on the alarm stream, with the system alarm volume as the ceiling (`parent-alerts` "Alert output and gain"). The core takes level samples as a linear RMS between 0 and 1, about every 100 ms (`noise` module); the same scale is used here, but from the parent's microphone, which is not calibrated: devices differ, so the bands are coarse. "Ambient level" is the 20th percentile of the frame RMS values of a 1 000 ms measurement (the quietest fifth, so one bang does not count). "Start step" is the step at which the alert audio starts (`rework-noise-alerting`: the minimum step, then steps up to the maximum step; the full volume is reached at the latest 90 s after the sound channel starts, and the short warning tone repeats at every step until a reaction, which is Pause or Listen only).

## Rule 1: The start step rises with the ambient level, never below the minimum step and never to the maximum step

### Examples

- confirmed: "Party" — the parent is in loud surroundings when the sound of a noise alert starts: the alert audio starts above the minimum step and then rises from there.
- confirmed: "Silent bedroom" — the parent is in a silent bedroom at night: the alert audio starts at the minimum step.
- proposed: "Silent bedroom" values — ambient level 0.002: start step = minimum step (offset 0).
- proposed: "Party" values — ambient level 0.08: offset 2 above the minimum step; the steps then rise as `rework-noise-alerting` defines.
- proposed: "Band edges" — offsets by ambient level: below 0.01 gives 0, 0.01 up to below 0.05 gives 1, 0.05 up to below 0.15 gives 2, 0.15 and above gives 3. 0.0099 gives 0, 0.01 gives 1, 0.0499 gives 1, 0.05 gives 2, 0.1499 gives 2, 0.15 gives 3.
- proposed: "Very loud surroundings stay below the maximum" (safety) — ambient level 0.5 and a ladder whose highest step is 2: offset 3 is capped to step 1 (the maximum step minus one), so escalation still has a step left; with a highest step of 5 the start step is 3.
- proposed: "Single bang" — 9 frames at 0.002 and one frame at 0.9: ambient level 0.002, start step = minimum step.

### Questions

- OPEN Q1 Is the measurement allowed to lower the start step below the minimum step? Recommendation: no, only raise (the minimum is the audible-in-bed level).
- OPEN Q2 Are bands of 4 offsets (0 to 3) with the edges above right, and is the cap "maximum step minus one" right? Recommendation: yes, tuned later on real phones (design "Calibration").
- OPEN Q3 Is the 20th percentile of 10 frames over 1 000 ms right? Recommendation: yes.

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

- OPEN Q4 Is 1 500 ms the longest the warning tone may be held back for the measurement (window 1 000 ms plus 500 ms)? Recommendation: yes, and typically the tone is late by about 1.1 s.
- OPEN Q5 Fixed start level: a setting with the minimum step as default? Recommendation: yes.
- OPEN Q6 Is a capture of only exact zeros "silenced"? Recommendation: yes, a real microphone always has a noise floor above 0.0.

### Seam

Core (unit tests, vectors, simulation with the timer). Does not catch: how Android or a browser really behaves when capture is silenced (emulator gate, design "Calibration").

## Rule 3: The room is measured when the sound channel is due, before the parent's own sound, for a new alert only, and only for the phone speaker

### Examples

- proposed: "Measure before the tone" — an alert starts with the setting on and sound "Now": the core asks for the measurement first; the warning tone and the audio start only after the answer or the timeout; vibration and the screen start at once (their delays are the channel delays of `rework-noise-alerting`).
- proposed: "Already listening" — the parent is listening (audio already plays) when an alert starts: no measurement (the speaker would be measured), the playing level is kept.
- proposed: "Sound after a delay" — the preset is "Vibrate first" (sound after 1 min): screen and vibration start at once, nothing is measured then; the measurement is requested at 60 s, when the sound is due, and the tone follows its answer or the 1 500 ms timeout.
- proposed: "Sound is off" — the preset is "Vibrate only" or "Screen only", or Custom with sound off: the microphone is never opened.
- proposed: "Headphones connected" — the output follows the system route (owner decision, 2026-12-04, no forced phone speaker), so a parent may deliberately use wired or Bluetooth headphones; when that route is not the phone speaker: no measurement, start step = minimum step.
- proposed: "Event continues" — noise returns within the 2-minute quiet rule: the same event continues, no new measurement.

### Questions

- OPEN Q7 Is it right to let the vibration run during the 1 000 ms window although its motor can add to the level (a bias towards louder, the safe side)? Recommendation: yes, the alert must not be delayed on all channels.
- OPEN Q8 With a headphone or Bluetooth route, start at the minimum step and never measure (ear safety; the phone microphone says nothing about the ears, and it matches the owner decision that output follows the system route)? Recommendation: yes.

### Seam

Core (order of actions in the simulation); Android acceptance DSL for the output rule.

## Rule 3b: The adapted start step keeps the safety net of the sibling change

### Examples

- proposed: "Adapted start reaches full volume sooner" — with 5 steps (0 to 4) every 30 s and an adapted start step of 2: step 3 at 30 s, step 4 (full volume) at 60 s after the sound starts; from the minimum step, step 4 would come at 120 s, so the 90 s bound forces full volume at 90 s. An adapted start is never later than the minimum start.
- proposed: "Tone repeats at the step level" — the warning tone repeats at every step until a reaction, at the level of that step, and the repeats are never preceded by a measurement (the parent's own speaker would be measured).

### Questions

- OPEN Q14 Does the warning tone play at the level of the start step, and louder with each step (`rework-noise-alerting` may let it grow with the steps)? Recommendation: yes, the tone uses the level of the step it belongs to, with no extra rule here.
- OPEN Q15 After a soft start (soft re-arm after a pause ended through quiet, breakthrough after 60 s of loud noise, a pause that ends by duration with noise present): start at the minimum step without measuring, or measure like a normal alert? Recommendation: minimum step, no measurement (the soft phase is meant to be gentle, the parent is likely close to the child, and no microphone opens in a gentle phase); the 90 s bound still applies.

### Seam

Core (simulation with the step timer).

## Rule 4: The measured value stays on the device, in memory, and no audio is kept

### Examples

- proposed: "Level never leaves the device" (safety) — in a simulation with a known ambient level, no outgoing message, log line, notification text or stored file contains the value in any encoding (log canary).
- proposed: "Level is dropped with the event" — the value is held until the event ends, and is gone after it; a new alert measures again.
- proposed: "No audio is stored" — the platform measurer keeps at most the 10 frame values; no sample buffer outlives the measurement.

### Questions

- OPEN Q9 Is the log-canary extension (a known level must not appear anywhere) an acceptable proof? Recommendation: yes.

### Seam

Core and host simulation (canary); Android JVM test for the stored files and the notification.

## Rule 5: A setting, off by default, with a disclosure; the permission is asked only when it is turned on

### Examples

- proposed: "Turn on without permission" — the parent turns the setting on: the disclosure is shown and the microphone permission is requested; allowed: setting on; refused: setting stays off with a note.
- proposed: "Turn off" — the setting is off: the microphone is never opened for an alert.
- proposed: "Permission revoked later" (failure) — setting on, permission revoked in the system settings: the next alert starts at the fixed start level and the setting shows that the microphone is not allowed.
- proposed: "Not part of pairing" — the setting and the fixed start level are stored on the parent device only, never in pairing material, a message, a preset or Custom.

### Questions

- OPEN Q10 Default off, offered in the settings and on the test alert sheet? Recommendation: yes (Persona B pays nothing).
- OPEN Q11 One setting for the device, not part of the presets, Custom or the quick switch? Recommendation: yes.

### Seam

Android acceptance DSL over `TestPhones` (settings, permission), Compose test as extra evidence.

## Rule 6: The test alert measures too and names the start volume

### Examples

- proposed: "Test shows the start volume" — a test alert with the setting on and a measurement of 0.08: the test sheet says the alert would start at the loud-surroundings level (offset 2) and names it in words, not a number of dB.
- proposed: "Test with the setting off" — the sheet says the start volume is fixed.

### Questions

- OPEN Q12 Name the level in words ("quiet", "normal", "loud", "very loud") rather than a number? Recommendation: yes (plain status copy).

### Seam

Android acceptance DSL; core unit test for the band name.

## Rule 7: The web parent measures with a short stream that closes at once

### Examples

- proposed: "Web parent measures" — the web parent with the setting on opens a microphone stream with echo cancellation, noise suppression and gain control off at the alert start, reads about 1 000 ms, stops every track, and the core gets the frames.
- proposed: "Web permission refused" (failure) — the browser refuses or has no stream: fixed start level.
- proposed: "Permission asked at the switch" — the browser permission prompt appears only when the parent turns the setting on (a user gesture), never when an alert arrives.

### Questions

- OPEN Q13 Is a persistent browser microphone grant acceptable for the web parent (talk-back S5 prefers one-time)? Recommendation: ask for it only at the switch, accept what the browser gives, fall back otherwise.

### Seam

Vitest (driver with a fake stream), Playwright with a fake media device. Does not catch: autoplay and background-tab throttling in real browsers.
