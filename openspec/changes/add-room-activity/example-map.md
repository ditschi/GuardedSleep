# Example map

Owner confirmed every example on 2026-12-02.

Facts: the baby core receives an RMS sample about every 100 ms (`LinkInput::AudioLevel`); one sample covers the time since the previous one, at most 1 000 ms (`noise::MAX_SAMPLE_COVER`), like in the noise gate. The heartbeat already carries the optional `loud` flag (absent = false).

## Rule: Room activity on the baby (A1) — the room is active while at least 6 000 ms of the last 60 000 ms were loud, at the noise-gate threshold

### Examples

- confirmed: "Two knocks against the cot" — two loud stretches of 300 ms each within 60 s (600 ms loud): not active.
- confirmed: "Child walks around" — 6 000 ms loud within the last 60 000 ms, spread over many short sounds: active; 5 900 ms: not active.
- confirmed: "Room quiet again" — last loud sample at L: active ends as soon as the window holds less than 6 000 ms loud, at the latest at L + 60 000 ms.
- confirmed: "Threshold changed" — a new threshold counts from the next sample; the change alone never switches activity or raises anything.
- confirmed: "Sample gap counts as quiet" (failure) — no samples (restart, talk pause): the gap counts as quiet; a sample covers at most 1 000 ms.

### Questions

- [x] Q1 60 s window, 6 s loud, same threshold as the noise gate? Owner: yes.
- [x] Q2 E1–E5? Owner: yes.

### Seam

Core (`noise` unit tests, `link_pair.rs`).

## Rule: Transport and parent core (A2) — the baby heartbeat carries `active: true` while the room is active; the parent core reports it with `PeerHeartbeat`; a lost link is not active

### Examples

- confirmed: "Activity reaches the parent" — the baby room is active: its next heartbeat carries `active: true`, the parent core emits `PeerHeartbeat{active: true}`; no extra heartbeat on a change, so the parent learns it within one heartbeat interval (10 s).
- confirmed: "Activity ends with the link" — the parent loses the link while the room was active: the parent no longer reports the room active (next `PeerHeartbeat` only after recovery, from the baby's current state).
- confirmed: "Parent heartbeat with active is ignored" (failure) — a heartbeat with `active: true` from a parent to the baby has no effect.

### Questions

- [x] Q3 up to 10 s delay, no extra heartbeat? Owner: yes.

### Seam

Core (`link_pair.rs`), protocol vectors.

## Rule: Parent display (A3) — a calm line "Activity in the room since {time}" replaces "All quiet since {time}" while the room is active; never sound, vibration, notification, escalation or safety colours

### Examples

- confirmed: "Parent sees room activity" — room active: the parent screen shows "Activity in the room since {time}" (test id `room_activity`) instead of "All quiet since"; no sound, no vibration, no notification, normal colours.
- confirmed: "Noise alert takes precedence" — a noise alert runs: the alert shows, not the activity line; after the alert, with the room still active, the activity line returns.
- confirmed: "Activity is no alarm" — activity starts no escalation, does not extend a noise event and is not in the missed-events report.
- confirmed: "Baby shows nothing" — the baby device shows no activity line.

### Questions

- [x] Q4 E1–E4? Owner: yes.
- [x] Q5 a switch to turn the line off? Owner: no, not before experience from real nights.

### Seam

Core (escalation guard), Android acceptance DSL over `TestPhones` plus Compose test by test id, web Vitest and Playwright.
