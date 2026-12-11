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
  - Exactly one role paired: Home shows the other role as a card with only its add button (amended 2026-12-10, PR #262; first decided as one line), and Open at start offers only the paired role. Forgetting the last pairing of the default role moves the default to the other paired role.
  - The default role is a star on the role header (filled = opens first, outline on the other role = tap to make it default). The "Open at start - Change" link on Home goes. "Ask every time" goes (migration: design section 3).
- **One way into Settings.** The gear at the top right is the only route on Home and on both monitors. The Settings entry in the parent More sheet goes; the More sheet keeps session actions only (end, test alarm, "Rename this connection", already built). Settings has no Connections page.
- **Flat Settings.** At most 2 levels. Advanced opens with one warning and has no second in-page switch. "Limits" leaves About. Developer becomes its own main entry in debug and dev builds. Signaling servers become a list with a title, a default chip and a small trash icon (with confirmation) instead of the large "Remove" button; the project server row has no trash and points to the "Only same Wi-Fi or my own server" switch, and a Connection block on top shows the project server disclosure. The alarm tone becomes an inline list on Alerts.
- **Parent bar, connected.** Green frame and green background from the safety tokens, one symbol (the link glyph next to the dot goes). Changes `connection-status` "Parent ambient bar".
- **Baby device tells whether the parent listens.** A green "Parent is monitoring" chip while at least one verified parent link is connected, driven only by the core link states, with fixed safety colours and the same wording bright and dimmed; it sits above the status line. Otherwise it is grey "Waiting for a parent device" while no parent has connected yet or the last one reconnects, and orange "Parent isn't monitoring" when the last parent stopped on purpose or the core raised `link_lost`. Which parent device monitors is shown after unlock (`baby-hub-five-parents`).
- **Kiosk bar 160 x 22 dp** (today 44 x 6), same brightness limit; when the parent is not monitoring the dimmed kiosk shows an orange bar instead of nothing.
- **Parent monitoring after swipe-away** keeps running with a clear hint: the notification says so.
- **Quiet mode** gets one explanation line wherever the state is shown: "Calls and messages won't ring or buzz this device."
- **Web client:** the same rules where the web has the matching surface (role screen, Settings entry, the in-memory connection row, chip, bar, kiosk bar, signaling list, the Quiet mode line in the parent's silence block); no persisted pairing and no default role; design "Web parity" has the table.

Out of scope, already built by archived changes (referenced, not edited): the alert-setting chip, pause/resume and the More sheet's alert items (`rework-noise-alerting`); rename and delete icons, default names, button labels, the device name sent to the peer (`manage-saved-connections`); gear and battery glyphs and the level freeze (`fix-field-test-audio`). Start warning tones stay with `quiet-until-first-connection`.

Open owner questions (review round 2): Q1 where the alarm tone picker lives (I2); Q2 where the project server disclosure sits in the flat list and how the trash on its row relates to the "Only same Wi-Fi or my own server" switch (I3); Q3 grey or orange before the first live parent (I4). The night-mode quick toggle stays as is.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `device-setup`: "Role choice", "Start mode", "Parent pairing entry", "Automatic start with the default connection", "Baby kiosk", "Settings structure", "Settings closes when monitoring ends" and "Buttons in the connection row" are modified; ADDED are the default role following the pairings, the role default star, the unpaired role as a card, the single Settings route, Advanced and signaling-list behaviour, the Developer entry and the Quiet mode explanation.
- `connection-status`: "Parent ambient bar", "Baby unit edge indicator", "Monitoring notification text" and "Baby status line" are modified; ADDED are the baby parent-monitoring chip, the not-monitored kiosk bar and the baby parent-monitoring state table.
- `link-supervision`: "Escalation feedback per device" and "Deliberate stop is not an outage" are modified so the baby side points to the chip and bar of `connection-status`.
- `ui-appearance`: "Night mode" no longer lists the More sheet; "Fixed safety colours" adds the dim kiosk tokens; "Night mode never hides safety signals" covers the green bar and the chip.
- `web-client`: ADDED "Navigation parity with the app" and "Quiet mode explanation in the browser".

## Impact

- Android: `RoleHomeScreens.kt`, `SettingsScreen.kt`, `SettingsAdvanced.kt`, `ParentMonitorSheets.kt` (only the Settings row), `BabyMonitorScreen.kt`, `StatusBar.kt`, `KioskMark.kt`, `UiContract.kt` (new models), the monitoring notification text, the policy store (start mode migration).
- Web: `apps/web` role screen, Settings page, `ParentMonitorScreen.svelte`, kiosk, stores mirroring the contract.
- `locales/*.json` (new keys, `critical.json` for chip and notification keys); `docs/technical/ui-design.md` sections 8, 9 and 12.
- No core, relay or protocol change, no new dependency, no new permission. The baby chip reads the link states the core already exposes.
- Sequencing with active changes: design "Overlaps" and tasks section 0.
