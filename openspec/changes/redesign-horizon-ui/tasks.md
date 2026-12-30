# Tasks

These are briefs for the `implementer` sub-agent.

- **Layer rules:** everything lives in the UI layer (`apps/android/app` UI and theme, `apps/web/src/lib/ui` and screens) plus `docs/brand`, `apps/site` and `locales/`. No change to `ui-contract`, `platform`, `core-bindings`, the Rust crates or the protocol. If a slice seems to need a new contract field, stop and report.
- **Behaviour is frozen:** alerts, Quiet, the child states, gentle start, link levels, automatic start and all their copy stay as built. This change moves and restyles controls; it never changes what one does.
- **Slice workflow:** each slice starts with a red test at the seam named below, carrying `// spec: <capability>/<scenario-slug>`; the implementer stops after red, the planner confirms it fails for the missing behaviour. A slice ends with a commit with the test green, after `just test-affected` and `just code-health --changed`.
- **Copy** lives only in `locales/*.json` (en master, machine translations for the other 19). Safety colours come only from `SafetyColors` / `--safety-*`. Stable `testTag` ids, never copy text. Screenshot baselines are recorded only in the pinned build image, once per slice.
- **Mockup:** the private design canvas, page "Finales Mockup", is a visual reference; where it and a spec scenario differ, the scenario wins.

## 0. Preparation

- [x] 0.1 Check that Bricolage Grotesque and Atkinson Hyperlegible Next are under the SIL Open Font License and offer tabular numerals; record source, version and licence in `apps/web/src/assets/fonts/README.md`. If the headline face has no tabular numerals, counters use the body face (design D2). Verify: the README names both families with licence and the numeral finding.
- [x] 0.2 Run the Critical Reviewer on the two `connection-status` changes (connected bar as a line, level 1 tint) and answer every `CRITICAL` and `IMPORTANT` finding in `design.md`. Verify: the review and the answers are in the change folder (`review-critical.md`, example map "Answers to the Critical Review").

## 1. Slice: Dusk uses the Horizont tokens

Scenarios: `ui-appearance/dusk-tokens`, `ui-appearance/horizont-hues-keep-away-from-safety-hues`, `ui-appearance/a-scheme-colour-near-info-blue-failure`

- [x] 1.1 Red: extend the Android token test and the web token test (Vitest on `theme.css`) with the three scenarios; the failure case feeds a colour of hue 200° into the check.
- [x] 1.2 Green: map the tokens of design D1 onto the Material slots in `Theme.kt` and the CSS variables in `theme.css`; derive Day from the same roles within the contrast floors; retire the teal `tertiary`. Add one test that compares the Kotlin and the CSS values, or generate both from one source, whichever is smaller.
- [x] 1.3 Re-record the screenshot baselines in the build image and commit with the tests green.

## 2. Slice: two bundled typefaces

Scenarios: `ui-appearance/headline-and-running-text`, `ui-appearance/script-the-typefaces-do-not-cover-failure`, `ui-appearance/web-client-offline`

- [x] 2.1 Red: a JVM resource test that the two families are bundled and Plus Jakarta Sans is gone; extend `apps/e2e/tests/33-web-font.spec.ts` for both families and the no-third-party request check; a snapshot in Japanese for the fallback.
- [x] 2.2 Green: add the font files to `res/font` and `apps/web/src/assets/fonts`, wire the type scale (headline and counter face, body face, tabular numerals), remove Plus Jakarta Sans. Report the APK size delta in the PR.
- [x] 2.3 Re-record baselines and commit with the tests green.

## 3. Slice: the connected bar is a line

Scenarios: `connection-status/normal-night`, `connection-status/green-in-every-scheme`, `connection-status/not-connected-keeps-the-filled-bar-failure`, `ui-appearance/green-bar-at-night`, `connection-status/poor-quality-while-connected`, `connection-status/slow-link`, `connection-status/other-parent-leaves`

- [x] 3.1 Red: Roborazzi snapshots and a Compose test of the bar in Dusk, Day and night mode (no frame and fill when connected, the fixed green on the symbol), plus the filled orange bar at 25 s; Vitest for the web bar classes.
- [x] 3.2 Green: restyle `StatusBar` in both clients; only the connected state changes.
- [x] 3.3 Commit with the tests green.

## 4. Slice: level 1 tints the monitor

Scenarios: `connection-status/outage-reaches-level-1`, `connection-status/outage-reaches-level-2`, `connection-status/level-1-at-night-failure`, `connection-status/link-back-during-level-1`, `connection-status/never-connected-in-this-run`, `connection-status/quiet-runs-when-level-1-starts`, `connection-status/tinted-monitor-next-to-the-battery-alert-failure`

- [x] 4.1 Red: acceptance DSL tests that drive the link to 25 s, 70 s and back at 40 s and read what the monitor model shows (add the verbs to `openspec/glossary/connection-status.md` and its `Acceptance` file); a Compose test for the palette in night mode; Vitest for the web view model.
- [x] 4.2 Green: add the warning monitor palette to the safety tokens (outside the schemes), the framed headline with the outage time, the dimmed Listen and Talk; add the copy keys for the headline in `locales/`. No sound, no vibration, no change to level 2.
- [x] 4.3 Web: the same in the Svelte parent screen. Commit with the tests green.

## 5. Slice: state words, sound strip and the fixed dock

Scenarios: `ui-appearance/quiet-night`, `ui-appearance/sound-above-the-alarm-line`, `ui-appearance/no-level-data-failure`, `ui-appearance/calm-monitor-dock`, `ui-appearance/dock-during-a-noise-alert`, `ui-appearance/dock-while-quiet-runs`, `ui-appearance/dock-at-200-text-failure`, `ui-appearance/stop-and-more-keep-their-own-places`, `ui-appearance/microphone-hears-nothing-under-the-new-headline-failure`

- [x] 5.1 Red: a Compose test that compares the bounds of the test tags of Listen, Talk and Quiet on the calm monitor, during a noise alert, while Quiet runs and at font scale 2.0; snapshots of the strip with fixed data (quiet, above the line, no data); Vitest for the strip's path builder.
- [x] 5.2 Green: restyle `SoundStrip` (full width, floor fill, labelled dashed line, filled shape above the line) and the monitor headline; rebuild the dock so the three controls keep their bounds; the child-state controls stay where they are; "Stop monitoring" stays an outlined button under Quiet and More moves to a button at the end of the status bar (monitor only).
- [x] 5.3 Web: the same strip and dock in the Svelte parent screen, with a Playwright bounds check. Commit with the tests green.

## 6. Slice: two-column monitor in a wide browser window

Scenarios: `web-client/wide-window`, `web-client/narrow-window`, `web-client/sound-gate-in-a-wide-window-failure`

- [x] 6.1 Red: Playwright at 1280 px and 800 px viewports (column positions, the right column 320 px, the gate covering both columns).
- [x] 6.2 Green: the layout in `screens.css` and the parent screen from 960 px.
- [x] 6.3 Commit with the tests green.

## 7. Slice: start button on the baby role card

Scenarios: `device-setup/baby-only-device`, `device-setup/both-roles-with-the-parent-card-first`, `device-setup/microphone-missing-on-the-baby-card-failure`, `device-setup/no-parent-device-paired-failure`

- [x] 7.1 Check first, read only: that starting the baby role with one pairing serves every saved parent device the same way (`RoleHomeScreens.kt`, the controller's start call, `multi-parent-pairings`). If it does not, stop and report before building the button.
- [x] 7.2 Red: an acceptance DSL test that the button starts the baby role exactly as the row of the last used parent device does; a Compose test for the button on both Home variants.
- [x] 7.3 Green: the button in `HomeRoleCard.kt` with its copy key and test tag; nothing else on Home changes. Web: the same button on the saved baby row.
- [x] 7.4 Commit with the tests green.

## 8. Slice: permissions one by one

Scenarios: `device-setup/allow-all` (the kept title; it now asserts that the button is gone), `device-setup/one-row-at-a-time`, `device-setup/continue-with-rows-open-failure`

- [x] 8.1 Red: Compose tests of `PermissionsScreen` with a fake permission state: no control with the tag `permissions_allow_all`, a count line "2 of 6 allowed", one row opening only its own request, and Continue with four rows open.
- [x] 8.2 Green: remove "Allow all" and its sequence, add the count line and its copy key, keep the six rows, the order before the role choice and "Later". Remove the unused copy key from every locale.
- [x] 8.3 Commit with the tests green.

## 9. Slice: Settings symbols and the brand mark

Scenarios: `ui-appearance/parent-settings-list`, `ui-appearance/mark-outside-the-app`, `ui-appearance/mark-in-the-app`

- [x] 9.1 Red: a snapshot and a Compose test of the Settings list (a symbol of at least 20 dp per row, order unchanged); a test that the generated brand assets match their sources; a snapshot of Home and the role screen with the mark at 28 dp and of the monitor without it.
- [x] 9.2 Green: leading symbols in `SettingsOverview.kt` and the web settings rows; variant A in `docs/brand/src` (design D7) and every asset regenerated from it (launcher, monochrome, notification, PWA, favicon, splash, `apps/site`); the mark on Home and the role screen.
- [x] 9.3 Update `docs/technical/ui-design.md` and `docs/brand/palette.md` to the new tokens, typefaces and mark. Commit with the tests green.

## 10. Closing checks

- [x] 10.1 `just spec-check` passes with every scenario marked.
- [x] 10.2 `just mutants` (no Rust change is expected; report the result or the skip). Skipped: the change touches no Rust.
- [x] 10.3 Run the `059-design-atdd` alignment review and fix what it finds. No CRITICAL finding; wording fixed in the specs, proposal, design and example map. Scenarios carried over from MODIFIED requirements without a task of their own rest on their existing guard tests.
- [x] 10.4 `just lint` and `just test` pass; say plainly which tasks printed SKIPPED. Passed locally on 2026-12-31; no task printed SKIPPED.

## Workflow follow-up

- Hardware check by the owner on one phone at night: the tinted level 1 monitor and the connected line are easy to tell apart from across the room.
- Archive the change with `/openspec-archive-change` after the PR is merged.
