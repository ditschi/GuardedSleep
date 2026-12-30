# Example map

Status: The owner answered Q1–Q10 with yes on 2026-12-26, which confirms the examples of those rules. Q11–Q14 are answered; no question is open.

## Rule: Dusk uses the Horizont tokens and no scheme colour comes near a safety hue

### Examples

- confirmed: Dusk background is `#0D0B16`, text `#EDEAF6`, accent `#B7A6F5`; body text reaches at least 4.5:1 and the monitor state words at least 7:1 on every surface they stand on.
- confirmed: the token check finds every Dusk and Day colour at least 20° from the hues of info (213°), warning (25°), alert (5°), caution (45°) and ok (146°); the logo is exempt.
- confirmed (failure): a scheme colour of hue 200° (13° from info) makes the token check fail.

### Questions

- [x] Q1 Are the eight token values of `design.md` D1 the Dusk scheme, with Day derived from the same roles and night mode unchanged? Yes (owner, 2026-12-26).

### Seam

Token tests: JVM unit test on the Kotlin colours and Vitest on `theme.css`. They do not catch a component that hard-codes a colour; the literal lint and snapshots do.

## Rule: Both clients use the two bundled typefaces and load no font from a third party

### Examples

- confirmed: headlines and the outage counter use Bricolage Grotesque, running text Atkinson Hyperlegible Next; counters and clock times keep tabular numerals.
- confirmed: the web client in local PC mode without internet shows both typefaces and sends no font request outside its own origin.
- confirmed (failure): a script the typefaces do not cover (Japanese) falls back to the system font and stays readable.

### Questions

- [x] Q2 Are these two typefaces the choice, replacing Plus Jakarta Sans everywhere? Yes (owner, 2026-12-26).

### Seam

Playwright (`apps/e2e`) for the web request check; a JVM resource test for the bundled Android fonts.

## Rule: The connected status bar is a line, every other state keeps its filled safety colour

### Examples

- confirmed: connected, Dusk: the bar shows a green link symbol and "Connected · {baby device name}" on the scheme surface, without frame and fill.
- confirmed: connected in Day and in night mode: the symbol keeps the same fixed green.
- confirmed (failure): link down for 25 s: the bar is filled orange with the 2 px outline, the broken-link symbol and "Can't reach … · Still trying", exactly as today.

### Questions

- [x] Q3 May the connected bar lose its green frame and background, which the last redesign required in every scheme? Yes (owner, 2026-12-26).

### Seam

Kotlin acceptance DSL for the bar model plus a Roborazzi snapshot; Vitest for the web bar classes.

## Rule: At level 1 the whole monitor takes the warning palette

### Examples

- confirmed: link down for 25 s: background `#1C1008`, a framed headline "No connection" with a warning triangle and the line that the child cannot be heard, the outage time "25 s", no sound and no vibration; Listen and Talk are dimmed and say "not connected".
- confirmed: link down for 70 s: the red full-screen connection alert replaces it, as today.
- confirmed (failure): night mode on and link down for 25 s: the monitor shows the same warning palette, not night colours.
- confirmed: a link that never connected in this run has been running for 25 s: the monitor takes the same warning palette and the bar says "Not connected yet" (Q5).
- confirmed: link back at 40 s: the monitor returns to the scheme at once and shows the restored notice as today.

### Questions

- [x] Q4 Does level 1 tint the whole monitor (not only the bar), without any sound or vibration? Yes (owner, 2026-12-26).
- [x] Q5 Does a link that never connected in this run ("Not connected yet" at 25 s) get the same tint? Yes (owner, 2026-12-26).

### Seam

Kotlin acceptance DSL (level from the core through the contract model) and a Roborazzi snapshot; Vitest for the web view model. The emulator gate is not needed: nothing here depends on Doze or the lock screen.

## Rule: The monitor leads with the state words and shows noise by shape

### Examples

- confirmed: connected and quiet since 02:00: the largest text reads "All quiet", "since 02:00" stands below it, and the strip shows one minute with a dashed line labelled "Alarm".
- confirmed: sound above the alarm line: the part above the line is drawn as a filled shape in the alert palette colour; below the line it stays an outline.
- confirmed (failure): the level is unknown (no data): the strip draws no line and no fill and says that no sound comes in, as today.

### Questions

- [x] Q6 Is "All quiet" as the largest text, with the time below, and the filled shape above the alarm line the monitor's look? Yes (owner, 2026-12-26).

### Seam

Roborazzi snapshots with fixed strip data; Vitest for the strip's path builder. The acceptance DSL covers "All quiet" as today.

## Rule: Listen, Talk and Quiet never change their place

### Examples

- confirmed: calm monitor: Listen is bottom left, Talk bottom right, Quiet a full-width bar below both.
- confirmed: a noise alert runs: the three controls have the same bounds as on the calm monitor; Quiet is filled.
- confirmed: Quiet runs until 03:12: the three controls have the same bounds; the Quiet bar shows its running state.
- confirmed (failure): text size 200 %: the three controls keep their order and stay fully on screen, and the body above them scrolls.

### Questions

- [x] Q7 Is this the dock (two tiles above, Quiet below), with the child-state controls staying where they are built today? Yes (owner, 2026-12-26).

### Seam

Compose UI test comparing the bounds of the three test tags across states; Playwright for the web dock.

## Rule: Settings rows carry a leading symbol

### Examples

- confirmed: a parent device opens Settings: the rows Alerts, Display, Open at start, Name of this device, Check setup, Language, About and Advanced each start with a symbol of at least 20 dp in a round tile; row order and targets are unchanged.

### Questions

- [x] Q8 Do all Settings rows get a leading symbol, with the structure unchanged? Yes (owner, 2026-12-26).

### Seam

Roborazzi snapshot of the Settings list; Vitest for the web row.

## Rule: The mark is logo variant A and it shows in the app

### Examples

- confirmed: the launcher icon, the PWA icon and the website show variant A in sage and cream on the night tile.
- confirmed: Home and the role screen show the mark at 28 dp next to the name "GuardedSleep"; the monitor shows no mark.

### Questions

- [x] Q9 Is variant A in the original sage and cream the logo, and does it appear on Home and the role screen only? Yes (owner, 2026-12-26).

### Seam

A test that compares the generated brand assets with their source; Roborazzi snapshot of Home.

## Rule: In a wide window the web monitor uses two columns

### Examples

- confirmed: window 1280 px wide: state words and strip fill the left column, Listen, Talk and Quiet stand in a right column of 320 px; the status bar spans both.
- confirmed: window 800 px wide: the phone layout.
- confirmed (failure): sound not unlocked in a 1280 px window: the sound gate covers both columns and leaves the status bar visible.

### Questions

- [x] Q10 Is 960 px the width from which the two columns apply? Yes (owner, 2026-12-26).
- [x] Q11a Is the mockup's Home ("Who are you listening to tonight?") part of this change? No: the owner first wanted it as drawn, then asked for three reviews and to keep the built Home unless something is clearly better; all three rejected it (2026-12-26).
- [x] Q11 Does the mockup's first-start order (role first, permissions after, per role) come with this change? No, and not into the backlog either: all permissions are asked at the first start, before the role choice, so that the device can take both roles later without a new prompt (owner, 2026-12-26; a tired parent who switched roles late in the evening had to grant permissions by hand).

### Seam

Playwright at 1280 px and 800 px viewports.

## Rule: A baby device starts from a button that says so

### Examples

- confirmed: a device paired only as a baby device, with the parent devices "Anna's phone" (last used yesterday) and "Ben's phone", opens Home: the baby card shows the filled button "Start as baby device" under its header, and a tap starts the baby role exactly as a tap on the row "Anna's phone" does today.
- confirmed: a device paired in both roles with the parent card as favourite: the parent card is first and unchanged, and the baby card below it carries the same button.
- confirmed (failure): the microphone permission is missing: the button reads "Allow microphone" and nothing starts until it is granted.
- confirmed (failure): no parent device is paired: the baby card shows no start button, only "Add parent device".

### Questions

- [x] Q12 Does the baby card get the button "Start listening" (per card, not one pinned button for the whole screen), with everything else on Home as built? Yes: the owner saw both frames drawn and accepted them (2026-12-26). The owner confirmed the two failure examples above on 2026-12-26 ("yes, all seven").
- [x] Q13 Does the baby role stay without automatic start? Yes, nothing changes there (owner, 2026-12-26).

### Seam

Kotlin acceptance DSL (what starts, in which role); Roborazzi snapshot of Home; Playwright for the web baby row.

## Rule: The first-start permission screen has no "Allow all"

### Examples

- confirmed: a fresh install shows the six rows (microphone, camera, notifications, full-screen alerts, Do Not Disturb access, background operation); each open row has its own "Allow", there is no "Allow all" button, and a line counts "2 of 6 allowed" after the microphone and the camera were allowed.
- confirmed: the user taps "Allow" on the row "Do Not Disturb access": only that system setting opens, and on return the row reads "Allowed" and the count is one higher.
- confirmed (failure): four rows are still open and the user taps "Continue": the role choice opens, and the open rows show later in the checklist with the same reasons.

### Questions

- [x] Q14 Does "Allow all" go, so that the user ticks every permission off one by one? Yes (owner, 2026-12-26): Android cannot grant everything in one step, so the button promised more than it did.

### Seam

Compose UI test of the permission screen with a fake permission state; the acceptance DSL does not cover system dialogs.

## Owner decisions for the unattended run (2026-12-26)

The owner answered "yes, all seven" to these, so that the change can be applied without further questions:

- [x] Pull requests of this change merge by auto-merge (squash) once CI is green.
- [x] The two font families may be downloaded from the official Google Fonts repository; on a licence or numeral problem Plus Jakarta Sans stays for the affected part.
- [x] A `CRITICAL` finding of the Critical Reviewer against the connected line or the level 1 tint keeps the built variant for that point; the owner is told the next day.
- [x] Day is derived from the Horizont roles by the contrast rules; it is not drawn.
- [x] Order if the night is too short: tokens and typefaces, status bar and level 1, monitor and dock, start button, permissions, Settings symbols and logo, web two-column layout.
- [x] On an unclear point three independent agents are asked and their common line is taken; a point that touches alert behaviour or the security model is not built and waits for the owner.

## Answers to the Critical Review (2026-12-27)

Review: `review-critical.md` (no `CRITICAL` finding). The owner delegated these answers for the unattended run (decisions of 2026-12-26 above); each added example is confirmed under that rule and is listed in the morning report.

- confirmed (I1): poor or slow link quality, and the other parent leaving, keep the bar in its connected state; the old wording "stays green" goes.
- confirmed (I2, failure): the core reports `mic_silent` while connected: the largest text says the device can't hear the room, not "All quiet".
- confirmed (I3): Quiet runs until 03:12 and the link has been down for 25 s: the tinted monitor still shows "Quiet until 03:12", its banners, More and "Stop monitoring"; only Listen and Talk are disabled.
- confirmed (I4, failure): the tinted monitor and the baby battery alert are told apart by headline and symbol; the tinted monitor has no filled pinned action.
- confirmed (I5): "Stop monitoring" stays visible below Quiet without scrolling, More opens from a button at the end of the status bar, and the "+1 min / Stop" line of a running Listen shows above the dock.
- confirmed (I6): the start button on the baby card reads "Start as baby device", not "Start listening", because "Listen" already names the parent's control. Three independent agents were asked: two chose this label, one a longer form of it. Their second proposal, a confirmation before the start, is not built: it would add a step and waits for the owner.
- M1: the tint adds no sound of its own; the built not-connected tones stay. M2, M3: wording fixed in the specs. M4: banners and cards go to the left column, Stop to the end of the right column (built with the two-column layout). The web client's sound gate and laptop notice keep covering the tinted monitor's content as built. At night the level 1 monitor takes the warning palette, not night colours (the `ui-appearance` scenario "Orange stage at night" now says so too). M5: the title "Allow all" stays because a MODIFIED requirement must keep its scenario titles.
