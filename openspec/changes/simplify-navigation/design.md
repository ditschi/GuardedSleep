## Context

The UX review of 2026-12-04/05 (three independent paths: first start, daily use, night and failure) found 19 navigation findings, 17 flow findings and 18 screen findings. The owner decided the answers on 2026-12-05. This design records how they are built, on Android and on the web client in one change (owner decision 25.1), without core, relay or protocol changes.

Relevant facts about today's code and specs:

- Role choice, start mode and the Home "Open at start - Change" link live in `RoleHomeScreens.kt` (`home_open_at_start`, `home_settings`, `role_title`); "Ask every time" is the default start mode (`device-setup` "Start mode").
- Settings is reached from the gear, from the parent More sheet (`parent_settings` in `ParentMonitorSheets.kt`) and from Home; `SettingsAdvanced.kt` has a "Show advanced settings" switch with its own warning, and a large "Remove" button per signaling server (`settings_url_$index`).
- The parent bar's connected state is neutral with a green dot and a link symbol (`StatusBar.kt`); the kiosk bar is 44 x 6 dp (`KioskMark.kt`, `KioskBar`) at `KioskMinBrightness = 0.01f`.
- The web client has no Home, no saved pairings and no default role; the role screen is always `/`; Settings is one scrolling page; it has a kiosk with a bar mark and no Quiet mode.

## Goals / Non-Goals

**Goals:** one decision per question (which role, which default, how to reach Settings); a bedside glance that says "all is well" for both devices; no new concepts for the user.

**Non-Goals:** the alert chip, pause/resume and the More sheet's alert items (`rework-noise-alerting`); rename and delete icons, default names, button labels and the device name sent to the peer (`manage-saved-connections`); start warning tones (`quiet-until-first-connection`); gear and battery glyphs and the level freeze (`fix-field-test-audio`); the night-mode quick toggle; any core, relay or protocol change.

## Decisions

Numbers such as 8.1 are the owner's decision numbers of 2026-12-05.

### 1. Role choice and the default role (8.1, 9.1, 10.3, 11.1)

- The start decision is a pure function of three stored facts: paired roles, default role, running role. No paired role means the role choice (also after Cancel and after the last forget); the default role is stored with the first saved pairing, not when the user taps a role card.
- One paired role: that role is the default and Home shows the other role as one line.
- Two paired roles: a star on each role header (filled = default, outline = tap to make default). The star is a 48 dp button with a screen reader description ("Opens first" / "Open {role} first").
- "Ask every time" and the Home link "Open at start - Change" are removed. Settings › Open at start stays a row (owner, 2026-12-05).

**Options for the default role control (owner picked 10.3):**

- 10.1 keep the link under the header. Pros: no change. Cons: a text link that sounds like a mode; kept the "Ask every time" idea alive.
- 10.2 a "default" chip. Pros: visible. Cons: a chip is read as status, not as a button.
- 10.3 star on the header. Pros: one symbol, state and control in one place, works with one or two roles. Cons: a star can be read as "favourite" (it means that). **Recommendation (chosen by the owner).**
- 10.4 drag to reorder the headers. Pros: none that a user needs. Cons: gesture without alternative (`ui-appearance`).

### 2. One route into Settings, session-only More sheet (19.1, 20.1)

The gear top right is the only entry on Home and on both monitors. The More sheet loses its Settings row and holds session actions only (Stop monitoring, Black screen, Close; the alert items arrive from `rework-noise-alerting`). The running parent More sheet lists end monitoring, test alarm and "Rename this connection" (added by `manage-saved-connections`, which owns that spec text). The night-mode choice also leaves the sheet because it is not a session action (owner, 2026-12-05; the tool row and Settings › Display remain). Gear glyph changes belong to `fix-field-test-audio`.

**Discarded:** 20.2 (gear plus a Settings row in More): two routes to one place, the exact duplication the review found.

### 3. Start mode migration (11.1)

A device that stored "Ask every time" starts, after the update, as the role it used last; with no history, as parent (owner, 2026-12-05). The migration runs once in the policy store and writes only the default role. No pairing is touched.

- **Option A (recommended):** last used role, fallback parent. Pros: least surprise, no data needed beyond what the device keeps. Cons: needs the "last used role" to exist; where it does not, parent is a guess.
- **Option B:** always parent. Pros: simplest. Cons: a baby tablet that was set to "Ask every time" would open as a parent.
- **Option C:** show the role choice once more. Pros: honest. Cons: the very chooser the owner removed, and it would show with pairings present, against 8.1.

### 4. Flat Settings (22.1, 23.1, 24.1, E4, E5)

- The Settings list shows the rows of `device-setup` "Settings structure"; each row opens one page that opens no further page. Pages that today nest (Alerts › tone, Advanced › servers) become sections of their page.
- Advanced opens with one warning dialog; the in-page "Show advanced settings" switch and its second warning are removed. The unlock lives only while the page is open (no stored flag), so the next entry warns again.
- Signaling servers: rows of title (host name; "Project server" for `gs.mydata.rocks/signaling` uses the existing locale key), a "Default" chip on the project server, a 48 dp trash icon with a confirmation dialog ("Remove {server}?" with Keep and Remove, equal size). "Restore default" is a text button below the list, shown when the project server is not in the list. Removing the last row is allowed (the off switch of `alpha-connection-model` already allows an empty set); the list then says "No server set".
- Developer: its own row in debug and dev builds only (the `BuildConfig.DEBUG` flag that `AppDefaults.signalingUrls` already uses); web has no Developer page.
- "Limits" is removed from About; the text stays in SetupScreen.

### 5. The connected parent bar (6.1)

Connected is rendered with the fixed safety green: a 2 px green frame and a green background from `SafetyColors` (`--safety-ok` and its container on the web), one symbol (the dot and check; the extra link glyph goes), the words "Connected" and the baby device name. Level 0 blue, level 1 orange, level 2 red are unchanged. Dusk, Day and night mode use the same green (`ui-appearance` "Night mode never hides safety signals" now covers the green bar as well: its colours are fixed).

This reverses "a coloured bar always means a change" (`connection-status`). The Critical Reviewer applies; see the review history.

**Options:**

- Keep neutral (status quo). Pros: calm, a coloured bar always means a change. Cons: the owner found the state hard to read at a glance, and the colour-blind parent already relies on symbol and words.
- Green frame and background, one symbol. Pros: instant read, consistent with the baby chip. Cons: a permanently coloured bar at night. Mitigation: the green background is a dark container tone, not a bright fill; contrast of words is at least 7:1 (`ui-appearance`). **Recommendation (chosen by the owner, 6.1).**
- Green frame only. Pros: calmer. Cons: still easy to miss; the owner did not choose it.

### 6. Baby device tells whether the parent monitors (15.1)

The chip reads the state the core already exposes to the platform: verified parent present, parent stopped (`PEER_STOPPED`), link level. No new protocol message. States:

| State                                          | Chip                                                  |
| ---------------------------------------------- | ----------------------------------------------------- |
| live verified parent, fresh heartbeat          | green "Parent is monitoring"                          |
| parent stopped on purpose                      | orange "Parent isn't monitoring"                      |
| no live verified parent, from the first second | orange "Parent isn't monitoring" (owner Q1, option B) |

Text and colour families are the same bright and dimmed; the dimmed variant stays within the kiosk luminance cap (`#5A1414`), so "green" on the dimmed kiosk is the dim safety green at kiosk brightness, not a bright fill. After unlock the baby shows which parent device monitors; this is delivered with `baby-hub-five-parents` ("Who is listening after unlock"); this change adds no name to the chip (owner, 2026-12-05).

### 7. Kiosk bar 160 x 22 dp and the orange bar (16.3b)

The verified-parent bar grows from 44 x 6 dp to 160 x 22 dp (owner variant 16.3b, corrected on 2026-12-05) at the same brightness limit (`KioskMinBrightness`, luminance cap). When the parent stopped on purpose, the dimmed kiosk shows an orange bar of the same size in place of nothing; shape differs from the green bar so the two are distinguishable without colour (split in the middle, owner 2026-12-05). Level 1 (dashed top edge) and level 2 (frame with slow pulse) are unchanged. The needs-attention square stays next to the bar.

**Size options (owner chose 16.3b):**

- 160 x 14 dp. Pros: calmer. Cons: smaller than the owner wanted to see across a room.
- 160 x 18 dp. Pros: close. Cons: replaced by the owner's correction.
- **160 x 22 dp. Pros: readable from a doorway and still a bar, not a block. Cons: more lit area on a dark kiosk. Mitigation: unchanged luminance cap. Recommendation (chosen).**
- 160 x 28 dp. Pros: most visible. Cons: reads as a banner and adds light in the nursery.

### 8. Parent monitoring after swipe-away (7.1)

The foreground service already survives the activity. The change makes it visible: the persistent notification says "Monitoring continues when you close the app" next to the connection state, and the baby chip keeps "Parent is monitoring". Coordinate the baby-side name with `baby-hub-five-parents`. No change to Stop (confirmation stays).

### 9. Quiet mode explanation (17.1)

One line, "Calls and messages won't ring or buzz this device.", under the Quiet mode state in Settings › Quiet mode, on the parent's meta line `silenceMeta` (web: `parent_silence_state`) and in the baby touch-wake detail. The baby awake screen keeps `everydayPhone` from `complete-scenarios-audio-monitoring` (not duplicated). The wording says "device", never "phone" (AGENTS.md, copy rule; owner, 2026-12-05).

## Web parity

| Rule                                  | Web today                                                                            | In this change                                                       |
| ------------------------------------- | ------------------------------------------------------------------------------------ | -------------------------------------------------------------------- |
| No pairing → role choice, Cancel back | role screen is `/` always, nothing stored                                            | no change; Playwright guard (no role in storage)                     |
| Other role line, default star, no Ask | no Home, no default role                                                             | not applicable; recorded in `web-client` so nobody adds them         |
| Gear only route into Settings         | one gear, one page                                                                   | assert that no second route exists                                   |
| Flat Settings, Advanced warning once  | one page, Advanced section with its switch                                           | one warning, switch removed, signaling list with chip and trash icon |
| Green parent bar                      | same bar tokens                                                                      | same style through `--safety-*`                                      |
| Baby chip and 160 x 22 bar            | kiosk with the bar mark                                                              | same states and ids                                                  |
| Quiet mode line                       | no Quiet mode                                                                        | not applicable                                                       |
| Swipe-away hint                       | n/a (tab close ends monitoring, shown in `web-client` "Background loss is reported") | not applicable                                                       |

## Copy keys planned (en master, `locales/en.json`; every other locale `machineTranslated`)

| Key (nested path)                   | English                                                                 | critical |
| ----------------------------------- | ----------------------------------------------------------------------- | -------- |
| `home.otherRoleBaby`                | Use this device as a baby device too                                    | no       |
| `home.otherRoleParent`              | Use this device as a parent device too                                  | no       |
| `home.defaultStarOn`                | Opens first                                                             | no       |
| `home.defaultStarOff`               | Open {role} first                                                       | no       |
| `settings.advanced.warning.*`       | existing text, now shown once                                           | no       |
| `settings.signaling.defaultChip`    | Default                                                                 | no       |
| `settings.signaling.remove`         | Remove {server}?                                                        | no       |
| `settings.signaling.restoreDefault` | Restore default                                                         | no       |
| `settings.signaling.none`           | No server set                                                           | no       |
| `settings.deviceName.title`         | Name of this device (text and page owned by `manage-saved-connections`) | no       |
| `settings.developer.title`          | Developer                                                               | no       |
| `status.babyChip.monitoring`        | Parent is monitoring                                                    | yes      |
| `status.babyChip.notMonitoring`     | Parent isn't monitoring                                                 | yes      |
| `status.parentBar.connected`        | reuses the existing "Connected" key                                     | yes      |
| `notification.parent.continues`     | Monitoring continues when you close the app                             | yes      |
| `quiet.explainer`                   | Calls and messages won't ring or buzz this device.                      | no       |

Removed keys: `home.openAtStart` ("Open at start: {mode} · Change"), the "Ask every time" option, the second Advanced switch labels, About "Limits". Generated locale output stays uncommitted.

## Test ids (stable, snake_case, shared by Android `testTag` and web `data-testid`)

| Id                                                                                                         | Where                                                                                                                                                       |
| ---------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `role_default_star_parent`, `role_default_star_baby`                                                       | the star on each role header                                                                                                                                |
| `role_other_line`                                                                                          | the one-line other role on Home                                                                                                                             |
| `settings_gear`                                                                                            | gear on Home and both monitors (`home_settings`, `parent_settings` and `baby_settings` are replaced)                                                        |
| `settings_row_<name>`                                                                                      | each row of the flat list (`connections`, `alerts`, `display`, `open_at_start`, `device_name`, `check_setup`, `language`, `about`, `advanced`, `developer`) |
| `settings_device_name`                                                                                     | the row "Name of this device" on both roles; behaviour and the spec text of its page belong to `manage-saved-connections`                                   |
| `monitor_more_rename`                                                                                      | "Rename this connection" in the running parent More sheet; added and specified by `manage-saved-connections`, kept here                                     |
| `advanced_warning_continue`, `advanced_warning_cancel`                                                     | the single warning                                                                                                                                          |
| `signaling_row_<index>`, `signaling_default_chip`, `signaling_delete_<index>`, `signaling_restore_default` | server list (replaces `settings_url_$index`)                                                                                                                |
| `parent_bar`                                                                                               | the status bar; its state is exposed as `connected`, `connecting`, `lost`                                                                                   |
| `baby_chip_monitoring`, `baby_chip_not_monitoring`                                                         | the baby chip                                                                                                                                               |
| `kiosk_bar_ok`, `kiosk_bar_stopped`                                                                        | the 160 x 22 bars                                                                                                                                           |
| `quiet_explainer`                                                                                          | the Quiet mode line                                                                                                                                         |

Maestro flows and Playwright select by these ids, never by copy text.

## Overlaps with active changes

| Change                                  | Overlap                                                                                                                                                                                 | Resolution                                                                                                                                      |
| --------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `alpha-field-test-feedback`             | its text of "Parent pairing entry" is newer than the main spec                                                                                                                          | archive it first; this delta then modifies the merged text                                                                                      |
| `alpha-connection-model`                | Settings Basic/Advanced rows                                                                                                                                                            | this change supersedes the row layout; the off switch stays                                                                                     |
| `manage-saved-connections`              | Home rows, ⋮ sheet, icons, labels                                                                                                                                                       | not edited here except the Start pill (section 10); rows keep their other ids; the star sits on the header                                      |
| `baby-hub-five-parents`                 | who listens after unlock, touch-wake count                                                                                                                                              | name shown there; chip here                                                                                                                     |
| `rework-noise-alerting` (PR #152)       | More sheet alert items, `ParentModel.kt`, `ParentMonitorBanners.kt`                                                                                                                     | not touched; More loses only the Settings row and the night choice                                                                              |
| `complete-scenarios-audio-monitoring`   | `everydayPhone` awake line                                                                                                                                                              | not duplicated                                                                                                                                  |
| `manage-saved-connections`, device name | adds the setting "Name of this device" on both roles (owner M4b, M5b, 2026-12-05): the name sent to the peer, empty means no name, never the phone model                                | this change lists the row next to "Open at start" in the flat list; `manage-saved-connections` owns the behaviour and the spec text of its page |
| `manage-saved-connections`, More sheet  | adds the session action "Rename this connection" to the running parent More sheet; the owner removed rename and forget from Settings › Connections, so Settings has no Connections page | this change lists the action in "session actions only"; `manage-saved-connections` owns the spec text of that action                            |
| `quiet-until-first-connection`          | start warning tones                                                                                                                                                                     | not touched                                                                                                                                     |
| `fix-field-test-audio`                  | "Settings closes when monitoring ends", gear glyph, level freeze; its scenario "Back after the Open-at-start link"                                                                      | referenced; that scenario becomes moot when the link goes (fix it when both land)                                                               |

## Owner answers (2026-12-05)

All seven questions are answered; the answers are folded into the artifacts.

1. **Chip timing: option B.** The baby chip is orange "Parent isn't monitoring" from the first second without a live, verified parent. Green only with a live verified parent and a fresh heartbeat; the stale-state guard stays.
2. **Parent names:** only after unlock via `baby-hub-five-parents`, never in the chip.
3. **"Ask every time" migrates** to the last used role, falling back to parent.
4. **Orange kiosk bar:** split shape.
5. **Quiet mode line:** "device" wording.
6. **Settings row "Open at start":** kept.
7. **Night choice:** dropped from the More sheet.

### 10. Home rows without a Start pill (owner, 2026-12-09)

`manage-saved-connections` built each Home row with a strip of Start pill, pencil, trash and, on the parent, ⋮ (`ConnectionRow.kt` `StartPill`). The owner decided on 2026-12-09: the row has no Start pill; tapping the whole row outside its buttons starts the connection (as `device-setup` "Connection choice per role" already says); the pencil (rename) and trash (forget) stay inline in the row, and the parent ⋮ stays. `device-setup` "Buttons in the connection row" is modified accordingly. The row already starts the connection on a tap and carries the start label for TalkBack, so only the pill goes: `StartPill` and its test id `home_start_<role>_<id>` (used by `ConnectionRowJourneyTest`, `ConnectionRowNarrowJourneyTest` and `CalmSettingsTests`) are removed; the filled pill also marked the selected connection, so that cue moves to the row (for example its container tone). The web Home rows have no pill; nothing changes there.

## Discarded alternatives

- **Keep the Start pill on every Home row** (as built by `manage-saved-connections`). Pros: a visible start target. Cons: a second start target next to the row itself, which already starts the connection; one more element in a row that must fit 360 dp at 200 % font scale (owner, 2026-12-09).

- **Neutral chip for the first about 20 s (former recommendation to Q1).** Pros: a normal start does not look like a fault; fewer false alarms for the person who sets the tablet up. Cons: for 20 s the baby device claims nothing, and silence cannot be told from a missing chip. The owner prefers immediate honesty and chose option B.

- **10.1, 10.2, 10.4** for the default role control (section 1).
- **16.1, 16.2, 16.4** for the kiosk bar. 16.1 keeps 44 x 6 dp; 16.2 a bigger glyph instead of a bar; 16.4 a status word on the kiosk. Pros: smaller or no new mark. Cons: not visible across a room, a new text element on a kiosk that must stay near-black, a second mark competing with the status line. Bar sizes 160 x 14, 160 x 18 and 160 x 28 dp (section 7).
- **15.2** a chip only when something is wrong. Pros: calmer. Cons: silence cannot be told from a chip that failed to draw.
- **20.2** gear plus a Settings row in More (section 2).
- **A second Home screen for a single role** (instead of the one line). Pros: symmetric. Cons: an empty header is a dead end the owner declined (9.1).
- **Keep "Ask every time" behind Advanced.** Pros: nothing lost. Cons: keeps the concept the owner removed (11.1).

## Risks / Trade-offs

- A green bar all night is lit area on the parent device; mitigated by a dark container tone and fixed contrast. Day scheme: the same green, which `ui-appearance` "Fixed safety colours" already requires for the ok hue.
- The chip adds a parent-state claim on the baby device; it must never show green on stale state. The chip is driven by the same verified-parent flag that drives the green bar and clears with the link loss timeout; the failure scenario is tested.
- Settings pages become denser; the depth test and the 48 dp rule guard accessibility.
- The 160 x 22 dp bar is the brightest mark on the kiosk; the luminance cap test and the `KioskMinBrightness` test stay as the guard.

## Migration Plan

- Start mode: one-time migration in the policy store (section 3); no pairing touched; rollback is the previous app version reading the stored default role as a role start mode (it accepts _Baby unit_ and _Parent unit_).
- Removed keys: locale catalogue and `lint-ui-literals` keep passing after task 9.
- Specs: MODIFIED requirements carry full text; archive after `alpha-field-test-feedback` and `manage-saved-connections` (tasks 0).

## Review history

**Round 1, 2026-12-05 (UX, Product Owner, Critical Reviewer on the proposal and delta specs).** Findings and answers:

- **CRITICAL (Critical Reviewer) - the green bar reverses "a coloured bar always means a change".** Answer: owner decision 6.1 stands. The "change" argument is replaced by "the state is readable at a glance"; the spec now requires symbol and word, a dark container tone and fixed colours in all schemes, so colour never carries the state alone. The Purpose line of `connection-status` is unchanged. Scenario "Colour-blind parent at the bedside" added.
- **CRITICAL - the chip must not claim "Parent is monitoring" on stale state.** Answer: driven by the verified-parent flag with the link timeout; failure scenario "Parent stopped on purpose" and "Swiped-away parent app" cover both directions.
- **IMPORTANT - 160 x 22 dp raises the brightest kiosk mark by area, not by luminance.** Answer: the luminance cap and `KioskMinBrightness` stay; a JVM test asserts size, colour and cap per state.
- **IMPORTANT - "Ask every time" migration could open a baby tablet as a parent.** Answer: last used role, fallback parent (Q3); the scenario "Update from Ask every time" covers it.
- **IMPORTANT - removing the Home link strands users who wanted another default.** Answer: the star is on the header and the Settings row stays (Q6).
- **IMPORTANT (UX) - the star may be read as favourite.** Answer: accepted, it means "opens first"; the screen reader text says so.
- **IMPORTANT (PO) - night mode in More conflicts with 19.1.** Answer: removed from More; raised as Q7 because the owner did not name it.
- **MINOR - web parity is vacuous for the role rules.** Answer: recorded once in `web-client` so nobody adds Home or a default role to the web.
- **MINOR - Quiet mode copy says "phone" in the owner's words.** Answer: "device" per the copy rule; raised as Q5.

**Owner answers, 2026-12-05.** Q1 option B (orange from the first second, no grace; the stale-state guard of the CRITICAL finding stays); Q2-Q7 as recommended. The one new cross-change item: `manage-saved-connections` adds "Rename this connection" to the running parent More sheet and the owner removed rename and forget from Settings › Connections; the Settings tree now has no Connections page and the More sheet lists that action. No open questions remain.
