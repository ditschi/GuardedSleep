# Design

## Context

The noise gate (`noise/gate.rs`) turns loud only after a held stretch of loud samples (hold 3–15 s, default 5 s; pauses under 2 s keep the stretch). That filters knocks well but hides a child who is awake and moving. The heartbeat already carries an optional `loud` flag, so an optional flag is a known, backward-compatible pattern. The parent screen already has a calm status line ("All quiet since {time}").

## Goals / Non-Goals

**Goals:**

- A calm, energy-only signal "the room is active" on the parent screen.
- Knocks and single short sounds stay invisible.
- No new alarm path; the safety logic stays in the core.

**Non-Goals:**

- Telling crying from other sounds (sound categorisation is `IDEA`, Phase 3+, AGENTS.md §9).
- A setting to switch the line off (owner, Q5: only after experience from real nights).
- Activity in the missed-events report.

## Decisions

### D1 Measure: loud time in a sliding 60 s window

- Pros: one number, robust against knocks (600 ms of 6 000 ms), the window itself delays the "quiet again" switch by up to 60 s, so the line does not flicker; reuses the gate's sample-cover rule (≤ 1 000 ms per sample).
- Cons: one long cry also counts (it raises a noise alert anyway, which takes precedence).
- Recommendation: adopt; 60 s and 6 s (10 %) confirmed by the owner. Implemented in `noise/` next to the gate, fed from the same `on_audio_level`; a bounded buffer of (time, covered ms, loud) entries.

### D2 Transport: optional `active` heartbeat field

- Pros: backward compatible both ways (absent = false), no protocol version bump, no new message; the parent learns within one heartbeat interval.
- Cons: up to 10 s delay.
- Recommendation: adopt (owner Q3). Encoded only when true, like `loud`; parsed only from the baby.

### D3 Parent core passes the flag, the platform derives the line

- The core adds `active` to `PeerHeartbeat`; the platform models keep a `roomActiveSinceWallMs` (set on the first active heartbeat, cleared on an inactive heartbeat or when the link is not connected). Precedence (noise alert over activity over "All quiet") lives in the status model of each client, next to the existing "All quiet" logic.
- Recommendation: adopt; the core stays free of display decisions, and no safety logic depends on the flag.

## Discarded alternatives

- **Number of loud onsets per minute** (count of separate stretches): closer to "footsteps", but needs onset detection and a second tuning value; rejected for KISS.
- **Hysteresis with separate on/off thresholds:** the window already smooths; adds a value nobody can tune yet.
- **Extra heartbeat on a change:** faster, but more traffic and more code for a calm indicator (owner Q3).
- **A new `room_activity` DataChannel message:** clearer on the wire, but a new message type needs version handling; the optional field does the same.
- **Spectral cry detection:** out of scope by AGENTS.md §9.

## Risks / Trade-offs

- The values are guesses until real nights; they are constants in one place and easy to change.
- A noisy room (fan, white noise) above the threshold keeps the line on; the user already tunes the threshold for that.

## Critical review (Critical Reviewer perspective, 2026-12-02)

- Privacy: the flag reveals no more than the `rms` the heartbeat already carries, over DTLS only. No finding.
- Safety: the flag feeds no escalation, alert or noise event (scenario "Activity is no alarm" guards it). No finding.
- Protocol: an old parent ignores the unknown field (`protocol/data/parse.rs` reads fields by name and ignores others); an old baby never sends it. IMPORTANT: add a decode vector for a heartbeat with `active` and one without.
- Scope: one new catalogue key, not critical; no setting. No finding.

## ATDD alignment review (`059-design-atdd`, 2026-12-02)

Traceability of the 13 scenarios to tasks: the core scenarios map to slices 1–3, the display scenarios to slices 4 (Android) and 5 (web), the carried-over "Reconnected after the baby process restarted" to 4.3. Findings before refinement: F1 `Activity is no alarm` partial (core only; no platform check for sound, vibration, notification) and F2 `Activity ends with the link` partial (the platform clearing of the line was implemented in 4.2 but not verified). Refined in 4.1 and 5.1. No divergent task, no absent criterion. Outcome after refinement: ready.
