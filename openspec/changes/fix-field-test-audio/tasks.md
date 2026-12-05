## 0. Coordination

- [ ] 0.1 Rebase onto `rework-noise-alerting` once it merges before groups 2 and 3 (`ParentModel.kt`, `UiContract.kt`, `parent-model.ts`); edit only `onHeartbeat`, `meter` and the new `levelKnown` field.
- [ ] 0.2 Remove "no capture buffers for `mic_silent` (30 s)" from `quiet-link-no-rtp` task 1.4 and its `audio-monitoring` delta when this change is applied (task 1.2 delivers it).
- [ ] 0.3 Archive `add-talk-back` before this change; `talk-back` is ADDED here and only exists after that.
- [x] 0.4 Owner confirms the examples in `example-map.md` (replace `proposed` with `confirmed`).

## 1. Core: a stale level is never sent

- [x] 1.1 Red then green: rms absent at 3 s without buffers, 2.9 s carries it, boundary at 3.0 s. Seam: core. spec: audio-monitoring/capture-stops-after-a-quiet-start, spec: audio-monitoring/a-gap-under-3-s-is-not-stale
- [x] 1.2 Red then green: `mic_silent` at 30 s without buffers (also never any buffer), cleared by a returning buffer, talk pause unaffected. Add `gs-scenario` "capture stops while quiet"; bless traces by hand. Seam: core. spec: audio-monitoring/buffers-return, spec: audio-monitoring/no-buffer-ever-arrives, spec: audio-monitoring/talk-pause-is-not-a-stale-microphone

## 2. Android parent: unknown level

- [ ] 2.1 Red then green: `levelKnown` false on a heartbeat without rms and after 12 s, not while talking, "All quiet since" hidden; strip draws the no-sound look; new locale key. Seam: platform and UI. spec: audio-monitoring/heartbeat-without-a-level, spec: audio-monitoring/level-comes-back, spec: audio-monitoring/heartbeat-missing-for-12-s, spec: audio-monitoring/own-talk-keeps-the-strip, spec: audio-monitoring/unknown-level-is-not-all-quiet

## 3. Web parent: unknown level

- [ ] 3.1 Red then green: same behaviour in `parent-model.ts` and `SoundStrip.svelte`. Seam: web (Vitest). spec: audio-monitoring/web-shows-an-unknown-level

## 4. Android Settings navigation

- [ ] 4.1 Red then green: close the overlay on monitoring end and reset the page. Seam: UI. spec: device-setup/monitoring-ends-under-settings
- [ ] 4.2 Red then green: Back after the Open-at-start link returns Home; Back inside Settings and from the tone picker unchanged. Seam: UI. spec: device-setup/back-after-the-open-at-start-link, spec: device-setup/back-inside-settings-is-unchanged, spec: device-setup/alarm-tone-picker-returns-to-settings

## 5. Web settings navigation

- [ ] 5.1 Test that monitoring ending on `/settings` goes Home; fix if red. Seam: web. spec: device-setup/web-monitoring-ends-under-settings

## 6. Gear glyph

- [x] 6.1 Red then green: draw the 8-tooth gear from a pure geometry function. Seam: UI (JVM). spec: ui-appearance/gear-is-not-the-sun
- [ ] 6.2 Guard: web `settings` path differs from `sun`. Seam: web. spec: ui-appearance/web-gear-stays-a-gear

## 7. Battery glyph

- [x] 7.1 Red then green: battery symbol before the percent in Android `StatusBar.kt`. Seam: UI. spec: connection-status/connected-with-battery, spec: connection-status/charging, spec: connection-status/battery-reading-unknown
- [x] 7.2 Same in web `StatusBar.svelte`. Seam: web. spec: connection-status/web-shows-the-same-battery

## 8. After-talk listening

- [ ] 8.1 Core guard (expected green): a 12 s hold ends at release, listen starts there. Seam: core. spec: talk-back/hold-12-s
- [x] 8.2 Red then green: Android tile reads "Listening · {seconds} s" after release, press during listen talks again, no countdown when already listening, keep-listening. Seam: platform and UI. spec: talk-back/hold-5-s, spec: talk-back/talk-again-while-listening, spec: talk-back/parent-was-already-listening, spec: talk-back/keep-listening
- [x] 8.3 Same on web. Seam: web. spec: talk-back/web-shows-after-talk-listening

## 9. Close

- [ ] 9.1 `just gen` for the new keys; typos; mutation run on the changed core code (`just mutants`, zero survivors).
- [ ] 9.2 `just spec-check`, `openspec validate fix-field-test-audio --strict`, full `just lint` and `just test`; archive.
