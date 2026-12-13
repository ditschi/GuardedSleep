# Example map

Owner decisions on 2026-12-13 (chat):

- The hold gets 1 s and 2 s next to 3/5/10/15 s.
- The tail is a baby-device setting next to threshold and hold, minimum 5 s, restarted by each new loud sample.
- Update 2026-12-13 (owner): the tail minimum is 2 s (shown as "short"), choices 2, 5, 10, 15, 30, 60 s, default 15 s. No prohibitions beyond the core's ranges: a risky value shows a warning (hold 1 s: "more alerts"). The 3 min cap stays.
- Definition, once: audio ends at the last loud sample plus max(tail, 2 s release). A tail of 2 s is today's behaviour. The tail never changes gate changes or alerts.
- The former open questions are answered with the agent's recommendations (below, ticked); the owner confirmed the examples on 2026-12-13.

**The owner confirmed every example below on 2026-12-13**, with the recommended answers to the questions. The copy wording is decided during implementation (locales slice).

Terms (to add to `openspec/glossary/audio-monitoring.md` once confirmed):

- **loud sample:** a level sample at or above the threshold.
- **audio tail:** time after the last loud sample during which the microphone path stays open; never shorter than the 2 s release, so 2 s equals today's behaviour.
- **tail cap:** the longest the tail may keep the path open after the gate was last loud.

## Rule: The noise hold can be set to 1, 2, 3, 5, 10 or 15 seconds.

### Examples

- confirmed (owner 2026-12-13): Hold 1 s, a 1.2 s cry (one sample past the hold, 100 ms grid) at level 0.3 over threshold 0.1 with samples every 100 ms: the gate turns loud at 1.0 s after the first sample (stretch 1.0 s, loud samples cover the whole last second) and the parent gets one noise event.
- confirmed (owner 2026-12-13): Hold 1 s, a single cough of 0.8 s above the threshold: the gate stays quiet, no alert, no audio.
- confirmed (owner 2026-12-13): Hold 1 s, two knocks of 0.2 s one second apart (loud samples cover 0.4 s of the last second): no alert, because coverage is below half.
- confirmed (owner 2026-12-13): Hold 2 s, crying for 1.5 s then silence: no alert; crying for 2.1 s: alert (one sample past the hold, 100 ms grid; a cry that ends exactly at the hold has no sample after it).
- confirmed (owner 2026-12-13): A fresh install shows hold 5 s; the six choices are 1, 2, 3, 5, 10 and 15 s.
- confirmed (owner 2026-12-13): Selecting hold 1 s shows the hint "more alerts" and is accepted; hold 2 s shows no hint.
- confirmed (owner 2026-12-13) (failure guard): The user changes the hold from 5 s to 1 s while the room is quiet: no alert fires from the change alone.

### Questions

- [x] Offer 1 s? Yes, with the hint "more alerts"; the default stays 5 s.

### Seam

Rust simulation (`gs-scenario`) for the gate at hold 1 s and 2 s; Kotlin acceptance DSL for the choice list on Android; Vitest for the web choice list. Not caught: the real-room false alarm rate, which is a field question.

## Rule: After the last loud sample of a loud gate, audio keeps streaming for the audio tail, and every new loud sample restarts the tail.

### Examples

- confirmed (owner 2026-12-13): Tail 15 s, hold 5 s. The child cries from 0 s to 20 s, the gate turns loud at 5 s, the last loud sample is at 20.0 s. Audio streams until 35.0 s, then the sender detaches. The gate turns quiet at 22 s, as today, and ends the noisy stretch there.
- confirmed (owner 2026-12-13): Same setting; a whimper of 0.3 s at 30 s (shorter than the hold, no alert) restarts the tail: audio streams until 45.3 s.
- confirmed (owner 2026-12-13): Tail 15 s, the room was quiet, a single cough of 0.8 s at 10 s: no gate change, no audio, no tail (the tail only runs behind a gate that went loud).
- confirmed (owner 2026-12-13): Tail 2 s ("short", the minimum): the last loud sample at 20.0 s, audio ends with the gate going quiet at about 22.0 s, identical to today; the next gate change still starts audio within 250 ms.
- confirmed (owner 2026-12-13): Tail 5 s: the last loud sample at 20.0 s, audio ends at 25.0 s.
- confirmed (owner 2026-12-13) (property): The same samples with tail 2 s and tail 60 s give identical gate changes and noise events; only the open time of the path differs.
- confirmed (owner 2026-12-13): A sound returns inside the tail and lasts the hold: the gate turns loud again (a gate change and a new `noise_alert` as today; the parent's event lifecycle decides whether it continues the event); the tail restarts behind that sound's last loud sample.
- confirmed (owner 2026-12-13) (failure guard): The parent taps Listen during the tail; the tail ends at its time; audio keeps flowing because the parent is listening.

### Questions

- [x] Tail behind sounds that never passed the hold? No: a quiet night still sends no RTP and a cough under 1 s causes no audio.
- [x] Does the parent play tail audio unchanged? Yes, no parent change.

### Seam

Rust simulation (`gs-scenario`) plus a core unit test and a proptest property: the microphone path is open iff the gate is loud, the tail runs, the parent listens or a probe runs, and the link is verified. Not caught: the platform's RTP attach and detach latency (emulator gate).

## Rule: The audio tail is a baby setting with the choices 2 ("short"), 5, 10, 15, 30 and 60 seconds, default 15 seconds.

### Examples

- confirmed (owner 2026-12-13): A fresh install shows the tail as 15 s.
- confirmed (owner 2026-12-13): The user picks 30 s on the baby device; after an app restart the baby unit still uses 30 s.
- confirmed (owner 2026-12-13): There is no choice below 2 s; a stored value of 1 s is raised to 2 s on load, and a core input of 1 s is rejected like an out-of-range hold today.
- confirmed (owner 2026-12-13): The "short" choice (2 s) says audio ends about 2 s after the sound; no choice is forbidden, a risky one only shows a hint.
- confirmed (owner 2026-12-13): The parent device shows no tail setting and cannot change it; the tail value never travels in a message.

### Questions

- [x] Choice list and default: 2 ("short"), 5, 10, 15, 30, 60 s, default 15 s (owner, 2026-12-13).
- [x] Is the tail synced to the parents? Not in this change (the remote setting is the separate follow-up `parent-adjusts-sensitivity`).
- [x] Copy: label "Keep listening after a sound" with one plain sentence of help. Decided in the locales slice.

### Seam

Kotlin acceptance DSL (baby settings model, store and `LinkConfigFactory`); Vitest for the web store; Rust unit test for the range check. Not caught: the look of the control (Roborazzi baseline recorded in the pinned image).

## Rule: Tail audio ends at most 3 minutes after the gate was last loud, however often sounds restart it.

### Examples

- confirmed (owner 2026-12-13): Tail 60 s, the gate turned quiet at 100 s, and a short sound every 30 s restarts the tail. Audio streams until 100 s + 3 min = 280 s and stops, although a sound came at 270 s. The gate and the parent's alerts are unaffected.
- confirmed (owner 2026-12-13): At 280 s the cap closes the path; a short sound at 290 s does not reopen it; a sound that lasts the hold turns the gate loud and starts a new audio run with a new alert.
- confirmed (owner 2026-12-13): The gate stays loud for 10 min (a long cry): audio streams the whole time, because the cap counts only tail time behind a quiet gate.
- confirmed (owner 2026-12-13) (failure guard): At the cap the parent is listening (Listen, up to 60 min): audio keeps flowing for the listen; only the tail stops holding the path open.

### Questions

- [x] The cap stays at 3 min after the gate turned quiet; a loud gate is never cut (owner, 2026-12-13).

### Seam

Rust simulation with the clock advanced in steps; a unit test at the 3 min boundary (179 999 ms and 180 000 ms). Not caught: nothing platform specific.

## Rule: Pause, talk and the web baby keep their rules, and a setting change applies live.

### Examples

- confirmed (owner 2026-12-13): Noise alerts are paused on the parent (Pause) while the tail runs: the baby streams the tail as it streams a loud gate today; the pause decides alerts on the parent only (`parent-alerts` is not changed).
- confirmed (owner 2026-12-13): A talk's noise pause starts during the tail: the level goes to the playback check only, so no loud sample restarts the tail; the tail keeps counting and may end during the talk; after the talk's 2 s tail the gate and the tail start fresh.
- confirmed (owner 2026-12-13): A web baby (single) with tail 15 s behaves like the Android baby: same core, same rules; the setting is in the web settings list.
- confirmed (owner 2026-12-13): The user changes the tail from 15 s to 5 s 8 s after the last loud sample: the path closes at once (8 s is past 5 s). Changing from 5 s to 30 s at 8 s lets it run to 30 s after the last loud sample. Setting 2 s at 1 s after the last loud sample changes nothing yet: the 2 s release still holds the path.
- confirmed (owner 2026-12-13): A hub baby with two parents: one shared tail for both links, started by the shared gate.
- confirmed (owner 2026-12-13) (failure guard): Changing the tail while quiet fires no alert and opens no audio.

### Questions

- [x] A shorter tail set mid-tail closes the path at once (never earlier than the 2 s release).
- [x] One shared tail for the hub: yes.

### Seam

Rust simulation for pause, talk and the hub; Vitest for the web settings; Kotlin acceptance DSL for the setting change at the controller. Not caught: Doze and foreground-service behaviour of the longer-open path (emulator gate).
