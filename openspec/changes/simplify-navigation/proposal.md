# Proposal

## Why

The owner's field tests and a three-designer UX review (2026-12-04/05, findings A1-A19, F1-F17, S1-S18) found that navigation costs more thought than it should, on Android and on the web client:

- A device with no pairing sometimes opens a role choice and sometimes Home; "Open at start: Ask every time" and a "Change" link on Home make the same decision in three places.
- Settings can be reached from three entries (gear, the More sheet, a link on Home), and Settings is a tree with nested pages and a second warning switch inside Advanced.
- The parent bar says "connected" in a neutral colour with two symbols, so a glance at the bedside does not say "all is well".
- The baby device never says whether the parent is listening right now, and the kiosk's "fine" mark is a 44 x 6 dp strip that is hard to see across a room.
- A swiped-away parent app keeps monitoring without saying so, and a baby device in Quiet mode does not say what that means for calls.

The owner decided the answers on 2026-12-05 (decision list in the example map). The change touches the role choice, the start mode, the parent ambient bar and the baby edge indicator, which are prior decisions of `redesign-calm-ui`, `alpha-connection-model` and `multi-parent-pairings`. The Critical Reviewer therefore applies (AGENTS.md section 6, design "Review history").

## What Changes

- **Role choice and start.**
  - Nothing paired: always the role choice; Cancel in pairing returns to it; the default role is stored only with the first pairing.
  - Exactly one role paired: Home shows the other role as one line.
  - The default role is a star on the role header (filled = opens first, outline on the other role = tap to make it default). The "Open at start - Change" link on Home goes. "Ask every time" goes (migration: design section 3).
- **One way into Settings.** The gear at the top right is the only route on Home and on both monitors. The Settings entry in the parent More sheet goes; the More sheet keeps session actions only (end, test alarm, "Rename this connection" from `manage-saved-connections`). Settings has no Connections page.
- **Flat Settings.** At most 2 levels. Advanced opens with one warning and has no second in-page switch. "Limits" leaves About. Developer becomes its own main entry in debug and dev builds. Signaling servers become a list with a title, a default chip and a small trash icon (with confirmation) instead of the large "Remove" button, plus "Restore default".
- **Parent bar, connected.** Green frame and green background from the safety tokens, one symbol (the link glyph next to the dot goes). Changes `connection-status` "Parent ambient bar".
- **Baby device tells whether the parent listens.** A green "Parent is monitoring" (live verified parent, fresh heartbeat) or, from the first second otherwise, orange "Parent isn't monitoring" chip with fixed safety colours and the same wording bright and dimmed. Which parent device monitors is shown after unlock (`baby-hub-five-parents`).
- **Kiosk bar 160 x 22 dp** (today 44 x 6), same brightness limit; when the parent is not monitoring the dimmed kiosk shows an orange bar instead of nothing.
- **Parent monitoring after swipe-away** keeps running with a clear hint: the notification says so.
- **Quiet mode** gets one explanation line wherever the state is shown: "Calls and messages won't ring or buzz this device."
- **Web client:** the same rules where the web has the matching surface (role screen, Settings entry, chip, bar, kiosk bar, signaling list); design section 6 has the parity table.

Out of scope, owned elsewhere (referenced, not edited): the alert-setting chip, pause/resume and the More sheet's alert items (`rework-noise-alerting`, PR #152); rename and delete icons, default names, button labels, the device name sent to the peer (`manage-saved-connections`); start warning tones (`quiet-until-first-connection`); gear and battery glyphs and the level freeze (`fix-field-test-audio`). The night-mode quick toggle stays as is.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `device-setup`: "Role choice", "Start mode", "Parent pairing entry" and "Settings structure" are modified; ADDED are the role default star, the other-role line, the single Settings route, Advanced and signaling-list behaviour, the Developer entry and the Quiet mode explanation.
- `connection-status`: "Parent ambient bar", "Baby unit edge indicator" and "Monitoring notification text" are modified; ADDED are the baby parent-monitoring chip and the not-monitored kiosk bar.
- `ui-appearance`: "Night mode" no longer lists the More sheet.
- `web-client`: ADDED "Navigation parity with the app".

## Impact

- Android: `RoleHomeScreens.kt`, `SettingsScreen.kt`, `SettingsAdvanced.kt`, `ParentMonitorSheets.kt` (only the Settings row), `BabyMonitorScreen.kt`, `StatusBar.kt`, `KioskMark.kt`, `UiContract.kt` (new models), the monitoring notification text, the policy store (start mode migration).
- Web: `apps/web` role screen, Settings page, `ParentMonitorScreen.svelte`, kiosk, stores mirroring the contract.
- `locales/*.json` (new keys, `critical.json` for chip and notification keys); `docs/technical/ui-design.md` sections 8, 9 and 12.
- No core, relay or protocol change, no new dependency, no new permission. The baby chip reads the verified-parent state the core already exposes.
- Sequencing with active changes: design "Overlaps" and tasks section 0.
