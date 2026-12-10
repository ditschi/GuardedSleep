# Example map

Session: owner decisions of 2026-12-05 on the UX review (findings A1-A19, F1-F17, S1-S18). Only owner-confirmed examples are listed as `confirmed`; `confirmed (failure)` marks a failure-path example; the owner answered the seven open questions on 2026-12-05 (design "Owner answers"), so every example is confirmed. Numbers such as 8.1 are the owner's decision numbers. The kiosk bar size was corrected by the owner on 2026-12-05 to 160 x 22 dp (variant 16.3b; discarded 160 x 14, 160 x 18 and 160 x 28).

## Rule: With nothing paired the app always shows the role choice

### Examples

- confirmed: first start, no pairing in either role → the two large choices "Baby device" and "Parent device".
- confirmed: the only pairing was forgotten and the app is reopened → the role choice again, not an empty Home.
- confirmed: the parent chooses "Parent device", opens the scan screen and cancels with nothing paired → the role choice, not Home.
- confirmed: the role is stored only when the first pairing is saved; cancelling or abandoning setup leaves no role behind.

### Questions

- [x] Cancel returns to Home or the role choice? Role choice (owner 8.1).

### Seam

Kotlin acceptance DSL over TestPhones (start and pairing cancel); web: Vitest on the role route and Playwright.

## Rule: With exactly one role paired, Home shows the other role as one line

### Examples

- confirmed: only a parent pairing "Nursery" exists → Home shows the parent header with "Nursery" and below it one line "Use this device as a baby device too"; tapping it starts the baby setup.
- confirmed: only a baby pairing exists → the mirror line "Use this device as a parent device too".
- confirmed: both roles paired → no such line; both headers show their connections.

### Questions

- [x] Full empty header or one line? One line (owner 9.1).

### Seam

Kotlin UI journey (Robolectric) over saved pairings.

## Rule: The default role is a star on its role header

### Examples

- confirmed: both roles paired, parent is the default → the parent header has a filled star, the baby header an outline star; the app opens in the parent role.
- confirmed: tapping the outline star on the baby header makes baby the default (filled), the parent star becomes outline; the next start opens as baby.
- confirmed: the "Open at start - Change" link on Home no longer exists.
- confirmed: only one role paired → that role is the default, its star is filled and not tappable.

### Questions

- [x] Star, link or both? Star only, link removed (owner 10.3; 10.1, 10.2, 10.4 rejected).
- [x] Does the Settings row "Open at start" stay? Yes, kept, showing the default role and Connect automatically (owner, 2026-12-05).

### Seam

Kotlin UI journey; the stored start mode through the policy store in a DSL test.

## Rule: A Home connection row starts on a tap and has no Start pill

### Examples

- confirmed: the parent has the saved connection "Grandma's" → its row shows the name, the last-used line, a pencil, a trash and ⋮, and no Start pill (owner, 2026-12-09).
- confirmed: the parent taps the row "Grandma's" outside its buttons → monitoring of "Grandma's" starts.
- confirmed: the parent taps the pencil or the trash in the row → the rename or forget dialog opens and nothing starts.

### Questions

- [x] Keep the Start pill from `manage-saved-connections`? No: the whole row starts; pencil and trash stay inline (owner, 2026-12-09).

### Seam

Robolectric UI journey over saved pairings (`ConnectionRowJourneyTest`, `ConnectionRowNarrowJourneyTest`).

## Rule: "Ask every time" does not exist

### Examples

- confirmed: Settings › Open at start offers the default role (Baby unit, Parent unit) and "Connect automatically" for the parent, and no "Ask every time".
- confirmed (owner, 2026-12-05): a device whose start mode was "Ask every time" starts as the role it used last; with no history, as parent.
- confirmed: both roles paired and monitoring not active → the app opens on the default role's Home, never on a chooser.

### Questions

- [x] Remove "Ask every time"? Yes (owner 11.1).
- [x] Migration target: the role used last, fallback parent (owner, 2026-12-05).

### Seam

JVM test of the start-mode migration; DSL test of the start.

## Rule: The gear is the only way into Settings; More holds session actions only

### Examples

- confirmed: Home, parent monitor and baby monitor each show the gear top right; tapping it opens Settings.
- confirmed: the running parent More sheet lists the session actions end monitoring, test alarm and "Rename this connection" (action added by `manage-saved-connections`, which owns that spec text), plus the alert items owned by `rework-noise-alerting`, and no Settings row.
- confirmed (owner, 2026-12-05): Settings has no Connections page; rename and forget live on Home rows and in the monitor, as the owner removed them from Settings.
- confirmed: Home has no text link to Settings besides the gear.
- confirmed: on the parent monitor the status bar stays on top of Settings (unchanged); Back in Settings returns to where it was opened (unchanged).

### Questions

- [x] More sheet content? Session actions only (owner 19.1); gear only (owner 20.1; 20.2 rejected).
- [x] The night-mode choice leaves the More sheet and stays on the tool row and in Settings › Display (owner, 2026-12-05).

### Seam

Robolectric UI journey with testTags; Playwright for the web gear.

## Rule: Settings is flat, two levels at most

### Examples

- confirmed: parent device Settings shows Alerts, Display, Open at start, Name of this device, Check setup, Language, About, Advanced (and Developer in dev builds) as one list; each opens one page; no page opens a further page.
- confirmed: baby device Settings shows Sound detection, Quiet mode, Talk-back, Open at start, Name of this device, Check setup, Language, About, Advanced.
- confirmed: About shows version and licences and no "Limits" text (it is in SetupScreen).
- confirmed: a release build shows no Developer entry; a debug or dev build shows it as a main entry, not inside Advanced.
- confirmed: Settings closes when monitoring ends; this change modifies that requirement (no Open-at-start link on Home, Back from Settings › Open at start shows the Settings list).
- confirmed: Name of this device is edited in place in the list, not on its own page.

### Questions

- [x] Depth? Flat, 2 levels (owner 22.1); Limits out of About (24.1); Developer main entry (E4).

### Seam

Robolectric UI journey (page tree walk asserting depth); Vitest for the web page list.

## Rule: Advanced opens with one warning; signaling servers are a list

### Examples

- confirmed: opening Advanced shows one warning "Change advanced settings?" with Continue and Cancel; after Continue the page has no "Show advanced settings" switch.
- confirmed: Cancel returns to the Settings list.
- confirmed: signaling servers appear as rows with the server name as title, a "Default" chip on the project server and a small trash icon; the trash icon asks for confirmation and a confirmed removal deletes the row.
- confirmed (owner, 2026-12-09, Q1 A): the project server row has no trash icon and points to the "Only same Wi-Fi or my own server" switch in Advanced; a Connection block on top of Settings shows the project server disclosure. "Restore default" is gone, because nothing removes that row.
- confirmed (failure): saving an invalid URL is still rejected with an error (`device-setup` "Settings in Basic and Advanced").

### Questions

- [x] Warning twice or once? Once (owner 23.1).
- [x] Big Remove button or list? List with default chip and small trash icon (owner E5).

### Seam

Kotlin UI journey; JVM test of the list model; Vitest on the web list.

## Rule: The parent bar says "connected" with a green frame and one symbol

### Examples

- confirmed: link connected and verified → the bar has a green frame and a green background from the safety tokens, one symbol, and the words "Connected" with the baby device name; no extra link glyph.
- confirmed: Dusk, Day and night mode show the same green (fixed safety colours).
- confirmed: level 0 stays blue, level 1 orange, level 2 red (unchanged).
- confirmed (failure): a colour-blind parent still reads the state from the symbol and the word "Connected".

### Questions

- [x] Neutral or green? Green frame and background, one symbol (owner 6.1). Reverses "a coloured bar always means a change": Critical Reviewer applies.

### Seam

Roborazzi snapshot (recorded in the pinned image only) plus a JVM token test; Vitest and Playwright for the web bar.

## Rule: The baby device says whether the parent is monitoring

### Examples

- confirmed: a verified parent device is connected and listening → green chip "Parent is monitoring".
- confirmed: the parent stopped monitoring on purpose → orange chip "Parent isn't monitoring" at once.
- confirmed (owner, 2026-12-09, Q3 A): no parent connected yet, or the last connected parent reconnecting below level 2 → grey chip "Waiting for a parent device"; the last connected parent at level 2 (`link_lost`) → orange chip "Parent isn't monitoring".
- superseded (owner, 2026-12-05, replaced 2026-12-09 by Q3 A): orange from the first second without a live, verified parent.
- confirmed (owner, 2026-12-05) (failure): a verified parent whose heartbeat goes stale → the chip leaves green when the core leaves `connected` and never stays green on stale state.
- confirmed: chip wording and colours are the same on the dimmed kiosk and at touch-wake brightness.
- confirmed (owner, 2026-12-05): after unlock the baby device shows which parent device is monitoring (from `baby-hub-five-parents`); never a name in the chip.

### Questions

- [x] Colours and wording (owner 15.1).
- [x] Grey while waiting or reconnecting, orange on a deliberate stop or `link_lost` (owner, 2026-12-09, Q3 A; replaces "orange from the first second", owner Q1 of 2026-12-05) and no name in the chip, names only after unlock (owner Q2).

### Seam

Kotlin acceptance DSL over TestPhones (baby side status); Vitest and Playwright for the web kiosk.

## Rule: The kiosk bar is 160 x 22 dp and orange when the parent is not monitoring

### Examples

- confirmed: connected with a verified parent monitoring → a green bar 160 x 22 dp in the kiosk, colour within the kiosk luminance cap, at the same brightness limit as today.
- confirmed: level 1 → dashed top edge; level 2 → full frame with slow pulse (unchanged shapes).
- confirmed: the last connected parent deliberately stopped → a dimmed orange bar instead of nothing; shape: split in the middle so it differs from the green bar without colour (owner Q4).
- confirmed: with two parent links, the bar stays green while one of them is connected; the best link sets the mark.
- confirmed (owner, 2026-12-09, Q3 A): one state table for chip and bar (`connection-status` "Baby parent-monitoring state table", design section 6); before the first live parent and while the last one reconnects the bar keeps the level marks and the chip is grey.
- confirmed: the dimmed kiosk is never brighter than `KioskMinBrightness`.
- confirmed: discarded sizes 160 x 14, 160 x 18 and 160 x 28 dp.

### Questions

- [x] Size: 160 x 22 dp (owner 16.3b; 16.1, 16.2, 16.4 rejected).
- [x] Orange bar shape: split (owner, 2026-12-05).

### Seam

JVM test of the mark model (size, colour luminance, shape per state); Roborazzi in the pinned image.

## Rule: A parent app that was swiped away keeps monitoring and says so

### Examples

- confirmed: the parent swipes the app from recents while monitoring → monitoring continues, and the persistent notification reads "Monitoring continues when you close the app" next to the connection state.
- confirmed: the baby device keeps showing "Parent is monitoring" while the swiped-away parent stays connected.
- confirmed: tapping the notification opens the monitor; Stop still asks the confirmation.

### Questions

- [x] Keep running with a hint? Yes (owner 7.1).

### Seam

Kotlin test of the notification text builder; DSL test that the link outlives the activity.

## Rule: Quiet mode explains itself

### Examples

- confirmed: the baby device's Settings › Quiet mode page, the parent monitor's "Baby device is in Quiet mode" line and the baby touch-wake detail show "Calls and messages won't ring or buzz this device." when Quiet mode is on.
- confirmed: the baby awake screen keeps its existing line (`complete-scenarios-audio-monitoring`); no duplicate line is added there.

### Questions

- [x] Explanation line (owner 17.1).
- [x] The line says "device" (owner, 2026-12-05).

### Seam

JVM test of the copy key use; Robolectric UI journey.

## Rule: The web client follows the same rules where it has the surface

### Examples

- confirmed: the web persists no pairing and no default role, so the role screen is always `/`; its one in-memory connection row follows the Android row rules (a row tap starts, no Start pill).
- confirmed: the web Settings page has the gear as its only route.
- confirmed: the web parent bar, baby chip, kiosk bar and signaling list behave as on Android; the "Only same Wi-Fi or my own server" switch stays.
- confirmed: a browser parent monitoring an Android baby in Quiet mode shows the explanation line in its silence block; a browser baby has no Quiet mode and shows no line.

### Questions

- [x] Android and web in one change (owner 25.1).

### Seam

Vitest (logic, models) and Playwright (axe, ids) next to the Android tests.
