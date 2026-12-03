# Tasks

Briefs for the `implementer` sub-agent. Every slice starts with a red acceptance test at the seam of the example map, carrying the marker `spec: <capability>/<scenario-slug>` (the scenario title in kebab case). The implementer stops after the red test; the planner confirms a solid red before the implementation starts (AGENTS.md §10). A slice ends with a commit with the test green. After each slice run `just test-affected` and `just code-health --changed`. Layer rules: `platform` executes and stores; `app` renders `ui-contract` models only and never imports binding types; no core, relay or protocol change in this change; copy only in `locales/*.json` (new keys in all locales, `machineTranslated`; critical keys also in `locales/critical.json`); stable snake_case testTags (design §8). Never hand-edit screenshot baselines.

## 0. Prerequisites (planner)

- [ ] 0.1 `multi-parent-pairings` is merged to `main` and archived, `redesign-calm-ui` is archived, and `alpha-field-test-feedback` 6.9 (equal-weight stop dialog) is merged. Rebase this branch onto `origin/main`. Verify: `openspec validate --all --strict --no-interactive` shows no "Archive would refuse" for this change.
- [ ] 0.2 The Critical Reviewer runs round 2 on the revised artifacts (the review additions were confirmed by the owner on 2026-12-02). Verify: answers recorded in design.md "Review history"; no open `CRITICAL`.

## 1. Slice: cap per role, no overwrite

Scenarios: `pairing/third-baby-device-on-a-parent-device`, `pairing/new-pairing-never-replaces-a-saved-one-failure`, `device-setup/add-the-partner-s-phone`.

- [ ] 1.1 Fixtures first: `TestPhones`, `FakeNet`, `AppGraph` and `RoleStateTest` derive their slot lists from the cap constant instead of two hard-coded slots. Verify: the existing test suite is green, unchanged in behaviour.
- [ ] 1.2 Red: Kotlin acceptance DSL over TestPhones (test in `apps/android/app/src/test/.../acceptance/`): a parent with 2 saved adds a third; a baby with 2 saved shows no invite and keeps both; a baby with 1 saved adds a second. Verify: the planner reads the failure output (it fails only on the parent cap).
- [ ] 1.3 Green: `RoleCaps(parent = 5, baby = 2)` in `PairingStore` (missing slots created empty, existing slots kept); `AppState.connectionCap(role)` through `ui-contract` (web contract mirror in `apps/web/src/lib/contract/models.ts`); `RolePairingsTest` updated, not deleted. Verify: 1.2 green, `just test-affected`.
- [ ] 1.4 Commit with the tests green.

## 2. Slice: the connection sheet

Scenarios: `device-setup/travelling`, `pairing/default-name-on-the-parent-unit`, `pairing/renamed-connection`, `device-setup/managing-a-connection-from-home`, `device-setup/row-starts-the-connection`, `device-setup/same-sheet-in-settings`, `device-setup/sheet-on-the-baby-device`.

- [ ] 2.1 Red: Robolectric UI journey (`apps/android/app/src/test/.../journey/`): 3 saved parent connections; ⋮ on "Grandma's" opens the sheet with Rename, Connect automatically, "Forget this baby device…", Close and starts nothing; the row starts it; the same sheet from Settings › Connections; no "Connect automatically" on the baby role. Verify: the planner confirms it fails because there is no ⋮.
- [ ] 2.2 Green: a `ConnectionSheet` composable used by `RoleHomeScreens.kt` and `SettingsScreen.kt` `ConnectionsPage`; the ⋮ button and focus rules of design §1; "Connect automatically" wraps the existing set/clear default; testTags of design §8; copy keys in all locales; Maestro flows (`apps/android/maestro`) updated by id. Verify: 2.1 green; Roborazzi shots re-recorded in the pinned image only.
- [ ] 2.3 Commit with the tests green.

## 3. Slice: last used

Scenarios: `pairing/last-used-updated-by-a-verified-session`, `pairing/night-across-midnight`, `pairing/last-used-day-stays-private-failure-guard`, `device-setup/last-used-wording`.

- [ ] 3.1 Red: DSL test that a verified session writes today's local day into the sealed record (parent; baby with a fake hub status); a test with a fake clock crossing midnight during a verified session; a JVM test of the wording for today, yesterday, 12 days and never; a test that `toString` of the record and every decoded outgoing message of a session carry no day. Verify: the planner confirms the failures.
- [ ] 3.2 Green: `lastUsedDay` in the sealed record (optional when reading, clamped as in design §3), written through `PairingStore.update` on the first verified link and on a local date change; `ConnectionUi.lastUsedDay`; plural keys. Verify: 3.1 green.
- [ ] 3.3 Commit with the tests green.

## 4. Slice: forget confirmations

Scenarios: `device-setup/forget-the-default-connection`, `device-setup/forget-a-baby-device-on-the-parent`, `device-setup/forget-a-parent-device-on-the-baby`, `device-setup/dialog-outdated-at-confirm-failure`, `device-setup/looking-for-how-to-cut-off-a-lost-phone`, `pairing/forget-on-the-baby-unit`, `pairing/other-role-kept`, `pairing/forget-one-parent-device`.

- [ ] 4.1 Red: UI journey:
  - both forget dialog texts (the baby side says the parent device is not told);
  - equal-size buttons, with the same width and height at 100 % and 200 % font scale;
  - the default note;
  - the lost-device hint;
  - a dialog that is open while its connection starts monitoring forgets nothing and shows the locked note;
  - DSL: forgetting the only baby pairing restores DND; the other role is kept.

  Verify: the planner confirms the failures.

- [ ] 4.2 Green: `ForgetDialog` on the shared equal-weight button row; side-specific bodies; the dialog bound to the local id with a re-check on Forget (design §5); Forget pairing cancels snooze and restores DND only when no pairing is left in the role. Verify: 4.1 green.
- [ ] 4.3 Commit with the tests green.

## 5. Slice: managing while monitoring

Scenarios: `pairing/forget-a-connection-that-is-not-in-use`, `device-setup/settings-reachable-during-the-night`, `device-setup/clean-up-during-the-night`, `device-setup/connection-in-use-is-locked`, `device-setup/stop-from-the-sheet-asks-first-failure`.

- [ ] 5.1 Red:
  - DSL test: the parent monitors "Nursery", renames and forgets "Grandma's", and the link of "Nursery" never drops.
  - UI journey:
    - Settings › Connections opens while monitoring;
    - the sheet of "Nursery" shows the locked note and Stop;
    - Stop opens the stop confirmation; monitoring stops only on confirm, and the sheet then reopens on Home.

  Verify: the planner confirms the failures.

- [ ] 5.2 Green: Settings › Connections reachable while monitoring (remove the read-only page and `readOnlyNote`); the locked sheet; the one-shot reopen-sheet state in `app`. Verify: 5.1 green.
- [ ] 5.3 Commit with the tests green.

## 6. Slice: a full role is explained

Scenarios: `device-setup/four-saved`, `device-setup/five-saved`, `device-setup/make-room-for-a-new-device`, `device-setup/baby-device-full`.

- [ ] 6.1 Red: UI journey:
  - 4 saved: no count line, and the scan opens;
  - 5 saved: "5 of 5 saved", and the cap sheet opens instead of the scan, sorted least recently used first, with the connection in use shown without Forget;
  - forget "Travel cot" in the cap sheet through the confirmation: "Set up new devices" is enabled, and the scan starts only on tap;
  - baby with 2 saved: "2 of 2 saved", no invite, and a cap sheet that says "show a new code".

  Verify: the planner confirms the failures.

- [ ] 6.2 Green: the add button always visible (remove the `canAdd*` hiding), `home_cap_line_{role}`, `CapSheet`, the cap number from `AppState.connectionCap(role)`. Verify: 6.1 green.
- [ ] 6.3 Commit with the tests green.

## 7. Slice: forgetting a parent device on the baby

Scenarios: `device-setup/forget-a-parent-while-the-baby-device-is-not-monitoring`, `device-setup/no-forget-while-monitoring`, `device-setup/rename-on-the-baby-device`, `device-setup/forgotten-parent-can-no-longer-connect-failure`.

- [ ] 7.1 Red: DSL test over TestPhones:
  - the baby is not monitoring: forget B deletes B's record and key, and A stays saved;
  - the baby monitors (including while starting, recovering and with paused alerts): the sheet of every parent shows "Stop monitoring to forget a parent device." and no Forget;
  - renaming A while monitoring keeps A listening;
  - the baby stops, forgets B and monitors again with A; B then starts and is never accepted, never shows "Connected", and its troubleshooter lists the step for a forgotten connection.

  Verify: the planner confirms the failures.

- [ ] 7.2 Green: the baby sheet hides Forget while monitoring and shows the note; forget on a stopped baby uses the existing `forgetConnection` path. No core change. Verify: 7.1 green.
- [ ] 7.3 Commit with the tests green.

## 8. Slice: forget all

Scenarios: `pairing/device-given-away`, `pairing/unreadable-record-deleted-too-failure`, `pairing/deletion-that-fails-is-reported-failure`, `pairing/forget-all-while-monitoring`, `device-setup/forget-all-confirmation`.

- [ ] 8.1 Red: DSL test with 2 parent and 3 baby pairings:
  - forget all deletes every record file, its `.tmp` sibling, the legacy `pairing.bin` and the Keystore aliases (fake Keystore);
  - it cancels an open invite and snooze, restores DND and keeps the settings;
  - an unreadable record is deleted with its alias;
  - a file that cannot be deleted gives the failure message and no success;
  - while monitoring, nothing is deleted and "Stop monitoring first." is shown;
  - UI test of the counts in the confirmation.

  Verify: the planner confirms the failures.

- [ ] 8.2 Green: `RolePairings.forgetAll()` per design §6 (`clear()` and `deleteKey()` return whether the file and alias are gone); `settings_forget_all` at the bottom of Settings › Connections; `dialog_forget_all`. Verify: 8.1 green.
- [ ] 8.3 Commit with the tests green.

## 8a. Slice: status for forgotten and unmonitored connections

Scenarios: `connection-status/baby-device-forgot-this-parent`, `connection-status/two-children-one-monitored`, `connection-status/not-monitored-while-reconnecting`, `connection-status/not-monitored-in-settings-during-the-night-failure-guard`.

- [ ] 8a.1 Red:
  - DSL test: the baby device forgot this parent; the parent, monitoring again, opens the troubleshooter with `peer_absent`, and the new step is listed (web: a Vitest of the troubleshooter copy).
  - UI journey: monitoring "Nursery" with "Leo's room" saved shows `monitor_monitored_name` "Monitoring Nursery" and `settings_not_monitored_{id}` in Settings › Connections, both while connected and while reconnecting.

  Verify: the planner confirms the failures.

- [ ] 8a.2 Green: `core.peerAbsentForgottenStep` in the troubleshooter (Android and web); the "Not monitored" label in Settings; the monitored name on the monitor; critical keys in `locales/critical.json` and all 20 locales. Verify: 8a.1 green.
- [ ] 8a.3 Commit with the tests green.

## 9. Docs and backlog (planner)

- [ ] 9.1 `docs/backlog.md`: delete the IDEA "Saved connections as a list … panic button" (picked up); add `REJECTED` swipe-to-delete and 90-day auto-delete with the reasons from design "Discarded alternatives"; add IDEAs: sealed "forgotten" notice (baby forgets automatically, parent only marks), connection detail page, "Not used since" hint; link the multi-baby IDEA (UC-5) to the "Not monitored" label. AGENTS.md §9 multi-parent row: up to 5 saved baby devices per parent device; the baby side follows `baby-hub-five-parents`. Verify: `just lint-text` green.

## 10. Final checks

- [ ] 10.1 `just spec-check` (every scenario of this change has a marked test), `just mutants` for `:platform` (PIT report), then `GS_SLOT_WAIT=60 GS_RUN_TIMEOUT=480 just lint` and `just test`; report every SKIPPED task.
- [ ] 10.2 `refactor-scout` in diff mode against `origin/main`; hand accepted findings to the implementer; re-run 10.1.

## Workflow follow-up

- Archive after `multi-parent-pairings` and `redesign-calm-ui`, and before `baby-hub-five-parents`, once 0.2 has no open `CRITICAL` finding.
