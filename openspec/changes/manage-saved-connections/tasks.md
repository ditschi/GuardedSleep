# Tasks

Briefs for the `implementer` sub-agent. Every slice starts with a red acceptance test at the seam of the example map, carrying the marker `spec: <capability>/<scenario-slug>` (the scenario title in kebab case). The implementer stops after the red test; the planner confirms a solid red before the implementation starts (AGENTS.md §10). A slice ends with a commit with the test green. After each slice run `just test-affected` and `just code-health --changed`. Layer rules: `platform` executes and stores; `app` renders `ui-contract` models only and never imports binding types; the only protocol change is the baby device name of slice 8b0 (core first, then FFI and WASM), no relay change; copy only in `locales/*.json` (new keys in all locales, `machineTranslated`; critical keys also in `locales/critical.json`); stable snake_case testTags (design §8). Never hand-edit screenshot baselines.

## 0. Prerequisites (planner)

- [ ] 0.1 `multi-parent-pairings` is merged to `main` and archived, `redesign-calm-ui` is archived, and `alpha-field-test-feedback` 6.9 (equal-weight stop dialog) is merged. Rebase this branch onto `origin/main`. Verify: `openspec validate --all --strict --no-interactive` shows no "Archive would refuse" for this change.
- [ ] 0.2 The Critical Reviewer runs round 2 on the revised artifacts (the review additions were confirmed by the owner on 2026-12-02). Verify: answers recorded in design.md "Review history"; no open `CRITICAL`.
- [x] 0.3 The owner answered the open questions of round 5 on 2026-12-05 (M1 to M8); the examples are confirmed in the example map. Verify: no `proposed` example about Settings, names or the device name remains; the questions marked "default taken" in design "Owner decisions pending" are still open for the owner.
- [ ] 0.4 Coordinate with `simplify-navigation` (branch `docs/simplify-navigation`): it removed the Connections page, and its More sheet holds end, test alarm and rename this connection ("Rename this connection" is its third entry). Verify: both changes name the entry in their overlap tables, with the test id `monitor_more_rename`.
- [ ] 0.5 `rework-noise-alerting` (PR #152) owns `ParentMonitorSheets.kt` (the More sheet) and `simplify-navigation` edits it too. Slice 5 starts only after both are merged: rebase onto `origin/main` first and re-read `ParentMonitorSheets.kt`. Verify: `git log origin/main -- apps/android/app/src/main/kotlin/org/guardedsleep/app/ui/screens/ParentMonitorSheets.kt` shows the PR #152 commit before work on 5.2 begins.

## 1. Slice: cap per role, no overwrite

Scenarios: `pairing/third-baby-device-on-a-parent-device`, `pairing/new-pairing-never-replaces-a-saved-one-failure`, `device-setup/add-the-partner-s-phone`.

- [ ] 1.1 Fixtures first: `TestPhones`, `FakeNet`, `AppGraph` and `RoleStateTest` derive their slot lists from the cap constant instead of two hard-coded slots. Verify: the existing test suite is green, unchanged in behaviour.
- [ ] 1.2 Red: Kotlin acceptance DSL over TestPhones (test in `apps/android/app/src/test/.../acceptance/`): a parent with 2 saved adds a third; a baby with 2 saved shows no invite and keeps both; a baby with 1 saved adds a second. Verify: the planner reads the failure output (it fails only on the parent cap).
- [ ] 1.3 Green: `RoleCaps(parent = 5, baby = 2)` in `PairingStore` (missing slots created empty, existing slots kept); `AppState.connectionCap(role)` through `ui-contract` (web contract mirror in `apps/web/src/lib/contract/models.ts`); `RolePairingsTest` updated, not deleted. Verify: 1.2 green, `just test-affected`.
- [ ] 1.4 Commit with the tests green.

## 2. Slice: the connection row

Scenarios: `device-setup/travelling`, `device-setup/rename-and-forget-are-visible-in-the-row`, `device-setup/row-starts-the-connection`, `device-setup/home-list-ends-with-the-hint-and-forget-all`, `device-setup/menu-holds-only-the-automatic-start`, `device-setup/row-on-the-baby-device`, `device-setup/row-fits-a-narrow-screen`, `device-setup/rename-from-the-row`, `device-setup/empty-name-refused`, `device-setup/rename-the-connection-in-use`, `pairing/renamed-connection`.

- [ ] 2.1 Red: Robolectric UI journey (`apps/android/app/src/test/.../journey/`): 3 saved parent connections; each row shows pencil, trash and ⋮ and the Start pill, and a tap on any of them starts nothing; the row starts it; the ⋮ menu holds only "Connect automatically"; the pencil opens the rename dialog (empty name: Save disabled; "Grandma's house" saved); Settings has no Connections page and the Home list ends with the hint and "Forget all connections" (`device-setup/home-list-ends-with-the-hint-and-forget-all`); baby rows have no ⋮; at 360 dp and 200 % font the name wraps and every button is at least 48 dp and unclipped. Verify: the planner confirms it fails because there are no icons.
- [ ] 2.2 Green: one `ConnectionRow` composable (name, last-used line, Start pill, pencil, trash, ⋮ for the parent) with a `RenameDialog` and the ⋮ `DropdownMenu`, used by `RoleHomeScreens.kt`; `SettingsScreen.kt` `ConnectionsPage` is removed (with `simplify-navigation`) and the Home list gets the hint and Forget all; the labels, custom TalkBack actions and focus rules of design §1; testTags of design §8; copy keys in all locales; Maestro flows (`apps/android/maestro`) updated by id. Verify: 2.1 green; Roborazzi shots re-recorded in the pinned image only.
- [ ] 2.3 Commit with the tests green.

## 3. Slice: last used

Scenarios: `pairing/last-used-updated-by-a-verified-session`, `pairing/night-across-midnight`, `pairing/last-used-day-stays-private-failure-guard`, `device-setup/last-used-wording`.

- [ ] 3.1 Red: DSL test that a verified session writes today's local day into the sealed record (parent; baby with a fake hub status); a test with a fake clock crossing midnight during a verified session; a JVM test of the wording for today, yesterday, 12 days and never; a test that `toString` of the record and every decoded outgoing message of a session carry no day. Verify: the planner confirms the failures.
- [ ] 3.2 Green: `lastUsedDay` in the sealed record (optional when reading, clamped as in design §3), written through `PairingStore.update` on the first verified link and on a local date change; `ConnectionUi.lastUsedDay`; plural keys. Verify: 3.1 green.
- [ ] 3.3 Commit with the tests green.

## 4. Slice: forget confirmations

Scenarios: `device-setup/trash-never-forgets-on-the-first-tap`, `device-setup/forget-the-default-connection`, `device-setup/forget-a-baby-device-on-the-parent`, `device-setup/forget-a-parent-device-on-the-baby`, `device-setup/dialog-outdated-at-confirm-failure`, `device-setup/looking-for-how-to-cut-off-a-lost-phone`, `pairing/forget-on-the-baby-unit`, `pairing/other-role-kept`, `pairing/forget-one-parent-device`.

- [ ] 4.1 Red: UI journey:
  - the trash opens the confirmation and forgets nothing by itself;
  - both forget dialog texts (the baby side says the parent device is not told);
  - equal-size buttons, with the same width and height at 100 % and 200 % font scale;
  - the default note;
  - the lost-device hint;
  - a dialog that is open while its connection starts monitoring forgets nothing and opens the locked dialog;
  - DSL: forgetting the only baby pairing restores DND; the other role is kept.

  Verify: the planner confirms the failures.

- [ ] 4.2 Green: `ForgetDialog` on the shared equal-weight button row; side-specific bodies; the dialog bound to the local id with a re-check on Forget (design §5); Forget pairing cancels snooze and restores DND only when no pairing is left in the role. Verify: 4.1 green.
- [ ] 4.3 Commit with the tests green.

## 5. Slice: managing while monitoring

Starts after task 0.5 (rebase onto the merged More sheet changes).

Scenarios: `pairing/forgetting-one-connection-leaves-the-others`, `device-setup/home-reachable-during-the-night`, `device-setup/no-forget-offered-in-the-monitor`, `device-setup/rename-entry-is-only-for-the-connection-in-use`, `device-setup/connection-in-use-is-locked`, `device-setup/stop-from-the-dialog-asks-first-failure`.

- [ ] 5.1 Red:
  - DSL test: a parent with "Nursery" and "Grandma's" stops monitoring and forgets "Grandma's", and "Nursery" still connects without a scan.
  - UI journey:
    - Home opens while monitoring and shows "In use now" on "Nursery" (`device-setup/home-reachable-during-the-night`) and no forget is offered for it;
    - the monitor's More sheet shows `monitor_more_rename` for "Nursery" and no forget entry, and the rename keeps the link up;
    - the trash of "Nursery" on its Home row opens the locked dialog with "Stop monitoring" and "Close" and no forget confirmation;
    - "Stop monitoring" opens the stop confirmation; monitoring stops only on confirm, and the forget confirmation of "Nursery" then opens on Home.

  Verify: the planner confirms the failures.

- [ ] 5.2 Green: Home reachable while monitoring with the row labels (remove `readOnlyNote`); "Rename this connection" in `ParentMonitorSheets.kt` MoreSheet (`monitor_more_rename`, `native.ui.monitor.renameThis`) opening the shared `RenameDialog`, with `ui-contract` carrying the rename action; the locked dialog (`connection_in_use_dialog`); the one-shot reopen state in `app` for the forget confirmation. Verify: 5.1 green.
- [ ] 5.3 Commit with the tests green.

## 6. Slice: a full role is explained

Scenarios: `device-setup/button-labels`, `device-setup/four-saved`, `device-setup/five-saved`, `device-setup/make-room-for-a-new-device`, `device-setup/baby-device-full`.

- [ ] 6.1 Red: UI journey:
  - the add buttons read "Connect to a new baby device" (parent) and "Set up new connection to parent" (baby);
  - 4 saved: no count line, and the scan opens;
  - 5 saved: "5 of 5 saved", and the cap sheet opens instead of the scan, sorted least recently used first, with each row's trash and the connection in use opening the locked dialog;
  - forget "Travel cot" in the cap sheet through the confirmation: "Set up new devices" is enabled, and the scan starts only on tap;
  - baby with 2 saved: "2 of 2 saved", no invite, and a cap sheet that says "show a new code".

  Verify: the planner confirms the failures.

- [ ] 6.2 Green: the add button always visible (remove the `canAdd*` hiding), the new labels (`newBaby`, `newParent`), `home_cap_line_{role}`, `CapSheet`, the cap number from `AppState.connectionCap(role)`. Verify: 6.1 green.
- [ ] 6.3 Commit with the tests green.

## 7. Slice: forgetting a parent device on the baby

Scenarios: `device-setup/forget-a-parent-while-the-baby-device-is-not-monitoring`, `device-setup/no-forget-while-monitoring`, `device-setup/rename-on-the-baby-device`, `device-setup/forgotten-parent-can-no-longer-connect-failure`.

- [ ] 7.1 Red: DSL test over TestPhones:
  - the baby is not monitoring: forget B deletes B's record and key, and A stays saved;
  - the baby monitors (including while starting, recovering and with paused alerts): the trash of every parent opens "Stop monitoring to forget a parent device." with Close and forgets nothing;
  - renaming A while monitoring keeps A listening;
  - the baby stops, forgets B and monitors again with A; B then starts and is never accepted, never shows "Connected", and its troubleshooter lists the step for a forgotten connection.

  Verify: the planner confirms the failures.

- [ ] 7.2 Green: the baby trash opens the note dialog while monitoring (`connection_baby_monitoring_dialog`); forget on a stopped baby uses the existing `forgetConnection` path. No core change. Verify: 7.1 green.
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

- [ ] 8.2 Green: `RolePairings.forgetAll()` per design §6 (`clear()` and `deleteKey()` return whether the file and alias are gone); `home_forget_all_{role}` at the end of the Home list, opening the locked dialog while monitoring; `dialog_forget_all`. Verify: 8.1 green.
- [ ] 8.3 Commit with the tests green.

## 8a. Slice: status for forgotten and unmonitored connections

Scenarios: `connection-status/baby-device-forgot-this-parent`, `connection-status/two-children-one-monitored`, `connection-status/not-monitored-while-reconnecting`, `connection-status/not-monitored-on-home-during-the-night-failure-guard`.

- [ ] 8a.1 Red:
  - DSL test: the baby device forgot this parent; the parent, monitoring again, opens the troubleshooter with `peer_absent`, and the new step is listed (web: a Vitest of the troubleshooter copy).
  - UI journey: monitoring "Nursery" with "Leo's room" saved shows `monitor_monitored_name` "Monitoring Nursery" and `home_not_monitored_{id}` on the Home list, both while connected and while reconnecting.

  Verify: the planner confirms the failures.

- [ ] 8a.2 Green: `core.peerAbsentForgottenStep` in the troubleshooter (Android and web); the "Not monitored" label on Home rows; the monitored name on the monitor; critical keys in `locales/critical.json` and all 20 locales. Verify: 8a.1 green.
- [ ] 8a.3 Commit with the tests green.

## 8b0. Slice: the baby device name in the core (protocol change)

Scenarios: `pairing/baby-device-with-a-name`, `pairing/baby-device-without-a-name`, `pairing/old-baby-device-without-the-field`, `pairing/baby-device-name-never-leaves-the-channel-failure-guard`.

- [ ] 8b0.1 Red, in this order:
  - a vector in `crates/guardedsleep-core/vectors/conformance.json` and a trace in `vectors/traces`: the baby sends `name` "Nursery" on the first verification, and the parent core reports it as the peer name; a negative vector for an over-long or control-character name; a vector without the field (old baby) that still pairs;
  - a unit test in `crates/guardedsleep-core/src/protocol/tests/device_name.rs` for the optional `name` on `pin_ack` and `baby_proof` (encode, parse, clean, empty means none);
  - a simulation scenario in `crates/guardedsleep-sim` that pairs with a canary baby name, wired into `src/canary.rs`, and a test that the `Debug` output of `Config` (`crates/guardedsleep-core/src/link/config.rs`) does not print `device_name`.

  Verify: the planner confirms a solid red (the new field is unknown, the canary run fails on the missing field or the Debug output).

- [ ] 8b0.2 Green: add the optional `name` to `pin_ack` and `baby_proof` in `protocol/data` (`encode.rs`, `parse.rs`, `mod.rs`) with the same cleaning as the parent name (`clean_device_name`); the baby `Config.device_name` is sent on the first verification; the parent core exposes the peer name as it does for the baby side today and ignores it after the pairing is saved; the name is not part of any MAC; redact `device_name` in the `Debug` impl. Bless the vectors and traces and review the diff by hand. Verify: 8b0.1 green with `scripts/cargo.sh test -p guardedsleep-core -p guardedsleep-sim`.
- [ ] 8b0.3 Regenerate the bindings and the surface snapshots: `scripts/core-build.sh host`, `scripts/core-build.sh wasm`, then `just api-snapshot` and review `crates/guardedsleep-ffi/api.txt`, `crates/guardedsleep-wasm/api.txt` and `packages/core-wasm/api/core.d.ts`. Verify: `just api-check` is green.
- [ ] 8b0.4 Commit with the tests green. Slice 8b and 8c start after this commit.

## 8b. Slice: default names and the name of this device

Scenarios: `pairing/default-name-on-the-parent-unit`, `pairing/default-name-from-the-baby-device`, `pairing/baby-name-already-used`, `pairing/default-name-does-not-follow-the-list`, `pairing/default-name-on-the-baby-unit`, `pairing/peer-name-already-used`, `pairing/connection-names-stay-off-the-lock-screen-failure-guard`, `pairing/parent-without-a-device-name`, `device-setup/name-at-the-end-of-pairing`, `device-setup/name-step-on-the-baby-device`, `device-setup/phone-model-is-never-sent`, `device-setup/name-set-by-the-user`, `device-setup/baby-unit-sends-its-name`, `device-setup/changing-the-name-later`, `device-setup/both-roles-have-the-setting`.

- [ ] 8b.1 Red:
  - DSL test over TestPhones: a parent pairs two baby devices that sent no name and gets "Baby device" and "Baby device 2"; a baby device that sent "Nursery" is saved as "Nursery" and a duplicate falls back to the numbered default; after forgetting the first, the next pairing is "Baby device" and the second keeps its name; a baby saves "Dad's phone", then "Parent device" and "Parent device 2";
  - a parent or baby with an empty "Name of this device" completes the first verification and the peer accepts it; a JVM test that `Build.MODEL` is not read;
  - a parent that set "Mum" is saved as "Mum" on the baby, a baby that set "Nursery" is saved as "Nursery" on the parent, and a later change to "Anna" does not rename either;
  - a capture of log lines, notifications and `toString` of a session with a connection "Nursery" while locked finds no name;
  - UI journey: the "Name this device" step after pairing on both roles (on the baby before the kiosk lock) with the stored name, Done keeps it and leaving also keeps it; both roles' Settings have `settings_device_name`.

  Verify: the planner confirms the failures.

- [ ] 8b.2 Green: the default-name chooser in `PairingStore` (name written in the same save as the pairing; the peer name comes from the core binding), the peer-name fallback on both roles, `AppGraph.kt` takes `deviceName` from the new setting for both roles (empty default, never `Build.MODEL`), the setting row `settings_device_name` with its help text, the name step (`pairing_name_*`) on both roles, copy keys in all locales. Verify: 8b.1 green.
- [ ] 8b.3 Commit with the tests green.

## 8c. Slice: the same row in the browser

Scenarios: `web-client/rename-in-the-browser`, `web-client/rename-while-monitoring-in-the-browser`, `web-client/forget-in-the-browser`, `web-client/forget-while-monitoring-in-the-browser`, `web-client/browser-parent-without-a-name`.

- [ ] 8c.1 Red: Vitest on the web controller and views plus a Playwright journey (`apps/e2e`), selecting by the same ids as Android: pencil renames, trash confirms and forgets, the monitored connection opens the locked dialog, the monitor's More entry renames it, the name setting is empty by default on both roles and the first verification carries an empty name; the storage test (`web-controller.test.ts`, `21-web-pairing-storage.spec.ts`) finds no name in any browser storage. Verify: the planner confirms the failures.
- [ ] 8c.2 Green: `renameConnection` and `forgetConnection` in `web-controller.ts` stop being no-ops for the one in-memory pairing; a Svelte connection row, rename dialog and forget dialog on the shared contract models (`models.ts` mirror), cap 1; the in-memory "Name of this device" on both roles. Verify: 8c.1 green, `just test-affected`.
- [ ] 8c.3 Commit with the tests green.

## 9. Docs and backlog (planner)

- [ ] 9.1 `docs/backlog.md`: delete the IDEA "Saved connections as a list … panic button" (picked up); add `REJECTED` swipe-to-delete and 90-day auto-delete with the reasons from design "Discarded alternatives"; add IDEAs: sealed "forgotten" notice (baby forgets automatically, parent only marks), connection detail page, a star toggle for "Connect automatically", "Not used since" hint; link the multi-baby IDEA (UC-5) to the "Not monitored" label. AGENTS.md §9 multi-parent row: up to 5 saved baby devices per parent device; the baby side follows `baby-hub-five-parents`. Verify: `just lint-text` green.

## 10. Final checks

- [ ] 10.1 `just spec-check` (every scenario of this change has a marked test), `just mutants` for `:platform` (PIT report), then `GS_SLOT_WAIT=60 GS_RUN_TIMEOUT=480 just lint` and `just test`; report every SKIPPED task.
- [ ] 10.2 `refactor-scout` in diff mode against `origin/main`; hand accepted findings to the implementer; re-run 10.1.

## Workflow follow-up

- Archive after `multi-parent-pairings` and `redesign-calm-ui`, and before `baby-hub-five-parents`, once 0.2 has no open `CRITICAL` finding.
