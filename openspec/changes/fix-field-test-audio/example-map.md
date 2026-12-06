# Example map

Source: field test of 2026-12-05 and the static reports behind it (level freeze, talk-back, connected and mute, UX concept). Every example below was confirmed by the owner on 2026-12-05. No question is left open in this file (`just spec-check` fails on an open `- [ ]`); the choices the owner must make are listed in `design.md` under "Decisions for the owner". Wording: the app hears noise and level only; examples never say why.

Seams: core = Rust unit tests in `crates/guardedsleep-core/src/link` and `gs-scenario` files; platform = `ParentModelTest` JVM tests; UI = Compose/Robolectric and Vitest; web = Vitest and Playwright.

## Rule: A level that is not fresh is never sent — after 3 s without capture buffers the heartbeat carries no level, and after 30 s without buffers the microphone counts as silent

### Examples

- confirmed (owner 2026-12-05): "Capture stops after a quiet start" — buffers at 10 Hz until t = 60.0 s (last rms 0.0312), heartbeat at 60.0 s carries rms 0.0312; no buffer after 60.0 s; the heartbeat at 70.0 s carries no rms; `mic_silent` is still false at 89.9 s; at 90.0 s the baby sends a status with `mic_silent` true.
- confirmed (owner 2026-12-05): "Short gap is not stale" — buffers stop for 2.9 s and resume; a heartbeat inside the gap still carries the last rms; at exactly 3.0 s without a buffer the next heartbeat carries none (boundary: 3000 ms is stale).
- confirmed (owner 2026-12-05): "Buffers return" — after the `mic_silent` status at 90.0 s, a buffer with rms 0.02 arrives at 95.0 s: the baby sends `mic_silent` false in that step, and the next heartbeat carries rms 0.02.
- confirmed (owner 2026-12-05): "No buffer ever arrives" (failure) — monitoring starts at t = 0 and the capture never delivers: the heartbeats at 10 s and 20 s carry no rms, and at 30.0 s the baby sends `mic_silent` true.
- confirmed (owner 2026-12-05): "Talk pause is not a stale microphone" (guard) — during a parent's talk the heartbeats carry no rms as today, buffers keep arriving, and `mic_silent` stays false.
- confirmed (planner 2026-12-06, owner review pending): "Outage is not a silent microphone" (guard) — the link is live with buffers, an outage of 60 s follows in which the capture delivers nothing, the connection is trusted again and the first buffer arrives 1 s later: the baby sends no `mic_silent` true around the reconnect; the 30 s count starts at the trusted connection. The same holds when the first parent connects 60 s after the baby started.

### Questions

None.

### Seam

core (unit tests with a fake clock through `Tick`, plus the `gs-scenario` "capture stops while quiet"; the sim already drives `AudioLevel`). Not caught: that the Android capture really stops in Doze (emulator gate, `quiet-link-no-rtp` group 5).

## Rule: Ending monitoring closes Settings and Back goes where the user came from

### Examples

- confirmed (owner 2026-12-05): "Monitoring ends under Settings" — a parent opens Settings from the monitor's gear and is on Settings > Connections; monitoring stops: the parent sees Home, and opening Settings later shows the overview, not Connections.
- confirmed (owner 2026-12-05): "Back after the Open-at-start link" — on Home the parent taps the "Open at start" line: Settings > Open at start opens; Back shows Home, not the Settings overview.
- confirmed (owner 2026-12-05): "Back inside Settings is unchanged" (guard) — Home, gear, Connections: Back shows the overview, Back again shows Home.
- confirmed (owner 2026-12-05): "Alarm tone picker returns to Settings" (guard) — Settings, Alarm tone, Back: the overview is shown.
- confirmed (owner 2026-12-05): "Web: monitoring ends under Settings" — the browser parent is on `/settings` while monitoring; it stops: the route is `/` (Home).

### Questions

None.

### Seam

Robolectric/Compose of `AppNavigator` with a fake controller; web Vitest on the router and `SettingsScreen`. Not caught: system back gesture animations.

## Rule: The settings gear is a gear and the sun is a sun

### Examples

- confirmed (owner 2026-12-05): "Gear is not the sun" (failure today) — the gear glyph has 8 teeth around a ring with a hub hole of radius 3 (viewBox 24); the sun glyph keeps 8 straight rays around a disc; the two draw different outlines (today both draw the same 8 rays).
- confirmed (owner 2026-12-05): "Web gear stays a gear" (guard) — the web `settings` glyph path differs from the web `sun` glyph path.

### Questions

None.

### Seam

UI: a JVM test on the glyph geometry (the gear built from a pure function of the tooth count) and a Vitest comparison of the two web glyph paths. Not caught: that it looks pretty at 24 dp (reviewed once by eye in the Roborazzi baseline).

## Rule: The baby's battery in the parent bar starts with a battery symbol

### Examples

- confirmed (owner 2026-12-05): "Connected 55%" — connected, battery 55 %, not charging: after the words, a battery symbol and "55%"; the spoken label stays "Baby device battery 55 percent".
- confirmed (owner 2026-12-05): "Charging" — battery 80 %, charging: the bolt, the battery symbol and "80%" in that order; the spoken label says charging.
- confirmed (owner 2026-12-05): "Reading unknown" (failure) — no battery reading, or the link is not connected: nothing is shown, no symbol and no percent.
- confirmed (owner 2026-12-05): "Web shows the same" — the browser parent bar has the same symbol, order and labels.

### Questions

None.

### Seam

UI: Compose/Robolectric tests on `StatusBar` with a faked state, Vitest on `StatusBar.svelte`.

## Rule: After a talk the screen says "listening", not "talking" — release ends sending at once, then the baby is heard for 10 s

### Examples

- confirmed (owner 2026-12-05): "Hold 5 s" — press at 0 s, granted at 1 s, release at 5.0 s: the talk ends with reason `released` at 5.0 s (not at 10 s or 11 s); at 5.0 s the tile leaves the speaking look and reads "Listening · 10 s", and counts 9, 8, ... to 0; at 15.0 s the tile reads "Hold to talk" again.
- confirmed (owner 2026-12-05): "Hold 12 s" (guard) — the grant allows 30 s: release at 12.0 s ends the talk at 12.0 s; the 10 s listen starts at 12.0 s.
- confirmed (owner 2026-12-05): "Talk again while listening" — pressing the tile at 7 s of the listen starts a new request: the listening look and countdown go, the tile shows the requesting look.
- confirmed (owner 2026-12-05): "Parent was already listening" (failure of the countdown) — the parent listens with the lock on and talks: after release no "Listening · {seconds} s" countdown shows, the tile reads "Hold to talk".
- confirmed (owner 2026-12-05): "Keep listening" — tapping the line "tap to keep listening" during the countdown makes listening permanent: the countdown disappears and the listen control reads on.
- confirmed (owner 2026-12-05): "Web shows the same" — the browser parent follows the same examples.

### Questions

None.

### Seam

core for the release timing (unit test and `gs-scenario` guard, expected green: the verification step of the request), platform (`TalkTracker` timing of the listen window) and UI (Compose `TalkTests`, Vitest) for the tile look. The JVM acceptance DSL cannot press talk yet, so the DSL is not used. Not caught: how the 10 s feels to a person, and whether the tile text is read aloud at the right moment (screen reader check in the hardware round).
