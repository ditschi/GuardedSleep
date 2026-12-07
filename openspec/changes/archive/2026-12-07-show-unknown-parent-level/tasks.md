## 0. Coordination

- [x] 0.1 (verified on origin/main (93095dcd)) Start after `rework-noise-alerting` merges; it rewrites `ParentModel.kt`, `UiContract.kt`, `parent-model.ts`. Edit only `onHeartbeat`, `meter` and the new `levelKnown` field.
- [x] 0.2 Archive `fix-field-test-audio` first (it ADDS the `audio-monitoring` requirement "A stale level is never reported" this change builds on). Deferred to archive time: fix-field-test-audio archives first.

## 1. Android parent: unknown level

- [x] 1.1 Red then green: `levelKnown` false on a heartbeat without rms and after 12 s, not while talking, "All quiet since" hidden; strip draws the no-sound look; reuses the no-sound look and its text (planner decision 57). Seam: platform and UI. spec: audio-monitoring/heartbeat-without-a-level, spec: audio-monitoring/level-comes-back, spec: audio-monitoring/heartbeat-missing-for-12-s, spec: audio-monitoring/own-talk-keeps-the-strip, spec: audio-monitoring/unknown-level-is-not-all-quiet
- [x] 1.2 Guard (built behaviour, no red stop): before the first heartbeat the level is unknown on Android and web. Seam: platform (`ParentModelTest`) and web (Vitest). spec: audio-monitoring/before-the-first-heartbeat

## 2. Web parent: unknown level

- [x] 2.1 Red then green: same behaviour in `parent-model.ts` and `SoundStrip.svelte`. Seam: web (Vitest). spec: audio-monitoring/web-shows-an-unknown-level

## 3. Close

- [x] 3.1 `just spec-check`, `openspec validate show-unknown-parent-level --strict`, full `just lint` and `just test`; archive.
