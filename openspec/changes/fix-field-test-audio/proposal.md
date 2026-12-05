# Proposal

## Why

The first two-phone field test (2026-12-05) and a static read of the code found five defects that the parent notices at night, none of them in the alert chain:

1. **The level freezes while the status stays green.** The baby core has no watchdog on the last audio buffer. When capture stops, `gate.last_rms` keeps its last value, every heartbeat re-sends it as if it were fresh, and `mic_silent` never fires because it is fed only by buffers that no longer come. The parent then turns a heartbeat without `rms` into `0.0` (flat, calm bars). A parent sees "quiet" where the monitor knows nothing.
2. **Settings stays open when monitoring ends**, and Back after the "Open at start" link on Home lands in the Settings overview instead of Home.
3. **The settings gear is drawn as a sun** (same eight rays), on Android.
4. **"Connected 55%" is unclear** without a battery symbol before the percent.
5. **Hold to talk seemed to last a fixed 10 s.** The release path is correct end to end; the likely cause is the 10 s listen the core starts after every talk, which the screen does not tell apart from sending.

All five are small, but 1 is a safety-relevant honesty gap (a silent monitor drawn as a quiet room) and the others cost trust in the first minutes of use.

## What Changes

- **Core: a level that is not fresh is never sent.** The baby core sends the heartbeat without `rms` when no capture buffer arrived for 3 s, and raises `mic_silent` after 30 s without buffers (the same 30 s as digital silence). Buffers coming back clear it. Time comes from the platform tick; no clock in the core.
- **Parent: unknown is not zero.** A heartbeat without `rms`, or no heartbeat for 12 s while no audio streams, makes the level "unknown": the sound strip shows the existing no-sound look instead of flat bars (Android and web). The strip is unchanged during the parent's own talk.
- **Settings navigation (Android, web check):** ending monitoring closes Settings and shows Home; Back after the Open-at-start link on Home returns to Home; Back inside Settings is unchanged.
- **Gear glyph:** a real eight-tooth gear on Android; the web gear already is one, a test keeps it distinct from the sun.
- **Battery glyph** before the baby's percent in the parent status bar, with the charging bolt before it as today (Android and web).
- **After-talk listening is shown apart from sending:** on release the talk tile leaves the speaking look at once, and during the 10 s listen the tile reads "Listening · {seconds} s" with the listening look (Android and web). The core behaviour (release ends sending, then 10 s listen) is already specified and gets a guard test.

Out of scope, with the owner:

- Mute defects A to E and the "We don't know what happened at ..." card: `rework-noise-alerting` (being built; it rewrites `ParentModel.kt` and `ParentMonitorBanners.kt`). This change edits only `onHeartbeat` and `meter` in `ParentModel.kt` and a new `levelKnown` field; shared files are rebased after it lands (tasks 0.1).
- The baby showing "connected" without a parent, and liveness bound to a fresh heartbeat: `quiet-link-no-rtp`.
- Talk-back audibility (no sound at the baby): `alpha-field-test-feedback` task 7.2 (needs logcat).
- Level transfer cadence (one sample per 10 s heartbeat, held 12 s, "staircase" bars): a later change, owner decision A/B/C pending.
- The alert-style chip toggle, start warning tone, pause/resume wording, status bar colours: the menu rework, not this change.

Overlap with `quiet-link-no-rtp`: its `audio-monitoring` delta and task 1.4 already say "`mic_silent` also when no capture buffers arrive for 30 s". This change delivers that core part first, as a narrow earlier slice (same 30 s, same wording), and adds what that change does not have: the heartbeat without `rms` after 3 s and the parent showing "unknown". `quiet-link-no-rtp` task 1.4 loses its "no capture buffers" item when this change archives (task 0.2); its platform work (capture keeps running while detached) is untouched.

Persona impact (`docs/concept/personas.md`): serves every parent at night (a monitor that cannot hear says so instead of drawing calm bars), first-time parents (a gear that looks like Settings, a battery that looks like a battery), grandparents (what the 10 s after a talk is).

## Capabilities

### New Capabilities

### Modified Capabilities

- `audio-monitoring`: a stale level is never reported; the parent shows an unknown level apart from silence.
- `device-setup`: ending monitoring closes Settings; Back after the Open-at-start link returns to Home.
- `connection-status`: the baby's battery in the parent bar has a battery symbol.
- `ui-appearance`: the settings gear and the sun are different symbols.
- `talk-back`: after-talk listening is shown apart from sending. (`talk-back` is not a main spec yet: it comes with `add-talk-back`, which archives first, tasks 0.3.)

## Impact

`crates/guardedsleep-core` (`link/audio.rs`, `link/housekeeping.rs`, `link/constants.rs`, tests, one sim scenario, traces by reviewed bless; no protocol field changes, `rms` and `mic_silent` are already optional), `apps/android` (`platform` `ParentModel.kt`, `ui-contract` `UiContract.kt`, `app` `Entry.kt`, `Glyphs.kt`, `StatusBar.kt`, `SoundStrip.kt`, `TalkTile.kt`), `apps/web` (`parent-model.ts`, `SoundStrip.svelte`, `StatusBar.svelte`, talk tile, settings route), `locales/*.json` (new keys, 19 `machineTranslated`), Compose and Vitest tests. `ffi` and `wasm` API snapshots do not change. Tier T0, before the next field test.
