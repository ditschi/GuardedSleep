# Tasks

Briefs for the `implementer` sub-agent. Every slice starts with a red acceptance test at the seam of the example map, carrying the marker `spec: <capability>/<scenario-slug>` (the scenario title in kebab case). The implementer stops after the red test; the planner confirms a solid red before the implementation starts (AGENTS.md section 10). A slice ends with a commit with the test green. After each slice run `just test-affected` and `just code-health --changed`. Layer rules: `platform` executes and stores; `app` renders `ui-contract` models only and never imports binding types; no core, relay or protocol change; copy only in `locales/*.json` (new keys in all locales, `machineTranslated`; critical keys also in `locales/critical.json`); safety colours only from `SafetyColors` / `--safety-*`; stable snake_case ids (design "Test ids", shared by Android and web). Never hand-edit screenshot baselines. Each slice lists its Android and its web part; where the web has no surface, the slice says so.

## 0. Prerequisites (planner)

- [ ] 0.1 `alpha-field-test-feedback` and `manage-saved-connections` are archived or merged to `main`; rebase this branch onto `origin/main`. Verify: `openspec validate --all --strict --no-interactive` shows no "Archive would refuse" for this change.
- [ ] 0.2 Coordinate with `rework-noise-alerting` (PR #152): no edit of `ParentModel.kt` or `ParentMonitorBanners.kt` here; the More sheet edit is only the removal of the Settings row and the night choice. Coordinate with `fix-field-test-audio`: delete its scenario "Back after the Open-at-start link" when the link goes. Verify: the rebase shows no conflicts in those files.
- [x] 0.3 The owner answered Q1-Q7 on 2026-12-05 (design "Owner answers"); the example map is updated. Verify: no `proposed` example left.
- [ ] 0.4 The Critical Reviewer runs round 2 on the answers. Verify: answers recorded in design "Review history"; no open `CRITICAL`.

## 1. Slice: role choice, default star, other-role line

Scenarios: `device-setup/first-start`, `device-setup/cancelling-the-first-pairing`, `device-setup/last-pairing-forgotten`, `device-setup/start-without-a-default`, `device-setup/second-start`, `device-setup/scanning-cancelled`, `device-setup/restart-during-monitoring`, `device-setup/update-from-ask-every-time`, `device-setup/scanning-cancelled-with-another-role-paired`, `device-setup/making-baby-the-default`, `device-setup/no-link-on-home`, `device-setup/parent-only`, `device-setup/both-roles-paired`.

- [ ] 1.1 Red (Android): Kotlin acceptance DSL over TestPhones (`apps/android/app/src/test/.../acceptance/`): first start shows the role choice; cancel in the scan screen with nothing paired returns to it and stores no role; forgetting the last pairing and restarting shows it; a JVM test of the start-mode migration (last used role, fallback parent). Robolectric journey (`.../journey/`): both paired, star filled on parent, tap the outline star on baby, restart opens baby; one paired shows `role_other_line`; no `home_open_at_start`. Verify: the planner confirms the failures are the missing behaviour, not fixtures.
- [ ] 1.2 Green (Android): the start decision as one pure function in `platform` (paired roles, default role, running role); default role stored with the first saved pairing; remove "Ask every time" and its policy value with the one-time migration; `RoleHomeScreens.kt` renders the star (`role_default_star_<role>`) and `role_other_line` from contract models in `UiContract.kt`; delete the Open-at-start link. Maestro flows updated by id. Verify: 1.1 green, `just test-affected`.
- [ ] 1.3 Web: no surface. Add a Playwright guard in `apps/e2e/tests` that the role screen is shown after a reload and no role, default or pairing is in browser storage (marker `web-client/no-pairing-storage-added`). Verify: green, no production change.
- [ ] 1.4 Commit with the tests green.

## 2. Slice: the gear is the only route, More holds session actions

Scenarios: `device-setup/gear-on-the-monitor`, `device-setup/more-sheet-without-settings`, `ui-appearance/more-sheet-without-the-choice`, `web-client/gear-is-the-only-route`.

- [ ] 2.1 Red: Robolectric journey: Home, parent monitor and baby monitor each expose `settings_gear`; the running parent More sheet lists end monitoring, test alarm and "Rename this connection" and has no settings row and no night choice; Back in Settings returns to the monitor. Playwright: the web has exactly one control opening Settings. Verify: planner confirms the red.
- [ ] 2.2 Green: remove `home_settings` text link and `parent_settings` row from `ParentMonitorSheets.kt` (only that row and the night choice; nothing else in the file); one `settings_gear` tag on the three screens; web gets `data-testid="settings_gear"` and no second route. Maestro and Playwright updated by id. Verify: 2.1 green.
- [ ] 2.3 Commit with the tests green.

## 3. Slice: flat Settings, Advanced warning, signaling list, Developer

Scenarios: `device-setup/rows-depend-on-the-role`, `device-setup/finding-the-alarm-tone`, `device-setup/depth-limit`, `device-setup/opening-advanced`, `device-setup/cancelling-the-warning`, `device-setup/removing-a-server`, `device-setup/restore-default`, `device-setup/release-build`, `device-setup/dev-build`.

- [ ] 3.1 Red: Robolectric journey that walks every Settings row and asserts depth at most 2 (`depth-limit`); the row lists per role; one warning then the Advanced page without the switch; cancel returns to the list; JVM test of the server list model (default chip on the project server, delete with confirmation, "Restore default" keeps user entries, invalid URL still rejected); build-flavour test for the Developer row. Vitest for the web page list and server list. Verify: planner confirms the red.
- [ ] 3.2 Green (Android): `SettingsScreen.kt` flat list with `settings_row_<name>`; nested pages become sections; `SettingsAdvanced.kt` one warning (`advanced_warning_continue`, `advanced_warning_cancel`), no stored unlock flag; `signaling_row_<index>`, `signaling_default_chip`, `signaling_delete_<index>` with confirmation, `signaling_restore_default`; Developer as a main row in debug and dev builds; About without Limits. Verify: 3.1 green; Roborazzi shots re-recorded in the pinned image only.
- [ ] 3.3 Green (web): same list and server rows in the Settings page, same ids; no Developer page. Verify: Vitest and Playwright (axe) green.
- [ ] 3.4 Commit with the tests green.

## 4. Slice: green parent bar

Scenarios: `connection-status/normal-night`, `connection-status/green-in-every-scheme`, `connection-status/colour-blind-parent-at-the-bedside`, `connection-status/settings-opened-while-monitoring`.

- [ ] 4.1 Red: JVM token test (green frame and background come from `SafetyColors`, equal in Dusk, Day and night mode; one symbol; contrast of words at least 7:1); Robolectric semantics test that the bar exposes state `connected` and the word; Vitest and Playwright for the web bar with `parent_bar`. Verify: planner confirms the red.
- [ ] 4.2 Green: `StatusBar.kt` connected style (frame, container tone, one symbol); web bar with `--safety-*`; `ui-appearance` "Fixed safety colours" token test extended to the new green container tone. Verify: 4.1 green; Roborazzi shots re-recorded in the pinned image only.
- [ ] 4.3 Commit with the tests green.

## 5. Slice: baby chip and the kiosk bar

Scenarios: `connection-status/parent-listening`, `connection-status/parent-stopped-on-purpose`, `connection-status/start-without-a-verified-parent`, `connection-status/same-wording-dimmed`, `connection-status/swiped-away-parent-app`, `connection-status/bar-size`, `connection-status/parent-stopped-kiosk-dimmed`, `connection-status/parent-stopped-kiosk-at-touch-wake`, `connection-status/parent-phone-goes-away-at-night`, `connection-status/still-trying`, `web-client/web-baby-chip`.

- [ ] 5.1 Red: DSL over TestPhones (baby side status: verified parent, deliberate stop, level 1, first second without a verified parent, stale heartbeat); JVM test of the mark model (green bar 160 x 22 dp, orange bar a different shape, luminance at most `#5A1414`, brightness at most `KioskMinBrightness`, shapes unchanged at level 1 and 2); the chip model exposes `baby_chip_monitoring` or `baby_chip_not_monitoring` with the same wording bright and dimmed. Vitest and Playwright for the web kiosk. Verify: planner confirms the red.
- [ ] 5.2 Green: `KioskMark.kt` sizes and orange bar; chip model in `UiContract.kt`, fed by the verified-parent flag the platform already holds; `BabyMonitorScreen.kt` renders it; web kiosk mirrors it; critical keys in `locales/critical.json`. Verify: 5.1 green, Roborazzi in the pinned image only.
- [ ] 5.3 Commit with the tests green.

## 6. Slice: swipe-away hint and Quiet mode line

Scenarios: `connection-status/reconnecting-in-the-background`, `device-setup/parent-sees-quiet-mode`, `device-setup/awake-screen-not-duplicated`.

- [ ] 6.1 Red: JVM test of the notification text builder (state plus "Monitoring continues when you close the app"); a test that the link service outlives the activity; Robolectric journey for the Quiet mode line on Settings › Quiet mode, the parent meta line and the baby touch-wake detail, and that the awake screen shows no second line (`quiet_explainer` ids). Verify: planner confirms the red.
- [ ] 6.2 Green: notification string and critical key; `quiet.explainer` shown on the three surfaces from `ParentMonitorParts.kt` `MetaLine`/touch-wake detail without editing `ParentModel.kt` or `ParentMonitorBanners.kt` (the line is a separate row); web `parent_silence_state` area unchanged (web has no Quiet mode line). Verify: 6.1 green.
- [ ] 6.3 Commit with the tests green.

## 6a. Slice: Home rows without a Start pill (owner, 2026-12-09)

Example map rule "A Home connection row starts on a tap and has no Start pill"; design section 10; `device-setup` "Buttons in the connection row".

- [ ] 6a.1 Red: `ConnectionRowJourneyTest` asserts each parent row shows the pencil, trash and ⋮ and no `home_start_parent_<id>` node, and that a tap on the row outside its buttons starts that connection (`spec: device-setup/rename-and-forget-are-visible-in-the-row`); `ConnectionRowNarrowJourneyTest` and `CalmSettingsTests` drop the pill. Verify: the tests fail on the current pill.
- [ ] 6a.2 Green: remove `StartPill` and its strip slot from `ConnectionRow.kt`; keep a cue for the selected connection on the row; the unused `native.ui.home.start` key goes if nothing else uses it. Roborazzi baselines only re-recorded in the pinned image. Verify: `just test-android app ConnectionRowJourneyTest ConnectionRowNarrowJourneyTest CalmSettingsTests`.
- [ ] 6a.3 Commit with the tests green.

## 7. Locales and docs

- [ ] 7.1 New keys in `locales/en.json` per design "Copy keys planned"; all other locales `machineTranslated`; `critical.json` for chip, bar and notification keys; remove the keys of the deleted link, option and switch. Verify: `just gen`, `scripts/lint-ui-literals.sh`, `just lint-text`.
- [ ] 7.2 Docs sync: `docs/technical/ui-design.md` section 8 (kiosk marks table: 160 x 22 dp, orange bar, chip), section 9 (night mode controls without the More sheet), section 12 (Settings tree). `docs/ci-gates.md` unchanged (no new job). Verify: `just lint-text`.
- [ ] 7.3 Commit.

## 8. Wrap-up (planner)

- [ ] 8.1 `refactor-scout` in diff mode against `origin/main`; accepted findings to the `implementer`; re-run checks.
- [ ] 8.2 Full `just lint` and `just test` once; `just e2e` and `just gate` as the planner names; report SKIPPED tasks as skips.
- [ ] 8.3 Archive with `/openspec-archive-change` after `alpha-field-test-feedback` and `manage-saved-connections`.
